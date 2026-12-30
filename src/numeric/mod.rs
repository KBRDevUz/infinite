pub mod bigint;
pub mod complex;
pub mod rational;
pub mod polynomial;
pub mod sampled;
pub mod decimal;
pub mod matrix;
pub type NumericResult<T> = std::result::Result<T, String>;
