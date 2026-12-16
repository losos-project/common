//! Tang servers and the Clevis policy that seals the key to them and the TPM2.

use serde_json::{Map, Value, json};

use crate::Refusal;

/// A Tang server the disk key is bound to, from `URL#THUMBPRINT`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tang {
    /// `http://` or `https://`, with no character that could end a Nix or
    /// shell string.
    pub url: String,
    /// The server's signing key thumbprint (`tang-show-keys`). Clevis checks
    /// the advertisement against it, so nothing is trusted on first use.
    pub thumbprint: String,
    /// A server needed on its own, beside any one of the others, such as
    /// an edge that stops answering for a machine reported stolen.
    pub required: bool,
}

impl Tang {
    /// Parse `URL#THUMBPRINT` into a server any one of which will do.
    ///
    /// # Errors
    /// [`Refusal::BadTang`] naming what is wrong with `arg`.
    pub fn parse(arg: &str) -> Result<Tang, Refusal> {
        let bad = |why: &str| Refusal::BadTang(format!("{arg}: {why}"));
        let (url, thumbprint) = arg
            .rsplit_once('#')
            .ok_or_else(|| bad("expected URL#THUMBPRINT (tang-show-keys prints the thumbprint)"))?;
        let rest = url
            .strip_prefix("http://")
            .or_else(|| url.strip_prefix("https://"))
            .ok_or_else(|| bad("the address must start with http:// or https://"))?;
        if rest.is_empty()
            || url
                .chars()
                .any(|c| c.is_whitespace() || matches!(c, '"' | '\'' | '$' | '`' | '\\'))
        {
            return Err(bad("not a usable address"));
        }
        if thumbprint.len() < 20
            || !thumbprint
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(bad(
                "the thumbprint is the base64url string tang-show-keys prints",
            ));
        }
        Ok(Tang {
            url: url.to_string(),
            thumbprint: thumbprint.to_string(),
            required: false,
        })
    }

    /// This server as a Clevis `tang` pin.
    fn pin(&self) -> Value {
        json!({ "url": self.url, "thp": self.thumbprint })
    }
}

/// The Clevis `sss` policy: the TPM2 with no PCRs, AND any one of the
/// optional servers, AND each required one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClevisPolicy(pub String);

impl ClevisPolicy {
    /// The policy for `servers`. A required server is a pin of its own: as
    /// one of "any one will do" it would answer anywhere and make the
    /// others pointless.
    #[must_use]
    pub fn new(servers: &[Tang]) -> ClevisPolicy {
        let any: Vec<Value> = servers
            .iter()
            .filter(|t| !t.required)
            .map(Tang::pin)
            .collect();
        let each: Vec<Value> = servers
            .iter()
            .filter(|t| t.required)
            .map(Tang::pin)
            .collect();
        let mut pins = Map::new();
        pins.insert("tpm2".into(), json!({}));
        let mut t = 1;
        if !any.is_empty() {
            pins.insert("sss".into(), json!({ "t": 1, "pins": { "tang": any } }));
            t += 1;
        }
        if !each.is_empty() {
            t += each.len();
            pins.insert("tang".into(), Value::Array(each));
        }
        ClevisPolicy(json!({ "t": t, "pins": pins }).to_string())
    }
}
