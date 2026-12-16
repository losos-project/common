//! The patterns for credentials.

use crate::rule::Rule;

impl Rule {
    pub(crate) fn fixed_token(self) -> Option<&'static str> {
        Some(match self {
            Self::Pem => r"(?s)-----BEGIN [A-Z0-9 ]+-----.*?(?:-----END [A-Z0-9 ]+-----|\z)",
            Self::Cookie => r"(?i)\b(set-cookie|cookie)(\s*:\s*)([^\r\n]+)",
            Self::Scheme => r"(?i)\b(bearer|basic|token)(\s+)([A-Za-z0-9._~+/=-]{8,})",
            // The box's own access and directory tokens, LosOS Login's, and
            // the services' an owner may paste, written exactly.
            Self::Issued => concat!(
                r"\b(?P<head>authelia_(?:at|rt|ac)_|losos_(?:pat|dir)_|github_pat_|gh[pousr]_|",
                r"glpat-|sk_live_|sk_test_|rk_live_|rk_test_|pk_live_|pk_test_|whsec_|",
                r"xox[abeoprs]-|AKIA|ASIA|AGE-SECRET-KEY-1)(?P<tail>[A-Za-z0-9_\-]{8,})"
            ),
            Self::Userinfo => r"[A-Za-z][A-Za-z0-9+.-]*://[^/\s:@]*:([^/\s@]+)@",
            Self::Named => concat!(
                r"(?i)\b((?:[a-z0-9]+[_.-])*(?:password|passwd|passphrase|secret|token|",
                r"api[_-]?key|access[_-]?key|private[_-]?key|credentials?|signature|",
                r"session[_-]?(?:id|token|key)|sessionid))",
                r#"("?\s*[=:]\s*"?)([^\s"',;&}\]]+)"#
            ),
            Self::Jwt => r"\beyJ[A-Za-z0-9_\-]{5,}\.[A-Za-z0-9_\-]{5,}(?:\.[A-Za-z0-9_\-]*)?",
            // A word that says the value after it is secret, then `:` or `=`.
            // `GITHUB_TOKEN=`, `api key:` and OCR's `GITHUB TOKEN=` count, but
            // not `Passed:` or `Pinned:`; the value runs to the line's end.
            Self::Labelled => concat!(
                r"(?i)(?:^|[^a-z])(?:pass(?:word|wd|phrase|code)?|pwd|pin|secret|token|",
                r"api[ _\-]?key|access[ _\-]?key|private[ _\-]?key|client[ _\-]?secret|",
                r"authori[sz]ation|auth|credentials?|cvv|cvc|ssn|iban|",
                r"card(?:[ _\-]?(?:number|no))?|seed(?:[ _\-]?(?:phrase|words))?|mnemonic|",
                r"recovery[ _\-]?(?:codes?|phrase|key)|backup[ _\-]?codes?|otp|totp|",
                r"2fa[ _\-]?code)(?:[ _\-]?(?:id|value|hash|key|secret|token|code|number|",
                r"no|string|phrase))?\s*[:=]\s*(\S.*)"
            ),
            // AWS access key IDs and Google API keys. A PEM key's `BEGIN`
            // line says nothing secret; its body is random enough for `Run`.
            Self::Known => concat!(
                r"\b(?:AKIA|ASIA|AGPA|AIDA|AROA)[A-Z0-9]{16}\b|",
                r"\bAIza[0-9A-Za-z_\-]{30,}"
            ),
            // `?` is in it because OCR writes it for a character it could not
            // read, which in a random token is most of them.
            Self::Run => r"[A-Za-z0-9+/=_\-?]{20,}",
            Self::Hex => r"\b[0-9A-Fa-f]{48,}\b",
            Self::Base64 => r"[A-Za-z0-9+_-]{40,}={0,2}",
            _ => return None,
        })
    }
}
