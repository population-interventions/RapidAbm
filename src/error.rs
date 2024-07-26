use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct MyError;

#[derive(Debug, Clone, PartialEq)]
pub struct ModelSpecError {
	pub source: String,
}
pub fn raw_error(error: &str) -> ModelSpecError {
	ModelSpecError {
		source: String::from(error),
	}
}

pub fn error<T>(error: &'static str) -> Result<T, Box<dyn Error>> {
	Err(Box::new(ModelSpecError {
		source: String::from(error),
	}))
}

pub fn error_dyn<T>(error: String) -> Result<T, Box<dyn Error>> {
	Err(Box::new(ModelSpecError { source: error }))
}

impl fmt::Display for MyError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "my error")
	}
}

impl fmt::Display for ModelSpecError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "model spec error: {:?}", self.source)
	}
}

impl std::error::Error for ModelSpecError {}
