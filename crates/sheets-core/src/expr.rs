//! The parsed formula and the operators and functions it may use.

/// A parsed formula. Kept public so the two backends share one tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(f64),
    Str(String),
    Bool(bool),
    Cell { col: String, row: Option<usize> },
    Range { col: String, from: usize, to: usize },
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Call(Function, Vec<Expr>),
}

/// A prefix operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Pos,
    Not,
}

/// An infix operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

impl BinaryOp {
    /// The SQL spelling of an operator SQL writes infix; `None` for `^`.
    pub(crate) fn sql(self) -> Option<&'static str> {
        Some(match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Mod => "%",
            Self::Pow => return None,
            Self::Concat => "||",
            Self::Eq => "=",
            Self::Ne => "<>",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::And => "AND",
            Self::Or => "OR",
        })
    }
}

/// The only functions a formula may call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    Sum,
    Avg,
    Min,
    Max,
    Count,
    Abs,
    Round,
    Power,
    Len,
    Upper,
    Lower,
    Coalesce,
    If,
}

impl Function {
    pub(crate) fn parse(name: &str) -> Option<Self> {
        match name.to_ascii_uppercase().as_str() {
            "SUM" => Some(Self::Sum),
            "AVG" | "AVERAGE" => Some(Self::Avg),
            "MIN" => Some(Self::Min),
            "MAX" => Some(Self::Max),
            "COUNT" => Some(Self::Count),
            "ABS" => Some(Self::Abs),
            "ROUND" => Some(Self::Round),
            "POWER" => Some(Self::Power),
            "LEN" | "LENGTH" => Some(Self::Len),
            "UPPER" => Some(Self::Upper),
            "LOWER" => Some(Self::Lower),
            "COALESCE" => Some(Self::Coalesce),
            "IF" => Some(Self::If),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Sum => "SUM",
            Self::Avg => "AVG",
            Self::Min => "MIN",
            Self::Max => "MAX",
            Self::Count => "COUNT",
            Self::Abs => "ABS",
            Self::Round => "ROUND",
            Self::Power => "POWER",
            Self::Len => "LENGTH",
            Self::Upper => "UPPER",
            Self::Lower => "LOWER",
            Self::Coalesce => "COALESCE",
            Self::If => "IF",
        }
    }

    pub(crate) fn arity(self) -> (usize, usize) {
        match self {
            Self::If => (3, 3),
            Self::Coalesce => (2, 8),
            Self::Round | Self::Power => (2, 2),
            _ => (1, 1),
        }
    }

    pub(crate) fn is_aggregate(self) -> bool {
        matches!(
            self,
            Self::Sum | Self::Avg | Self::Min | Self::Max | Self::Count
        )
    }
}
