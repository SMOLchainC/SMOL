//! What the wallet does: keep addresses, follow them on the node, pay.
//!
//! The node follows the addresses in a wallet of its own that holds no key; every key
//! stays here, derived from the recovery words when the password is given.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::address::{self, Network};
use crate::keys::Master;
use crate::rpc::{self, Rpc};
use crate::store::{self, WalletFile};
use crate::tx::{self, OutPoint, Output, Transaction};
use crate::{amount, Result};

/// Addresses prepared in advance on each chain, and the margin kept unused.
const POOL: usize = 50;
const GAP: usize = 10;
/// A restore looks this many receiving addresses past the last one used.
const RESTORE_GAP: usize = 100;
/// Keeps a transaction under the size the network relays.
const MAX_INPUTS: usize = 70;
/// Highest fee rate taken from the node without being told: units per 1,000 virtual bytes.
const MAX_NODE_RATE: u64 = 1_000_000;
/// Smallest output the node relays.
const DUST: u64 = 330;

pub struct Wallet {
    pub path: PathBuf,
    file: WalletFile,
}

pub struct Balance {
    pub available: u64,
    pub pending: u64,
    pub immature: u64,
}

pub struct Entry {
    pub time: u64,
    /// The node's category: receive, send, generate, immature, orphan.
    pub category: String,
    pub amount: i64,
    pub address: String,
    pub confirmations: i64,
    pub txid: String,
}

pub enum Spend {
    Exact(u64),
    All,
}

/// A signed transaction, not sent yet.
pub struct Draft {
    pub to: String,
    pub amount: u64,
    pub fee: u64,
    pub change: u64,
    pub inputs: usize,
    pub vsize: u64,
    /// With "all": what stays behind because one transaction cannot spend every coin.
    pub left: u64,
    pub txid: String,
    hex: String,
}

struct Coin {
    outpoint: OutPoint,
    value: u64,
    address: String,
    key: (bool, u32),
}

impl Wallet {
    pub fn create(
        path: &Path,
        network: Network,
        master: &Master,
        password: &str,
        birthday: u64,
    ) -> Result<Self> {
        if path.exists() {
            return Err(format!(
                "{} already exists: it is never overwritten",
                path.display()
            ));
        }
        let file = WalletFile {
            version: 1,
            network,
            birthday,
            secret: store::encrypt(master.entropy(), password, network)?,
            receive: Vec::new(),
            change: Vec::new(),
            next_receive: 0,
            next_change: 0,
        };
        let mut wallet = Self {
            path: path.to_path_buf(),
            file,
        };
        wallet.extend(master, POOL, POOL);
        wallet.save()?;
        Ok(wallet)
    }

    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self {
            path: path.to_path_buf(),
            file: store::load(path)?,
        })
    }

    fn save(&self) -> Result<()> {
        store::save(&self.path, &self.file)
    }

    pub fn network(&self) -> Network {
        self.file.network
    }

    /// The keys, checked against every address of the file (which the password protects
    /// only through this check).
    pub fn unlock(&self, password: &str) -> Result<Master> {
        let entropy = store::decrypt(&self.file.secret, password, self.file.network)?;
        let master = Master::from_entropy(&entropy);
        for (list, change) in [(&self.file.receive, false), (&self.file.change, true)] {
            for (index, stored) in list.iter().enumerate() {
                let derived = master.program(change, index as u32);
                if *stored != address::encode(self.file.network, &derived) {
                    return Err("the wallet file does not match its recovery words: \
                                restore it from the words"
                        .into());
                }
            }
        }
        Ok(master)
    }

    /// Derives addresses until the chains hold at least these many.
    fn extend(&mut self, master: &Master, receive: usize, change: usize) -> bool {
        let network = self.file.network;
        let mut added = false;
        for (list, is_change, wanted) in [
            (&mut self.file.receive, false, receive),
            (&mut self.file.change, true, change),
        ] {
            while list.len() < wanted {
                let program = master.program(is_change, list.len() as u32);
                list.push(address::encode(network, &program));
                added = true;
            }
        }
        added
    }

    /// The address to receive on.
    pub fn address(&self) -> &str {
        &self.file.receive[self.file.next_receive]
    }

    pub fn next_address_needs_password(&self) -> bool {
        self.file.next_receive + 1 >= self.file.receive.len()
    }

    pub fn next_address(&mut self, master: Option<&Master>) -> Result<()> {
        if self.next_address_needs_password() {
            let master = master.ok_or("the password is needed to prepare more addresses")?;
            let wanted = self.file.receive.len() + POOL;
            self.extend(master, wanted, 0);
        }
        self.file.next_receive += 1;
        self.save()
    }

    fn locate(&self, address: &str) -> Option<(bool, u32)> {
        let find = |list: &[String]| list.iter().position(|a| a == address).map(|i| i as u32);
        match find(&self.file.receive) {
            Some(index) => Some((false, index)),
            None => find(&self.file.change).map(|index| (true, index)),
        }
    }

    fn watch_name(&self) -> String {
        format!(
            "smolw-{}",
            hex::encode(&Sha256::digest(self.file.receive[0].as_bytes())[..6])
        )
    }

    /// Makes the node follow every address, and returns access to that node wallet.
    fn sync(&self, rpc: &Rpc) -> Result<Rpc> {
        let chain = rpc.call("getblockchaininfo", json!([]))?;
        if chain["chain"] != self.file.network.name() {
            return Err(format!(
                "the node runs the {} chain, this wallet is for {}",
                chain["chain"].as_str().unwrap_or("?"),
                self.file.network.name()
            ));
        }
        let name = self.watch_name();
        let has = |list: &Value| {
            list.as_array().is_some_and(|l| {
                l.iter()
                    .any(|w| *w == name.as_str() || w["name"] == name.as_str())
            })
        };
        if !has(&rpc.call("listwallets", json!([]))?) {
            if has(&rpc.call("listwalletdir", json!([]))?["wallets"]) {
                rpc.call("loadwallet", json!([name]))?;
            } else {
                let params =
                    json!({ "wallet_name": name, "disable_private_keys": true, "blank": true });
                rpc.call("createwallet", params)?;
            }
        }
        let watch = rpc.wallet(&name);
        let listed = watch.call("listdescriptors", json!([]))?;
        let known: HashSet<&str> = listed["descriptors"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|d| d["desc"].as_str()?.strip_prefix("addr(")?.split(')').next())
            .collect();
        let receive = self.file.receive.iter().map(|a| (a, false));
        let change = self.file.change.iter().map(|a| (a, true));
        let mut requests = Vec::new();
        for (address, is_change) in receive
            .chain(change)
            .filter(|(a, _)| !known.contains(a.as_str()))
        {
            let info = rpc.call("getdescriptorinfo", json!([format!("addr({address})")]))?;
            let mut request =
                json!({ "desc": info["descriptor"], "timestamp": self.file.birthday });
            if is_change {
                request["internal"] = json!(true);
            } else {
                request["label"] = json!("receive");
            }
            requests.push(request);
        }
        if !requests.is_empty() {
            let results = watch.call("importdescriptors", json!([requests]))?;
            if let Some(failed) = results
                .as_array()
                .into_iter()
                .flatten()
                .find(|r| r["success"] != true)
            {
                return Err(format!(
                    "the node refused an address: {}",
                    failed["error"]["message"]
                ));
            }
        }
        Ok(watch)
    }

    /// After a restore: finds the addresses already used, deriving more if needed.
    pub fn discover(&mut self, rpc: &Rpc, master: &Master) -> Result<()> {
        self.extend(master, RESTORE_GAP, POOL);
        loop {
            let watch = self.sync(rpc)?;
            let since = watch.call("listsinceblock", json!({ "include_change": true }))?;
            let used: HashSet<&str> = since["transactions"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|t| t["address"].as_str())
                .collect();
            // One past the last address used on each chain.
            let used_end = |list: &[String]| {
                list.iter()
                    .rposition(|a| used.contains(a.as_str()))
                    .map_or(0, |i| i + 1)
            };
            let (receive, change) = (used_end(&self.file.receive), used_end(&self.file.change));
            if !self.extend(master, receive + RESTORE_GAP, change + GAP) {
                self.file.next_receive = receive;
                self.file.next_change = change;
                return self.save();
            }
        }
    }

    pub fn balance(&mut self, rpc: &Rpc) -> Result<Balance> {
        let watch = self.sync(rpc)?;
        let balances = watch.call("getbalances", json!([]))?;
        let read =
            |name: &str| -> Result<u64> { Ok(rpc::units(&balances["mine"][name])?.max(0) as u64) };
        Ok(Balance {
            available: read("trusted")?,
            pending: read("untrusted_pending")?,
            immature: read("immature")?,
        })
    }

    /// Oldest first.
    pub fn history(&mut self, rpc: &Rpc) -> Result<Vec<Entry>> {
        let watch = self.sync(rpc)?;
        let listed = watch.call("listtransactions", json!({ "count": 10_000 }))?;
        let mut entries = Vec::new();
        for item in listed.as_array().into_iter().flatten() {
            let text = |name: &str| item[name].as_str().unwrap_or("").to_string();
            entries.push(Entry {
                time: item["time"].as_u64().unwrap_or(0),
                category: text("category"),
                amount: rpc::units(&item["amount"])?,
                address: text("address"),
                confirmations: item["confirmations"].as_i64().unwrap_or(0),
                txid: text("txid"),
            });
        }
        // The receiving address moves past those already paid.
        let paid = entries
            .iter()
            .filter(|e| e.category != "send")
            .filter_map(|e| self.file.receive.iter().position(|a| *a == e.address))
            .max();
        if let Some(paid) = paid {
            if paid >= self.file.next_receive && paid + 1 < self.file.receive.len() {
                self.file.next_receive = paid + 1;
                self.save()?;
            }
        }
        Ok(entries)
    }

    /// Chooses coins (largest first), signs and checks with the node; sends nothing.
    /// `rate` is in units per virtual byte; without it the node's estimate is used.
    pub fn prepare(
        &mut self,
        rpc: &Rpc,
        master: &Master,
        to: &str,
        spend: Spend,
        rate: Option<u64>,
    ) -> Result<Draft> {
        let network = self.file.network;
        let to_program = address::decode(network, to)?;
        // Keep change addresses ahead, so that the node follows the one we will pay.
        if self.file.next_change + GAP >= self.file.change.len() {
            let wanted = self.file.next_change + POOL;
            self.extend(master, 0, wanted);
            self.save()?;
        }
        let watch = self.sync(rpc)?;
        let rate = match rate {
            Some(per_byte) => per_byte.checked_mul(1000).ok_or("fee rate too high")?,
            None => {
                // The node is trusted for the estimate only up to a point.
                let rate = fee_rate(rpc)?;
                if rate > MAX_NODE_RATE {
                    return Err(format!(
                        "the node asks for {} units per virtual byte: accept it with --fee-rate",
                        rate.div_ceil(1000)
                    ));
                }
                rate
            }
        };
        let fee = |inputs: usize, outputs: usize| {
            tx::vsize(inputs, outputs)
                .saturating_mul(rate)
                .div_ceil(1000)
        };
        // Change worth less than what spending it would cost is left to the fee.
        let change_minimum = DUST.max(fee(1, 1) - fee(0, 1));

        let coins = self.coins(&watch)?;
        let available: u64 = coins.iter().map(|c| c.value).sum();
        let usable = coins.len().min(MAX_INPUTS);
        let short = |needed: u64| {
            format!(
                "not enough: {} SMOL can be spent, {} are needed with the fee",
                amount::format(available),
                amount::format(needed)
            )
        };
        let all = matches!(spend, Spend::All);
        let (count, amount, change, paid) = match spend {
            Spend::All => {
                let total: u64 = coins[..usable].iter().map(|c| c.value).sum();
                let cost = fee(usable.max(1), 1);
                if total < cost + DUST {
                    return Err(short(cost + DUST));
                }
                (usable, total - cost, 0, cost)
            }
            Spend::Exact(amount) => {
                if amount < DUST {
                    return Err(format!(
                        "the smallest payment is {} SMOL",
                        amount::format(DUST)
                    ));
                }
                let (mut count, mut total) = (0, 0u64);
                while count < usable && total < amount.saturating_add(fee(count.max(1), 2)) {
                    total += coins[count].value;
                    count += 1;
                }
                let with_change = fee(count, 2);
                if total >= amount.saturating_add(with_change.saturating_add(change_minimum)) {
                    (count, amount, total - amount - with_change, with_change)
                } else if count > 0 && total >= amount.saturating_add(fee(count, 1)) {
                    (count, amount, 0, total - amount)
                } else if coins.len() > MAX_INPUTS && available > amount {
                    return Err(format!(
                        "this needs more than {MAX_INPUTS} coins at once: send a part first"
                    ));
                } else {
                    return Err(short(amount.saturating_add(fee(count.max(1), 1))));
                }
            }
        };

        let mut outputs = vec![Output {
            value: amount,
            program: to_program,
        }];
        if change > 0 {
            let program = master.program(true, self.file.next_change as u32);
            let output = Output {
                value: change,
                program,
            };
            let mut coin_toss = [0u8];
            getrandom::getrandom(&mut coin_toss).map_err(|e| format!("no randomness: {e}"))?;
            // Change is not always the second output.
            outputs.insert(usize::from(coin_toss[0] & 1), output);
        }
        let selected = &coins[..count];
        let mut spent = Vec::new();
        let mut keys = Vec::new();
        for coin in selected {
            spent.push(Output {
                value: coin.value,
                program: address::decode(network, &coin.address)?,
            });
            keys.push(master.keypair(coin.key.0, coin.key.1));
        }
        let height = rpc.call("getblockcount", json!([]))?.as_u64().unwrap_or(0);
        let mut transaction = Transaction {
            inputs: selected.iter().map(|c| c.outpoint.clone()).collect(),
            outputs,
            locktime: height as u32,
            witnesses: Vec::new(),
        };
        transaction.sign(&spent, &keys)?;

        let hex = hex::encode(transaction.serialize(true));
        let test = rpc.call("testmempoolaccept", json!([[hex]]))?;
        if test[0]["allowed"] != true {
            let reason = test[0]["reject-reason"]
                .as_str()
                .unwrap_or("no reason given");
            return Err(format!("the node refuses this transaction: {reason}"));
        }
        let left = if all {
            coins[count..].iter().map(|c| c.value).sum()
        } else {
            0
        };
        Ok(Draft {
            left,
            to: to.to_string(),
            amount,
            fee: paid,
            change,
            inputs: count,
            vsize: tx::vsize(count, transaction.outputs.len()),
            txid: transaction.txid(),
            hex,
        })
    }

    /// Coins that can be spent now, largest first: confirmed, or our own change.
    fn coins(&self, watch: &Rpc) -> Result<Vec<Coin>> {
        let unspent = watch.call("listunspent", json!({ "minconf": 0 }))?;
        let mut coins = Vec::new();
        for coin in unspent.as_array().into_iter().flatten() {
            if coin["confirmations"] == 0 && coin["safe"] != true {
                continue;
            }
            let address = coin["address"].as_str().unwrap_or("").to_string();
            let Some(key) = self.locate(&address) else {
                continue;
            };
            let mut txid: [u8; 32] = coin["txid"]
                .as_str()
                .and_then(|t| hex::decode(t).ok())
                .and_then(|t| t.try_into().ok())
                .ok_or("bad transaction id from the node")?;
            txid.reverse();
            let vout = coin["vout"]
                .as_u64()
                .ok_or("bad output number from the node")? as u32;
            let value = rpc::units(&coin["amount"])?.max(0) as u64;
            coins.push(Coin {
                outpoint: OutPoint { txid, vout },
                value,
                address,
                key,
            });
        }
        coins.sort_by_key(|c| std::cmp::Reverse(c.value));
        Ok(coins)
    }

    pub fn send(&mut self, rpc: &Rpc, draft: &Draft) -> Result<String> {
        let txid = rpc.call("sendrawtransaction", json!([draft.hex]))?;
        if draft.change > 0 {
            self.file.next_change += 1;
            self.save()?;
        }
        Ok(txid.as_str().unwrap_or(&draft.txid).to_string())
    }
}

/// Units per 1,000 virtual bytes: the node's estimate, never below what it relays.
fn fee_rate(rpc: &Rpc) -> Result<u64> {
    let info = rpc.call("getmempoolinfo", json!([]))?;
    let mut rate = rpc::units(&info["mempoolminfee"])?.max(rpc::units(&info["minrelaytxfee"])?);
    // A young chain has no estimate yet.
    let estimate = rpc.call("estimatesmartfee", json!([6]))?;
    if let Ok(estimate) = rpc::units(&estimate["feerate"]) {
        rate = rate.max(estimate);
    }
    Ok(rate.max(1) as u64)
}
