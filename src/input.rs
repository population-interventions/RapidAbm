use std::{error::Error, path::Path};

use csv;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Cohort {
	#[serde(rename = "age")]
	pub age: u32,
	#[serde(rename = "essentialProp")]
	pub essential_prop: f64,
	#[serde(rename = "workerProp")]
	pub worker_prop: f64,
	#[serde(rename = "studentProp")]
	pub student_prop: f64,
	#[serde(rename = "succeptMult")]
	pub susceptibility: f64,
	pub speed_mult: f64,
	pub move_mean: f64,
	pub move_std: f64,
}

pub fn get_population_structure(file: &Path) -> Result<Vec<Cohort>, Box<dyn Error>> {
	let mut rdr = csv::Reader::from_path(file);
	let mut rows: Vec<Cohort> = Vec::new();
	for result in rdr?.deserialize() {
		let mut record: Cohort = result?;
		rows.push(record);
	}
	Ok(rows)
}
