use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use std::collections::{HashMap, HashSet};
use std::{error::Error, path::Path};

use csv;
use serde::{Deserialize, Serialize};
use structmap::FromMap;
use structmap_derive::FromMap;

use agent;
use dist;
use simulation::{self, SimConfig};

#[derive(Default, FromMap, Debug)]
pub struct SimParameters {
	pub(crate) incubation_days: f64,
	pub(crate) incubation_infective_time_prop: f64,
	pub(crate) infectious_days: f64,
	pub(crate) asymptomatic_prop: f64,
	pub(crate) asymptomatic_at_10: f64,
	pub(crate) asymptomatic_at_90: f64,
	pub(crate) asymptomatic_infectiousness: f64,
	pub(crate) fatality_risk_at_10: f64,
	pub(crate) fatality_risk_at_90: f64,
	pub(crate) hosp_risk_at_10: f64,
	pub(crate) hosp_risk_at_90: f64,
	pub(crate) hosp_days: f64,
	pub(crate) icu_hosp_risk: f64,
	pub(crate) icu_days: f64,
}

#[derive(Debug, Deserialize)]
pub struct ParameterRow {
	parameter: String,
	mean: f64,
	std: f64,
	min: f64,
	max: f64,
	distribution: dist::DistType,
}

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

pub fn read_parameters_table(
	config: &simulation::SimConfig,
	rng: &mut StdRng,
) -> Result<SimParameters, Box<dyn Error>> {
	let mut rdr = csv::Reader::from_path(&*config.parameter_file);
	let mut map = structmap::GenericMap::new();
	for result in rdr?.deserialize() {
		let record: ParameterRow = result?;
		map.insert(
			record.parameter,
			structmap::value::Value::new(dist::draw_generic(
				&record.distribution,
				record.mean,
				record.std,
				record.min,
				record.max,
				rng,
			)),
		);
	}
	Ok(SimParameters::from_genericmap(map))
}
