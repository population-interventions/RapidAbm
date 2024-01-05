use std::collections::{HashMap, HashSet};
use std::{error::Error, path::Path};

use agent;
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
	#[serde(rename = "nonWorkerProp")]
	pub none_prop: f64,
	#[serde(rename = "succeptMult")]
	pub susceptibility: f64,
	pub speed_mult: f64,
	pub move_mean: f64,
	pub move_std: f64,
}

#[derive(Debug, Deserialize)]
pub struct WorkerDistribution {
	work_type: agent::WorkType,
	pub workplace_essential: f64,
	pub workplace_school: f64,
	pub workplace_work: f64,
	pub workplace_gather: f64,
}

pub fn get_population_structure(file: &Path) -> Result<Vec<Cohort>, Box<dyn Error>> {
	let mut rdr = csv::Reader::from_path(file);
	let mut rows: Vec<Cohort> = Vec::new();
	for result in rdr?.deserialize() {
		let record: Cohort = result?;
		rows.push(record);
	}
	Ok(rows)
}

pub fn get_workplace_matrix(
	file: &Path,
) -> Result<HashMap<agent::WorkType, WorkerDistribution>, Box<dyn Error>> {
	let mut rdr = csv::Reader::from_path(file);
	let mut map: HashMap<agent::WorkType, WorkerDistribution> = HashMap::new();
	for result in rdr?.deserialize() {
		let record: WorkerDistribution = result?;
		let work_type = record.work_type.clone();
		map.insert(work_type, record);
	}
	Ok(map)
}
