use serde::Serialize;
use serde_json;

pub trait FieldCount {
	fn field_count() -> usize;
}

impl<T> FieldCount for T
where
	T: Default + Serialize,
{
	fn field_count() -> usize {
		let default_instance = T::default();
		match serde_json::to_value(default_instance).unwrap() {
			serde_json::Value::Object(map) => map.len(),
			_ => panic!("Expected struct to serialize to an object"),
		}
	}
}
