use crate::{
    ast::{Scalar, Type},
    numeric::{
        bigint::BigInt, complex::Complex, decimal::Decimal, matrix::Matrix, rational::Rational,
    },
};
use std::{fmt, sync::Arc};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(Arc<str>),
    Floats(Arc<[f64]>),
    BigInt(Arc<BigInt>),
    Decimal(Arc<Decimal>),
    Matrix(Arc<Matrix>),
    Rational(Arc<Rational>),
    Complex(Complex),
    Array(Arc<ArrayValue>),
    Record(Arc<RecordValue>),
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
            Self::Rational(_) => Type::Rational,
            Self::Complex(_) => Type::Complex,
            Self::Array(value) => Type::Array(value.element()),
            Self::Record(value) => Type::Record(value.id),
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
            Self::Rational(v) => write!(f, "{v}"),
            Self::Complex(v) => write!(f, "{v}"),
            Self::Array(value) => {
                f.write_str("[")?;
                for (i, item) in value.items().iter().enumerate() {
                    if i != 0 {
                        f.write_str(", ")?;
                    }
                    if let Value::String(text) = item {
                        write!(f, "{:?}", text.as_ref())?;
                    } else {
                        write!(f, "{item}")?;
                    }
                }
                f.write_str("]")
            }
            Self::Record(value) => {
                write!(f, "{}(", value.label)?;
                for (index, item) in value.items.iter().enumerate() {
                    if index != 0 {
                        f.write_str(", ")?;
                    }
                    if let Value::String(text) = item {
                        write!(f, "{:?}", text.as_ref())?;
                    } else {
                        write!(f, "{item}")?;
                    }
                }
                f.write_str(")")
            }
            Self::Unit => f.write_str("unit"),
        }
    }
}

/// Immutable homogeneous flat collection. Construction validates logical
/// payload size and element types; reference-counted leaves can be shared.
#[derive(Clone, Debug, PartialEq)]
pub struct ArrayValue {
    element: Scalar,
    items: Vec<Value>,
}
impl ArrayValue {
    pub(crate) const MAX_LEN: usize = 4096;
    const MAX_PAYLOAD: usize = 4 * 1024 * 1024;
    pub(crate) fn new(element: Scalar, items: Vec<Value>) -> std::result::Result<Self, String> {
        if items.len() > Self::MAX_LEN {
            return Err("array length limit exceeded".into());
        }
        let mut payload = 0usize;
        for item in &items {
            if item.ty() != element.ty() {
                return Err("array element type mismatch".into());
            }
            let data = match item {
                Value::String(s) => s.len(),
                Value::Floats(v) => {
                    if v.len() > 4096 || v.iter().any(|v| !v.is_finite()) {
                        return Err("invalid array float vector".into());
                    }
                    v.len() * 8
                }
                Value::Float(v) if !v.is_finite() => return Err("nonfinite array element".into()),
                Value::Matrix(m) => m.data().len() * 8,
                Value::BigInt(v) => v.to_string().len(),
                Value::Decimal(v) => v.to_string().len(),
                Value::Rational(v) => v.to_string().len(),
                _ => 0,
            };
            payload = payload.saturating_add(data).saturating_add(64);
            if payload > Self::MAX_PAYLOAD {
                return Err("array payload limit exceeded".into());
            }
        }
        Ok(Self { element, items })
    }
    pub fn element(&self) -> Scalar {
        self.element
    }
    pub fn items(&self) -> &[Value] {
        &self.items
    }
}

/// Nominal, flat, bounded heterogeneous record. Only checked constructors can
/// populate storage. Cloning shares immutable leaves; updates copy on write.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordValue {
    id: u32,
    label: Arc<str>,
    items: Vec<Value>,
}

impl RecordValue {
    pub(crate) fn create(
        id: u32,
        label: &str,
        types: &[Type],
        items: Vec<Value>,
        span: crate::ast::Span,
    ) -> crate::ast::Result<Value> {
        use crate::ast::Diagnostic;
        if types.is_empty()
            || types.len() > 8
            || types.len() != items.len()
            || types.iter().zip(&items).any(|(ty, item)| {
                !(ty.scalar().is_some() || matches!(ty, Type::Array(_))) || item.ty() != *ty
            })
        {
            return Err(Diagnostic::new(span, "invalid record constructor"));
        }
        Ok(Value::Record(Arc::new(Self {
            id,
            label: label.into(),
            items,
        })))
    }

    pub(crate) fn get(
        value: Value,
        id: u32,
        index: usize,
        ty: Type,
        span: crate::ast::Span,
    ) -> crate::ast::Result<Value> {
        let Value::Record(record) = value else {
            return Err(crate::ast::Diagnostic::new(span, "expected record"));
        };
        if record.id != id {
            return Err(crate::ast::Diagnostic::new(
                span,
                "wrong nominal record type",
            ));
        }
        record
            .items
            .get(index)
            .filter(|v| v.ty() == ty)
            .cloned()
            .ok_or_else(|| crate::ast::Diagnostic::new(span, "invalid record field"))
    }

    pub(crate) fn set(
        value: Value,
        id: u32,
        index: usize,
        item: Value,
        span: crate::ast::Span,
    ) -> crate::ast::Result<Value> {
        let Value::Record(mut record) = value else {
            return Err(crate::ast::Diagnostic::new(span, "expected record"));
        };
        if record.id != id
            || record
                .items
                .get(index)
                .is_none_or(|old| old.ty() != item.ty())
        {
            return Err(crate::ast::Diagnostic::new(
                span,
                "invalid record field assignment",
            ));
        }
        Arc::make_mut(&mut record).items[index] = item;
        Ok(Value::Record(record))
    }
}

impl Value {
    /// Format without allocating an unbounded intermediate string. Used for
    /// all printed values, including arrays of large numeric/string leaves.
    pub fn render(&self, limit: usize) -> std::result::Result<String, String> {
        use std::fmt::Write;
        struct Bounded {
            out: String,
            limit: usize,
        }
        impl fmt::Write for Bounded {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                if s.len() > self.limit.saturating_sub(self.out.len()) {
                    return Err(fmt::Error);
                }
                self.out.push_str(s);
                Ok(())
            }
        }
        let mut buffer = Bounded {
            out: String::new(),
            limit,
        };
        write!(&mut buffer, "{self}").map_err(|_| "output limit exceeded".to_string())?;
        Ok(buffer.out)
    }
}
