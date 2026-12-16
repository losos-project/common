//! The shapes of secret that redaction looks for, compiled once per
//! [`crate::Redactor`].

use regex::Regex;

/// One shape of secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pattern {
    /// A PEM block: a private key, a certificate request, a sealed blob.
    Pem,
    /// A header full of cookies.
    Cookie,
    /// An Authorization header's credentials, or `token <value>`.
    Scheme,
    /// Tokens with a prefix that says what they are.
    Prefixed,
    /// The password in `scheme://user:password@host`.
    Userinfo,
    /// `password=…`, `client_secret: …`, `"token":"…"`.
    Named,
    /// A JSON Web Token.
    Jwt,
    /// A long run of hex: a key, a token, a spare key.
    Hex,
    /// A long run of base64 or base64url.
    Base64,
    /// An escape sequence a terminal would act on.
    Escape,
}

impl Pattern {
    /// The regular expression.
    fn source(self) -> &'static str {
        match self {
            Self::Pem => r"(?s)-----BEGIN [A-Z0-9 ]+-----.*?(?:-----END [A-Z0-9 ]+-----|\z)",
            Self::Cookie => r"(?i)\b(set-cookie|cookie)(\s*:\s*)[^\r\n]+",
            Self::Scheme => r"(?i)\b(bearer|basic|token)(\s+)([A-Za-z0-9._~+/=-]{8,})",
            // The LosOS access and directory tokens, LosOS Login's, and the
            // services' an owner may paste.
            Self::Prefixed => concat!(
                r"\b(authelia_(?:at|rt|ac)_|losos_(?:pat|dir)_|github_pat_|gh[pousr]_|glpat-|",
                r"sk_live_|sk_test_|rk_live_|rk_test_|pk_live_|whsec_|xox[abposr]-|AKIA|ASIA)",
                r"[A-Za-z0-9_\-]{8,}"
            ),
            Self::Userinfo => r"([A-Za-z][A-Za-z0-9+.-]*://[^/\s:@]*:)[^/\s@]+@",
            Self::Named => concat!(
                r"(?i)\b((?:[a-z0-9]+[_.-])*(?:password|passwd|passphrase|secret|token|",
                r"api[_-]?key|access[_-]?key|private[_-]?key|credentials?|signature|",
                r"session[_-]?(?:id|token|key)|sessionid))",
                r#"("?\s*[=:]\s*"?)([^\s"',;&}\]]+)"#
            ),
            Self::Jwt => r"\beyJ[A-Za-z0-9_-]{5,}\.[A-Za-z0-9_-]{5,}\.[A-Za-z0-9_-]*",
            Self::Hex => r"\b[0-9A-Fa-f]{48,}\b",
            Self::Base64 => r"[A-Za-z0-9+_-]{40,}={0,2}",
            Self::Escape => r"\x1b(?:\[[0-?]*[ -/]*[@-~]|[@-Z\\-_])",
        }
    }

    /// The compiled expression. Each source is a fixed, tested string.
    fn compile(self) -> Regex {
        Regex::new(self.source()).unwrap_or_else(|e| unreachable!("{self:?}: {e}"))
    }
}

/// Every [`Pattern`], compiled. Cloning shares the compiled programs.
#[derive(Debug, Clone)]
pub(crate) struct Patterns {
    pub(crate) pem: Regex,
    pub(crate) cookie: Regex,
    pub(crate) scheme: Regex,
    pub(crate) prefixed: Regex,
    pub(crate) userinfo: Regex,
    pub(crate) named: Regex,
    pub(crate) jwt: Regex,
    pub(crate) hex: Regex,
    pub(crate) base64: Regex,
    pub(crate) escape: Regex,
}

impl Patterns {
    pub(crate) fn new() -> Self {
        Self {
            pem: Pattern::Pem.compile(),
            cookie: Pattern::Cookie.compile(),
            scheme: Pattern::Scheme.compile(),
            prefixed: Pattern::Prefixed.compile(),
            userinfo: Pattern::Userinfo.compile(),
            named: Pattern::Named.compile(),
            jwt: Pattern::Jwt.compile(),
            hex: Pattern::Hex.compile(),
            base64: Pattern::Base64.compile(),
            escape: Pattern::Escape.compile(),
        }
    }
}
