//! smolw: the command line of the SMOL wallet.

use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;
use smol_wallet::address::Network;
use smol_wallet::amount;
use smol_wallet::keys::Master;
use smol_wallet::rpc::Rpc;
use smol_wallet::wallet::{Balance, Spend, Wallet};
use smol_wallet::Result;
use zeroize::Zeroizing;

const HELP: &str = "smolw - command-line wallet for SMOL (experimental, not audited)

Usage: smolw [options] <command>

Commands:
  create                        new wallet: 24 recovery words and a password
  restore                       wallet from its 24 words (the node must run)
  address [--new]               address to receive on
  balance
  history
  send <address> <amount|all>   [--fee-rate N] [--yes]
  words                         show the 24 words again

Options:
  --network NAME   testnet4 (default until the main network opens), regtest or main;
                   for create and restore
  --file PATH      wallet file (default: in your user folder)
  --datadir DIR    data directory of the node, to read its cookie
  --cookie FILE    the node's cookie file itself
  --rpc URL        node interface (default: http://127.0.0.1:<port of the network>)
  --fee-rate N     units per virtual byte (1 unit = 0.00000001 SMOL)
  --yes            send without asking for confirmation
  --version        version of smolw
";

#[derive(Default)]
struct Options {
    file: Option<PathBuf>,
    datadir: Option<PathBuf>,
    cookie: Option<PathBuf>,
    rpc: Option<String>,
    network: Option<Network>,
    fee_rate: Option<u64>,
    yes: bool,
    new: bool,
    words: Vec<String>,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options> {
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--file" => options.file = Some(value()?.into()),
            "--datadir" => options.datadir = Some(value()?.into()),
            "--cookie" => options.cookie = Some(value()?.into()),
            "--rpc" => options.rpc = Some(value()?),
            "--network" => options.network = Some(Network::parse(&value()?)?),
            "--fee-rate" => {
                let rate = value()?
                    .parse()
                    .map_err(|_| "--fee-rate is a whole number")?;
                options.fee_rate = Some(rate);
            }
            "--yes" => options.yes = true,
            "--new" => options.new = true,
            "-h" | "--help" => options.words.insert(0, "help".into()),
            "-V" | "--version" => options.words.insert(0, "version".into()),
            other if other.starts_with('-') => return Err(format!("unknown option {other}")),
            _ => options.words.push(arg),
        }
    }
    Ok(options)
}

fn folder(variable: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// The node's default data directory.
fn node_datadir() -> PathBuf {
    if cfg!(windows) {
        let roaming = folder("APPDATA").join("SMOL");
        if roaming.exists() {
            roaming
        } else {
            folder("LOCALAPPDATA").join("SMOL")
        }
    } else if cfg!(target_os = "macos") {
        folder("HOME").join("Library/Application Support/SMOL")
    } else {
        folder("HOME").join(".smol")
    }
}

fn default_wallet() -> PathBuf {
    if cfg!(windows) {
        folder("APPDATA").join("smol-wallet").join("wallet.json")
    } else {
        folder("HOME").join(".smol-wallet").join("wallet.json")
    }
}

/// Opens the wallet, and refuses a --network that is not the wallet's.
fn open(options: &Options, path: &Path) -> Result<Wallet> {
    let wallet = Wallet::open(path)?;
    match options.network {
        Some(network) if network != wallet.network() => Err(format!(
            "{} is a wallet of the {} network",
            path.display(),
            wallet.network().name()
        )),
        _ => Ok(wallet),
    }
}

fn node(options: &Options, network: Network) -> Result<Rpc> {
    let url = options
        .rpc
        .clone()
        .unwrap_or_else(|| format!("http://127.0.0.1:{}", network.rpc_port()));
    let cookie = options.cookie.clone().unwrap_or_else(|| {
        let datadir = options.datadir.clone().unwrap_or_else(node_datadir);
        datadir.join(network.data_subdir()).join(".cookie")
    });
    Rpc::new(&url, &cookie)
}

fn read_line() -> Result<String> {
    let mut line = String::new();
    if std::io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|e| e.to_string())?
        == 0
    {
        return Err("nothing to read".into());
    }
    // Cut in place: no second copy of a secret is left behind.
    line.truncate(line.trim_end_matches(['\r', '\n']).len());
    Ok(line)
}

/// Asks without showing what is typed; reads a line when the input is not a keyboard.
fn secret(prompt: &str) -> Result<Zeroizing<String>> {
    if std::io::stdin().is_terminal() {
        rpassword::prompt_password(prompt)
            .map(Zeroizing::new)
            .map_err(|e| e.to_string())
    } else {
        read_line().map(Zeroizing::new)
    }
}

fn new_password() -> Result<Zeroizing<String>> {
    let first = secret("New password for this wallet (8 characters or more): ")?;
    if first.chars().count() < 8 {
        return Err("the password needs at least 8 characters".into());
    }
    if std::io::stdin().is_terminal() && *secret("The same password again: ")? != *first {
        return Err("the two passwords differ".into());
    }
    Ok(first)
}

fn print_words(words: &str) {
    for (number, word) in words.split(' ').enumerate() {
        print!("{:>3}. {word:<10}", number + 1);
        if number % 4 == 3 {
            println!();
        }
    }
}

fn print_balance(balance: &Balance) {
    println!("Available: {} SMOL", amount::format(balance.available));
    println!("Pending:   {} SMOL", amount::format(balance.pending));
    if balance.immature > 0 {
        println!(
            "Immature:  {} SMOL (mined, spendable after 100 blocks)",
            amount::format(balance.immature)
        );
    }
}

/// "2026-12-29 13:45" (UTC) from a Unix time.
fn date(time: u64) -> String {
    let (days, seconds) = ((time / 86_400) as i64, time % 86_400);
    let z = days + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}",
        seconds / 3600,
        seconds % 3600 / 60
    )
}

fn run(options: Options) -> Result<()> {
    let path = options.file.clone().unwrap_or_else(default_wallet);
    let words: Vec<&str> = options.words.iter().map(String::as_str).collect();
    // The main network is not open yet.
    let network = options.network.unwrap_or(Network::Testnet4);
    match words.as_slice() {
        [] | ["help", ..] => print!("{HELP}"),
        ["version", ..] => println!("smolw {}", env!("CARGO_PKG_VERSION")),
        ["create"] => {
            if path.exists() {
                return Err(format!(
                    "{} already exists (--file for another wallet)",
                    path.display()
                ));
            }
            let password = new_password()?;
            let master = Master::generate()?;
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |t| t.as_secs());
            let wallet = Wallet::create(&path, network, &master, &password, now)?;
            println!("Wallet created ({}): {}", network.name(), path.display());
            println!("\nRecovery words. Write them down, in order, and keep them offline:\n");
            print_words(&master.words());
            println!("\nAnyone with these words can take your coins. Without them, and without");
            println!("this file and its password, the coins are lost.");
            println!("Clear the screen once they are written down.\n");
            println!("Address: {}", wallet.address());
            println!("SMOL is experimental and has not been audited.");
        }
        ["restore"] => {
            if path.exists() {
                return Err(format!(
                    "{} already exists (--file for another wallet)",
                    path.display()
                ));
            }
            let rpc = node(&options, network)?;
            rpc.call("getblockcount", json!([]))?; // the node answers before anything is written
            let words = secret("The 24 recovery words (nothing shows as you type): ")?;
            let master = Master::from_words(&words)?;
            let password = new_password()?;
            let mut wallet = Wallet::create(&path, network, &master, &password, 0)?;
            println!("Searching the chain for this wallet's addresses...");
            if let Err(error) = wallet.discover(&rpc, &master) {
                let _ = std::fs::remove_file(&path); // written just above; the words remain
                return Err(format!("{error} (nothing was kept: run restore again)"));
            }
            println!("Wallet restored ({}): {}", network.name(), path.display());
            print_balance(&wallet.balance(&rpc)?);
        }
        ["address"] => {
            let mut wallet = open(&options, &path)?;
            if options.new {
                let master = if wallet.next_address_needs_password() {
                    Some(wallet.unlock(&secret("Password: ")?)?)
                } else {
                    None
                };
                wallet.next_address(master.as_ref())?;
            }
            println!("{}", wallet.address());
        }
        ["balance"] => {
            let mut wallet = open(&options, &path)?;
            let rpc = node(&options, wallet.network())?;
            print_balance(&wallet.balance(&rpc)?);
        }
        ["history"] => {
            let mut wallet = open(&options, &path)?;
            let rpc = node(&options, wallet.network())?;
            let entries = wallet.history(&rpc)?;
            if entries.is_empty() {
                println!("No transaction yet.");
            }
            for entry in entries {
                let kind = match entry.category.as_str() {
                    "receive" => "received",
                    "send" => "sent",
                    "generate" => "mined",
                    "immature" => "mining",
                    other => other,
                };
                println!(
                    "{}  {kind:<8} {:>20}  {} conf  {}  {}",
                    date(entry.time),
                    amount::format_signed(entry.amount),
                    entry.confirmations,
                    entry.address,
                    entry.txid
                );
            }
        }
        ["send", to, value] => {
            let spend = match *value {
                "all" => Spend::All,
                _ => Spend::Exact(amount::parse(value)?),
            };
            let mut wallet = open(&options, &path)?;
            let rpc = node(&options, wallet.network())?;
            let master = wallet.unlock(&secret("Password: ")?)?;
            let draft = wallet.prepare(&rpc, &master, to, spend, options.fee_rate)?;
            println!("To:     {}", draft.to);
            println!("Amount: {} SMOL", amount::format(draft.amount));
            println!(
                "Fee:    {} SMOL ({} virtual bytes, {} coin(s) spent)",
                amount::format(draft.fee),
                draft.vsize,
                draft.inputs
            );
            if draft.left > 0 {
                println!(
                    "Note:   {} SMOL stay (one transaction cannot spend every coin): send again after this one.",
                    amount::format(draft.left)
                );
            }
            if !options.yes {
                print!("Type yes to send: ");
                std::io::stdout().flush().map_err(|e| e.to_string())?;
                if read_line()? != "yes" {
                    return Err("cancelled: nothing was sent".into());
                }
            }
            println!("Sent. Transaction: {}", wallet.send(&rpc, &draft)?);
        }
        ["words"] => {
            let wallet = open(&options, &path)?;
            let master = wallet.unlock(&secret("Password: ")?)?;
            print_words(&master.words());
        }
        _ => {
            return Err(format!(
                "unknown command: {} (smolw --help)",
                words.join(" ")
            ))
        }
    }
    Ok(())
}

/// Double-clicked in the file explorer: alone in its console, which would close at once.
#[cfg(windows)]
fn double_clicked() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetConsoleProcessList(processes: *mut u32, count: u32) -> u32;
    }
    let mut processes = [0u32; 2];
    // SAFETY: the list holds the two entries announced.
    unsafe { GetConsoleProcessList(processes.as_mut_ptr(), 2) == 1 }
}

#[cfg(not(windows))]
fn double_clicked() -> bool {
    false
}

/// A prompt that runs the commands typed, until "exit" or the end of the input.
fn prompt() {
    print!("{HELP}");
    println!(
        "\nType a command and press Enter, for example: create, balance, address. exit closes."
    );
    loop {
        print!("\nsmolw> ");
        let _ = std::io::stdout().flush();
        let Ok(line) = read_line() else { break };
        let mut words: Vec<String> = line.split_whitespace().map(String::from).collect();
        if words.first().is_some_and(|w| w == "smolw") {
            words.remove(0);
        }
        match words.first().map(String::as_str) {
            None => continue,
            Some("exit" | "quit") => break,
            _ => {}
        }
        if let Err(error) = options(words.into_iter()).and_then(run) {
            println!("error: {error}");
        }
    }
}

fn main() {
    if std::env::args().len() == 1 && double_clicked() {
        prompt();
        return;
    }
    if let Err(error) = options(std::env::args().skip(1)).and_then(run) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
