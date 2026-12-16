//! Formula text to tokens.

/// One token of a formula.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tok {
    Num(String),
    Ident(String),
    Str(String),
    Op(&'static str),
    Open,
    Close,
    Comma,
    Colon,
}

/// Walks the bytes of a formula once, left to right.
pub(crate) struct Lexer<'a> {
    src: &'a str,
    b: &'a [u8],
    i: usize,
}

impl<'a> Lexer<'a> {
    /// Every token of `src`, or the first character that is not one.
    pub(crate) fn tokens(src: &'a str) -> Result<Vec<Tok>, String> {
        let mut lexer = Self {
            src,
            b: src.as_bytes(),
            i: 0,
        };
        let mut out = Vec::new();
        while lexer.i < lexer.b.len() {
            if let Some(tok) = lexer.next_token()? {
                out.push(tok);
            }
        }
        Ok(out)
    }

    fn next_token(&mut self) -> Result<Option<Tok>, String> {
        let c = self.b[self.i];
        Ok(Some(match c {
            c if c.is_ascii_whitespace() => {
                self.i += 1;
                return Ok(None);
            }
            c if c.is_ascii_digit() || c == b'.' => self.number(),
            c if c.is_ascii_alphabetic() || c == b'_' => self.ident(),
            b'"' | b'\'' => self.string()?,
            b'(' => self.single(Tok::Open),
            b')' => self.single(Tok::Close),
            b',' | b';' => self.single(Tok::Comma),
            b':' => self.single(Tok::Colon),
            _ => Tok::Op(self.operator()?),
        }))
    }

    fn single(&mut self, tok: Tok) -> Tok {
        self.i += 1;
        tok
    }

    fn number(&mut self) -> Tok {
        let (b, start) = (self.b, self.i);
        let mut dot = b[start] == b'.';
        self.i += 1;
        while self.i < b.len() && (b[self.i].is_ascii_digit() || (b[self.i] == b'.' && !dot)) {
            dot |= b[self.i] == b'.';
            self.i += 1;
        }
        Tok::Num(self.src[start..self.i].to_string())
    }

    fn ident(&mut self) -> Tok {
        let (b, start) = (self.b, self.i);
        self.i += 1;
        while self.i < b.len()
            && (b[self.i].is_ascii_alphanumeric() || b[self.i] == b'_' || b[self.i] == b'.')
        {
            self.i += 1;
        }
        Tok::Ident(self.src[start..self.i].to_string())
    }

    fn string(&mut self) -> Result<Tok, String> {
        let quote = self.b[self.i];
        self.i += 1;
        let start = self.i;
        while self.i < self.b.len() && self.b[self.i] != quote {
            self.i += 1;
        }
        if self.i >= self.b.len() {
            return Err("unterminated string".to_string());
        }
        let tok = Tok::Str(self.src[start..self.i].to_string());
        self.i += 1;
        Ok(tok)
    }

    fn operator(&mut self) -> Result<&'static str, String> {
        let next = self.b.get(self.i + 1).copied();
        let (op, width) = match (self.b[self.i], next) {
            (b'>', Some(b'=')) => (">=", 2),
            (b'<', Some(b'=')) => ("<=", 2),
            (b'<', Some(b'>')) => ("<>", 2),
            (b'!', Some(b'=')) => ("!=", 2),
            (b'+', _) => ("+", 1),
            (b'-', _) => ("-", 1),
            (b'*', _) => ("*", 1),
            (b'/', _) => ("/", 1),
            (b'%', _) => ("%", 1),
            (b'^', _) => ("^", 1),
            (b'&', _) => ("&", 1),
            (b'=', _) => ("=", 1),
            (b'>', _) => (">", 1),
            (b'<', _) => ("<", 1),
            (c, _) => return Err(format!("unexpected character {:?}", c as char)),
        };
        self.i += width;
        Ok(op)
    }
}
