use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    Array(Scalar),
    Record(u32),
    Parameter(u8),
    ArrayParameter(u8),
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
            Self::Array(element) => return write!(f, "array<{}>", element.ty()),
            Self::Record(id) => return write!(f, "record#{id}"),
            Self::Parameter(index) => return write!(f, "T{index}"),
            Self::ArrayParameter(index) => return write!(f, "array<T{index}>"),
            Self::Unit => "unit",
        })
    }
}

/// Storable non-array types. Arrays are intentionally one level deep.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scalar {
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
}
impl Scalar {
    pub fn ty(self) -> Type {
        match self {
            Self::Int => Type::Int,
            Self::Float => Type::Float,
            Self::Bool => Type::Bool,
            Self::String => Type::String,
            Self::Floats => Type::Floats,
            Self::BigInt => Type::BigInt,
            Self::Decimal => Type::Decimal,
            Self::Matrix => Type::Matrix,
            Self::Rational => Type::Rational,
            Self::Complex => Type::Complex,
        }
    }
}
impl Type {
    pub fn scalar(self) -> Option<Scalar> {
        Some(match self {
            Self::Int => Scalar::Int,
            Self::Float => Scalar::Float,
            Self::Bool => Scalar::Bool,
            Self::String => Scalar::String,
            Self::Floats => Scalar::Floats,
            Self::BigInt => Scalar::BigInt,
            Self::Decimal => Scalar::Decimal,
            Self::Matrix => Scalar::Matrix,
            Self::Rational => Scalar::Rational,
            Self::Complex => Scalar::Complex,
            _ => return None,
        })
    }
    pub fn is_concrete(self) -> bool {
        !matches!(self, Self::Parameter(_) | Self::ArrayParameter(_))
    }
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
    pub recoverable: bool,
}

impl Diagnostic {
    pub fn new(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            message: message.into(),
            recoverable: false,
        }
    }
}

impl Diagnostic {
    pub fn domain(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            message: message.into(),
            recoverable: true,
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
            Self::Eq | Self::Ne if input != Type::Unit && input.is_concrete() => Some(Type::Bool),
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
    Index(Box<Expr>, Box<Expr>),
    Recover(Box<Expr>, Option<String>, Box<Expr>),
    RecordNew(u32, Vec<Expr>),
    Member(Box<Expr>, String),
    MemberSet(Box<Expr>, String, Box<Expr>),
    IndexSet(Box<Expr>, Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Binary(Box<Expr>, Op, Box<Expr>),
    Call(String, Vec<Expr>),
    GenericCall(String, Vec<Type>, Vec<Expr>),
    Array(ArrayOp, Scalar, Vec<Expr>),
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
    Throw(Expr),
    Return(Option<Expr>),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    Expr(Expr),
}

#[derive(Clone, Debug)]
pub struct Function {
    pub span: Span,
    pub name: String,
    pub type_params: Vec<String>,
    pub params: Vec<(String, Type)>,
    pub result: Type,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug)]
pub struct RecordDef {
    pub name: String,
    pub fields: Vec<(String, Type)>,
}

impl RecordDef {
    pub fn field(&self, name: &str) -> Option<(usize, Type)> {
        self.fields
            .iter()
            .enumerate()
            .find_map(|(i, (field, ty))| (field == name).then_some((i, *ty)))
    }
    pub fn types(&self) -> Vec<Type> {
        self.fields.iter().map(|(_, ty)| *ty).collect()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Program {
    pub functions: Vec<Function>,
    pub records: Vec<RecordDef>,
}

/// Generic array intrinsics become a concrete typed IR operation, not a
/// dynamically typed builtin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrayOp {
    New,
    Len,
    IsEmpty,
    Get,
    Set,
    Push,
    Pop,
    Remove,
    Insert,
    Concat,
    Slice,
    Reverse,
    Contains,
    IndexOf,
    Count,
    Repeat,
    Swap,
    First,
    Last,
    Clear,
    Dedup,
}
impl ArrayOp {
    pub const ALL: [Self; 21] = [
        Self::New,
        Self::Len,
        Self::IsEmpty,
        Self::Get,
        Self::Set,
        Self::Push,
        Self::Pop,
        Self::Remove,
        Self::Insert,
        Self::Concat,
        Self::Slice,
        Self::Reverse,
        Self::Contains,
        Self::IndexOf,
        Self::Count,
        Self::Repeat,
        Self::Swap,
        Self::First,
        Self::Last,
        Self::Clear,
        Self::Dedup,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::New => "array.new",
            Self::Len => "array.len",
            Self::IsEmpty => "array.is_empty",
            Self::Get => "array.get",
            Self::Set => "array.set",
            Self::Push => "array.push",
            Self::Pop => "array.pop",
            Self::Remove => "array.remove",
            Self::Insert => "array.insert",
            Self::Concat => "array.concat",
            Self::Slice => "array.slice",
            Self::Reverse => "array.reverse",
            Self::Contains => "array.contains",
            Self::IndexOf => "array.index_of",
            Self::Count => "array.count",
            Self::Repeat => "array.repeat",
            Self::Swap => "array.swap",
            Self::First => "array.first",
            Self::Last => "array.last",
            Self::Clear => "array.clear",
            Self::Dedup => "array.dedup",
        }
    }
    pub fn lookup(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|op| op.name() == name)
    }
    pub fn signature(self, element: Scalar, count: usize) -> Option<(Vec<Type>, Type)> {
        if self == Self::New {
            return (count <= 4096).then(|| (vec![element.ty(); count], Type::Array(element)));
        }
        let a = Type::Array(element);
        let t = element.ty();
        let i = Type::Int;
        let b = Type::Bool;
        let (types, result) = match self {
            Self::Len => (vec![a], i),
            Self::IsEmpty => (vec![a], b),
            Self::Get => (vec![a, i], t),
            Self::Set | Self::Insert => (vec![a, i, t], a),
            Self::Push => (vec![a, t], a),
            Self::Pop | Self::Reverse | Self::Clear | Self::Dedup => (vec![a], a),
            Self::Remove => (vec![a, i], a),
            Self::Concat => (vec![a, a], a),
            Self::Slice | Self::Swap => (vec![a, i, i], a),
            Self::Contains => (vec![a, t], b),
            Self::IndexOf | Self::Count => (vec![a, t], i),
            Self::Repeat => (vec![t, i], a),
            Self::First | Self::Last => (vec![a], t),
            Self::New => unreachable!(),
        };
        (types.len() == count).then_some((types, result))
    }
}
