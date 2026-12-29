//! Calls to a SMOL node: JSON-RPC over HTTP, authenticated by the node's cookie file.

use std::path::Path;

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};

use crate::{amount, Result};

pub struct Rpc {
    url: String,
    auth: String,
}

impl Rpc {
    /// `cookie` is the file the node writes in its data directory when it starts.
    pub fn new(url: &str, cookie: &Path) -> Result<Self> {
        let secret = std::fs::read_to_string(cookie).map_err(|e| {
            format!(
                "cannot read the node's cookie {} ({e}): is the node running? (--datadir, --cookie)",
                cookie.display()
            )
        })?;
        Ok(Self {
            url: url.trim_end_matches('/').to_string(),
            auth: format!("Basic {}", STANDARD.encode(secret.trim())),
        })
    }

    /// The same node, for one of its wallets.
    pub fn wallet(&self, name: &str) -> Self {
        Self {
            url: format!("{}/wallet/{name}", self.url),
            auth: self.auth.clone(),
        }
    }

    pub fn call(&self, method: &str, params: Value) -> Result<Value> {
        let body = json!({ "jsonrpc": "1.0", "id": "smolw", "method": method, "params": params });
        let sent = ureq::post(&self.url)
            .set("Authorization", &self.auth)
            .set("Content-Type", "application/json")
            .send_string(&body.to_string());
        let response = match sent {
            Ok(response) => response,
            Err(ureq::Error::Status(401, _)) => {
                return Err("the node refused the cookie (another node on this port?)".into())
            }
            // Errors of a method come with an HTTP status and a JSON body.
            Err(ureq::Error::Status(_, response)) => response,
            Err(e) => return Err(format!("cannot reach the node at {}: {e}", self.url)),
        };
        let text = response
            .into_string()
            .map_err(|e| format!("bad answer from the node: {e}"))?;
        let mut answer: Value = serde_json::from_str(&text)
            .map_err(|e| format!("bad answer from the node to {method}: {e} {text}"))?;
        if !answer["error"].is_null() {
            let message = answer["error"]["message"].as_str().unwrap_or("error");
            return Err(format!("node: {message} ({method})"));
        }
        Ok(answer["result"].take())
    }
}

/// An amount in the node's answers, read exactly.
pub fn units(value: &Value) -> Result<i64> {
    match value {
        Value::Number(number) => amount::parse_signed(&number.to_string()),
        _ => Err(format!("not an amount: {value}")),
    }
}
