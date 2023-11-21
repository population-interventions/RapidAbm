use std::{env, error::Error, ffi::OsString, fs::File, io, process};

use std::path::Path;

use csv;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct Record {
	#[serde(rename = "totalAgents")]
	agent_prop: f64,
	#[serde(rename = "age")]
	age: u32,
	#[serde(rename = "essentialCount")]
	essential_prop: f64,
	#[serde(rename = "workerCount")]
	worker_prop: f64,
	#[serde(rename = "studentCount")]
	student_prop: f64,
	#[serde(rename = "succeptMult")]
	susceptibility: f64,
}

fn example(file: &Path) -> Result<Vec<Record>, Box<dyn Error>> {
	let mut rdr = csv::Reader::from_path(file);
	let mut rows: Vec<Record> = Vec::new();
	let mut total_agents: f64 = 0.0;
	for result in rdr?.deserialize() {
		let mut record: Record = result?;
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

pub fn get_population_structure(file: &Box<&Path>) {
	print!("{:?}", example(file.as_ref()));
}
