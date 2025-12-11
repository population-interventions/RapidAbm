use rand::{rngs::StdRng, seq::SliceRandom, RngCore, SeedableRng};
use std::collections::{BTreeMap, HashMap};
use std::{self, convert::TryInto, error::Error, path::Path, path::PathBuf};

use csv;
use serde::{Deserialize, Serialize};
use serde_json;
use structmap::FromMap;
use structmap_derive::FromMap;

use crate::agent;
use crate::dist;
use crate::error;
use crate::param_readers::protection_params::ProtFileType;
use crate::simulation;

fn f64_one() -> f64 {
	1.0
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrackConfig {
	pub(crate) track_file: Box<PathBuf>,
	pub(crate) track_attempts: u32,
	pub(crate) track_from_notice_delay: u32,
	pub(crate) param_percentile: Option<f64>,
	pub(crate) hit_adjust_average_days: u32,
	#[serde(default)]
	pub(crate) disable_contact_tracing: bool,
	#[serde(default = "f64_one")]
	pub(crate) notice_chance_mult: f64,
}

impl Default for TrackConfig {
	fn default() -> Self {
		TrackConfig {
			track_file: Box::new(PathBuf::from("data/test/track_parameters.csv")),
			track_attempts: 3,
			track_from_notice_delay: 0,
			hit_adjust_average_days: 7,
			param_percentile: None,
			disable_contact_tracing: false,
			notice_chance_mult: 1.0,
		}
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldConfig {
	pub(crate) world_width: u32,
	pub(crate) world_height: u32,
	pub(crate) gather_location_count: u32,
	pub(crate) work_location_count: u32,
	pub(crate) essential_location_count: u32,
	pub(crate) school_location_count: u32,
}

impl Default for WorldConfig {
	fn default() -> Self {
		WorldConfig {
			world_width: 60,
			world_height: 60,
			gather_location_count: 5,
			work_location_count: 5,
			essential_location_count: 5,
			school_location_count: 5,
		}
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InitConfig {
	pub(crate) stage: u32,
	pub(crate) infections: u32,
}

impl Default for InitConfig {
	fn default() -> Self {
		InitConfig { stage: 0, infections: 1 }
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentConfig {
	pub(crate) family_generator: simulation::FamilyGenerator,
	pub(crate) agent_count: u32,
	pub(crate) agent_speed: f64,
	pub(crate) population_file: Box<PathBuf>,
	pub(crate) work_radius: f64,
	pub(crate) workplace_matrix_file: Box<PathBuf>,
	pub(crate) work_schedule_file: Box<PathBuf>,
}

impl Default for AgentConfig {
	fn default() -> Self {
		AgentConfig {
			family_generator: simulation::FamilyGenerator::Victoria,
			agent_count: 50,
			agent_speed: 1.5,
			population_file: Box::new(PathBuf::from("data/test/pop.csv")),
			work_radius: 15.0,
			workplace_matrix_file: Box::new(PathBuf::from("data/test/workplace_matrix.csv")),
			work_schedule_file: Box::new(PathBuf::from("data/test/work_schedule.csv")),
		}
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VaccineConfig {
	pub(crate) vaccine_schedule: Box<PathBuf>,
	pub(crate) schedule_offsets: Option<Box<PathBuf>>,
	pub(crate) vaccine_prot: Vec<(Box<PathBuf>, ProtFileType)>,
	pub(crate) disable_per_vaccine: Option<Vec<bool>>,
	pub(crate) vaccine_percentile: Option<f64>,
	#[serde(default)]
	pub(crate) disable_component: bool,
}

impl Default for VaccineConfig {
	fn default() -> Self {
		VaccineConfig {
			vaccine_schedule: Box::new(PathBuf::from("data/test/vaccine_schedule.csv")),
			schedule_offsets: None,
			vaccine_prot: vec![(Box::new(PathBuf::from("data/test/base_vaccine.csv")), ProtFileType::Direct)],
			disable_per_vaccine: None,
			vaccine_percentile: None,
			disable_component: false,
		}
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiseaseConfig {
	pub(crate) hosp_admit_time_prop: f64,
	pub(crate) default_disease_id: Option<u32>,
	pub(crate) disease_variants: Vec<Box<PathBuf>>,
	pub(crate) post_disease_prot: Vec<(Box<PathBuf>, ProtFileType)>,
	pub(crate) infectivity_mult: f64,
	pub(crate) disease_percentile: Option<f64>,
}

impl Default for DiseaseConfig {
	fn default() -> Self {
		DiseaseConfig {
			infectivity_mult: 0.5,
			hosp_admit_time_prop: 0.8,
			default_disease_id: Some(0),
			disease_variants: vec![Box::new(PathBuf::from("data/test/disease_parameters.csv"))],
			post_disease_prot: vec![(
				Box::new(PathBuf::from("data/test/post_infection_immunity.csv")),
				ProtFileType::Direct,
			)],
			disease_percentile: None,
		}
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyConfig {
	pub(crate) policy_progression: Vec<(i64, Box<PathBuf>)>,
	pub(crate) max_stage: Option<u32>,
	pub(crate) min_stage: Option<u32>,
	pub(crate) fixed_stage: Option<u32>,
	pub(crate) mask_wearing_or: Option<f64>,
	pub(crate) good_mask_wearing_or: Option<f64>,
}

impl Default for PolicyConfig {
	fn default() -> Self {
		PolicyConfig {
			policy_progression: vec![(0, Box::new(PathBuf::from("data/test/policy.csv")))],
			max_stage: None,
			min_stage: None,
			fixed_stage: None,
			mask_wearing_or: None,
			good_mask_wearing_or: None,
		}
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalibrationConfig {
	pub(crate) only_initial_cases_infect: Option<bool>,
	pub(crate) end_after_initial_cases: Option<bool>,
	pub(crate) end_on_zero_cases: Option<bool>,
}

impl Default for CalibrationConfig {
	fn default() -> Self {
		CalibrationConfig {
			only_initial_cases_infect: None,
			end_after_initial_cases: None,
			end_on_zero_cases: None,
		}
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputConfig {
	#[serde(default)]
	pub(crate) output_gif: bool,
	#[serde(default)]
	pub(crate) output_init_vaccine: bool,
	#[serde(default)]
	pub(crate) output_verbose_init: bool,
	pub(crate) output_file: Option<Box<PathBuf>>,
	pub(crate) age_output_days: Option<Vec<u32>>,
}

impl Default for OutputConfig {
	fn default() -> Self {
		OutputConfig {
			output_gif: false,
			output_init_vaccine: false,
			output_verbose_init: false,
			output_file: None,
			age_output_days: None,
		}
	}
}

#[derive(Debug, Deserialize, Clone)]
pub struct Cohort {
	#[serde(rename = "age")]
	pub age: u32,
	#[serde(rename = "essential_prop")]
	pub essential_prop: f64,
	#[serde(rename = "worker_prop")]
	pub worker_prop: f64,
	#[serde(rename = "student_prop")]
	pub student_prop: f64,
	#[serde(rename = "non_work_prop")]
	pub none_prop: f64,
	#[serde(rename = "succept_mult")]
	pub susceptibility: f64,
	pub avoid_modifier: f64,
	pub speed_mult: f64,
	pub move_mean: f64,
	pub move_std: f64,
	pub work_radius_mult: f64,
}

#[derive(Debug, Deserialize)]
pub struct WorkerDistribution {
	work_type: agent::WorkType,
	pub place_essential: f64,
	pub place_school: f64,
	pub place_work: f64,
	pub place_gather: f64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalConfig {
	pub(crate) parameter_file: Box<PathBuf>,
	#[serde(default = "f64_one")]
	pub(crate) incursion_mult: f64,
	pub(crate) param_percentile: Option<f64>,
}

impl Default for GlobalConfig {
	fn default() -> Self {
		GlobalConfig {
			parameter_file: Box::new(PathBuf::from("data/test/sim_parameters.csv")),
			incursion_mult: 1.0,
			param_percentile: None,
		}
	}
}

pub fn deserialize_bool<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
	D: serde::de::Deserializer<'de>,
{
	let s: &str = serde::de::Deserialize::deserialize(deserializer)?;

	match s {
		"TRUE" => Ok(true),
		"FALSE" => Ok(false),
		_ => Err(serde::de::Error::unknown_variant(s, &["TRUE", "FALSE"])),
	}
}

fn value_to_path(value: serde_json::Value) -> Result<Box<PathBuf>, Box<dyn Error>> {
	let val: String = serde_json::from_value(value)?;
	Ok(Box::new(PathBuf::from(val)))
}

fn value_to_path_option(value: serde_json::Value) -> Option<Box<PathBuf>> {
	let path = value_to_path(value);
	if let Ok(path_ok) = path {
		Some(path_ok)
	} else {
		None
	}
}

fn value_to_number_option(value: serde_json::Value) -> Option<f64> {
	let out = serde_json::from_value(value);
	if let Ok(out_ok) = out {
		Some(out_ok)
	} else {
		None
	}
}

fn value_to_u32_option(value: serde_json::Value) -> Option<u32> {
	let out = serde_json::from_value(value);
	if let Ok(out_ok) = out {
		Some(f64::floor(out_ok) as u32)
	} else {
		None
	}
}

pub fn read_model_spec(
	model_name: &String,
	model_spec_path: &String,
	index: &Option<u64>,
	param_draw: &Option<u64>,
	sim_draw: &Option<u64>,
	output_dir: &String,
) -> Result<(simulation::SimConfig, StdRng, StdRng), Box<dyn Error>> {
	// This function is extremely silly. I had unsolveable lifetime and ownership problems with
	// using a strongly typed json reader. Also, reading the config may end up having complicated
	// optional branches.
	let full_path_string = format!("{:}/{:}.json", model_spec_path, model_name);
	print!("Reading file: {:?}\n", &full_path_string);
	let path = Path::new(&full_path_string);
	let file = std::fs::File::open(path)?;
	let reader = std::io::BufReader::new(file);
	let raw_config: serde_json::Value = serde_json::from_reader(reader)?;

	let index = index.unwrap_or_else(|| 0);
	let param_draw = param_draw.unwrap_or_else(|| serde_json::from_value(raw_config["param_draw"].clone()).unwrap());
	let param_rng = if serde_json::from_value(raw_config["fixed_param_draw"].clone()).unwrap() {
		StdRng::seed_from_u64(param_draw)
	} else {
		StdRng::from_entropy()
	};
	let sim_draw = sim_draw.unwrap_or_else(|| serde_json::from_value(raw_config["sim_draw"].clone()).unwrap());
	let sim_rng = if serde_json::from_value(raw_config["fixed_sim_draw"].clone()).unwrap() {
		StdRng::seed_from_u64(sim_draw)
	} else {
		StdRng::from_entropy()
	};

	let config = simulation::SimConfig {
		param_draw: param_draw,
		sim_draw: sim_draw,
		sim_days: serde_json::from_value(raw_config["sim_days"].clone()).unwrap(),
		global: serde_json::from_value::<GlobalConfig>(raw_config["global_params"].clone()).unwrap(),
		track: serde_json::from_value::<TrackConfig>(raw_config["contact_tracing"].clone()).unwrap(),
		world: serde_json::from_value::<WorldConfig>(raw_config["world_params"].clone()).unwrap(),
		init: serde_json::from_value::<InitConfig>(raw_config["init_params"].clone()).unwrap(),
		agent: serde_json::from_value::<AgentConfig>(raw_config["agent_params"].clone()).unwrap(),
		vaccine: serde_json::from_value::<VaccineConfig>(raw_config["vaccine_params"].clone()).unwrap(),
		disease: serde_json::from_value::<DiseaseConfig>(raw_config["disease_params"].clone()).unwrap(),
		policy: serde_json::from_value::<PolicyConfig>(raw_config["policy_params"].clone()).unwrap(),
		calibrate: serde_json::from_value::<Option<CalibrationConfig>>(raw_config["calibration"].clone()).unwrap(),
		output: serde_json::from_value::<OutputConfig>(raw_config["output"].clone()).unwrap(),
		out_path: Box::new(PathBuf::from(format!("{}/{}/", output_dir, index))),
	};

	if let Some(out_age_days) = &config.output.age_output_days {
		let mut prev_day = 0;
		for day in out_age_days.iter() {
			if *day == prev_day {
				if prev_day == 0 {
					return error::error("output.age_output_days cannot contain day 0.");
				}
				return error::error_dyn(format!("output.age_output_days contains duplicate days {:?}.", day));
			} else if *day < prev_day {
				return error::error_dyn(format!("output.age_output_days has disordered days [{:?}, {:?}].", prev_day, day));
			}
			prev_day = *day;
		}
	}

	//print!("{:?}\n", &config);
	Ok((config, param_rng, sim_rng))
}

pub fn get_population_structure(file: &Path) -> Result<Vec<Cohort>, Box<dyn Error>> {
	println!("Reading population file: {:?}", file);
	let rdr = csv::Reader::from_path(file);
	let mut rows: Vec<Cohort> = Vec::new();
	for result in rdr?.deserialize() {
		let record: Cohort = result?;
		rows.push(record);
	}
	Ok(rows)
}

pub fn get_workplace_matrix(file: &Path) -> Result<HashMap<agent::WorkType, WorkerDistribution>, Box<dyn Error>> {
	println!("Reading workplace matrix file: {:?}", file);
	let rdr = csv::Reader::from_path(file);
	let mut map: HashMap<agent::WorkType, WorkerDistribution> = HashMap::new();
	for result in rdr?.deserialize() {
		let record: WorkerDistribution = result?;
		let work_type = record.work_type.clone();
		map.insert(work_type, record);
	}
	Ok(map)
}
