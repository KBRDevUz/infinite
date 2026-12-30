use crate::{
    ast::Type,
    numeric::{bigint::BigInt, decimal::Decimal, matrix::Matrix},
};
use std::{fmt, rc::Rc};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(Rc<str>),
    Floats(Rc<[f64]>),
    BigInt(Rc<BigInt>),
    Decimal(Rc<Decimal>),
    Matrix(Rc<Matrix>),
    Unit,
}

impl Value {
    pub fn ty(&self) -> Type {
        match self {
            Self::Int(_) => Type::Int,
            Self::Float(_) => Type::Float,
            Self::Bool(_) => Type::Bool,
            Self::String(_) => Type::String,
            Self::Floats(_) => Type::Floats,
            Self::BigInt(_) => Type::BigInt,
            Self::Decimal(_) => Type::Decimal,
            Self::Matrix(_) => Type::Matrix,
            Self::Unit => Type::Unit,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int(v) => write!(f, "{v}"),
            Self::Float(v) => write!(f, "{v}"),
            Self::Bool(v) => write!(f, "{v}"),
            Self::String(v) => f.write_str(v),
            Self::Floats(values) => {
                f.write_str("[")?;
                for (index, value) in values.iter().enumerate() {
                    if index != 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{value}")?;
                }
                f.write_str("]")
            }
            Self::BigInt(v) => write!(f, "{v}"),
            Self::Decimal(v) => write!(f, "{v}"),
            Self::Matrix(v) => write!(f, "{v}"),
            Self::Unit => f.write_str("unit"),
        }
    }
}
