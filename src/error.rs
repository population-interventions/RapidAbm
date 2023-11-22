use std::error::Error;
use std::fmt;

#[derive(Debug, Clone)]
pub struct MyError;

#[derive(Debug, Clone)]
pub struct ModelSpecError<'a> {
	pub source: &'a str,
}

impl fmt::Display for MyError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "my error")
	}
}

impl<'a> fmt::Display for ModelSpecError<'a> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "model spec error: {:?}", self.source)
	}
}

impl<'a> std::error::Error for ModelSpecError<'a> {}
