use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Int,
    Float,
    Bool,
    String,
    Floats,
    BigInt,
    Decimal,
    Matrix,
    Rational,
    Complex,
    Unit,
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Int => "int",
            Self::Float => "float",
            Self::Bool => "bool",
            Self::String => "string",
            Self::Floats => "floats",
            Self::BigInt => "bigint",
            Self::Decimal => "decimal",
            Self::Matrix => "matrix",
            Self::Rational => "rational",
            Self::Complex => "complex",
            Self::Unit => "unit",
        })
    }
}

impl Type {
    pub fn supports_negation(self) -> bool {
        matches!(
            self,
            Self::Int
                | Self::Float
                | Self::BigInt
                | Self::Decimal
                | Self::Matrix
                | Self::Rational
                | Self::Complex
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub span: Span,
    pub message: String,
}

impl Diagnostic {
    pub fn new(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            message: message.into(),
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}",
            self.span.line, self.span.column, self.message
        )
    }
}

impl std::error::Error for Diagnostic {}
pub type Result<T> = std::result::Result<T, Diagnostic>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

impl Op {
    /// Static result of an operator on two operands of the same type.
    pub fn result_type(self, input: Type) -> Option<Type> {
        match self {
            Self::Eq | Self::Ne if input != Type::Unit => Some(Type::Bool),
            Self::And | Self::Or if input == Type::Bool => Some(Type::Bool),
            Self::Lt | Self::Le | Self::Gt | Self::Ge
                if matches!(
                    input,
                    Type::Int | Type::Float | Type::BigInt | Type::Decimal | Type::Rational
                ) =>
            {
                Some(Type::Bool)
            }
            Self::Add if input == Type::String => Some(Type::String),
            Self::Add | Self::Sub | Self::Mul
                if matches!(
                    input,
                    Type::Int
                        | Type::Float
                        | Type::BigInt
                        | Type::Decimal
                        | Type::Matrix
                        | Type::Rational
                        | Type::Complex
                ) =>
            {
                Some(input)
            }
            Self::Div if matches!(input, Type::Rational | Type::Complex) => Some(input),
            Self::Div | Self::Rem if matches!(input, Type::Int | Type::Float | Type::BigInt) => {
                Some(input)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub span: Span,
    pub kind: ExprKind,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Name(String),
    Move(String),
    List(Vec<Expr>),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Binary(Box<Expr>, Op, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Clone, Debug)]
pub struct Stmt {
    pub span: Span,
    pub kind: StmtKind,
}

#[derive(Clone, Debug)]
pub enum StmtKind {
    Let(String, bool, Option<Type>, Expr),
    Assign(String, Expr),
    Print(Expr),
    Return(Option<Expr>),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    Expr(Expr),
}

#[derive(Clone, Debug)]
pub struct Function {
    pub span: Span,
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub result: Type,
    pub body: Vec<Stmt>,
}

pub type Program = Vec<Function>;
