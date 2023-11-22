use std::{env, error::Error, ffi::OsString, fs::File, io, process};

use std::path::Path;

use csv;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct PopStructure {
	#[serde(rename = "totalAgents")]
	pub agent_prop: f64,
	#[serde(rename = "age")]
	pub age: u32,
	#[serde(rename = "essentialCount")]
	pub essential_prop: f64,
	#[serde(rename = "workerCount")]
	pub worker_prop: f64,
	#[serde(rename = "studentCount")]
	pub student_prop: f64,
	#[serde(rename = "succeptMult")]
	pub susceptibility: f64,
}

pub fn get_population_structure(file: &Path) -> Result<Vec<PopStructure>, Box<dyn Error>> {
	let mut rdr = csv::Reader::from_path(file);
	let mut rows: Vec<PopStructure> = Vec::new();
	let mut total_agents: f64 = 0.0;
	for result in rdr?.deserialize() {
		let mut record: PopStructure = result?;
		record.essential_prop /= record.agent_prop;
		record.worker_prop /= record.agent_prop;
		record.student_prop /= record.agent_prop;
		total_agents += record.agent_prop;
		rows.push(record);
	}
	for record in rows.iter_mut() {
		record.agent_prop /= total_agents;
	}
	Ok(rows)
}
