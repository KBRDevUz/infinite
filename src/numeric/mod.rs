pub mod bigint;
pub mod complex;
pub mod decimal;
pub mod matrix;
pub mod polynomial;
pub mod rational;
pub mod sampled;
pub type NumericResult<T> = std::result::Result<T, String>;
