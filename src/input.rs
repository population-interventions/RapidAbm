use rand::{rngs::StdRng, seq::SliceRandom, RngCore, SeedableRng};
use std::collections::{BTreeMap, HashMap};
use std::{self, convert::TryInto, error::Error, path::Path, path::PathBuf};

use csv;
use serde::{Deserialize, Serialize};
use serde_json;
use structmap::FromMap;
use structmap_derive::FromMap;

use agent;
use dist;
use error;
use policy;
use protection::{ProtFileType, ProtectionParameters};
use simulation::{self, GlobalParameters};
use util;
use vaccine::VaccineWave;

use crate::protection;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrackConfig {
	pub(crate) daily_trace_limit: f64,
	pub(crate) daily_trace_limit_std: f64,
	pub(crate) asymptomatic_track_mult: f64,
	pub(crate) notice_chance: f64,
	pub(crate) asymptomatic_notice_mult: f64,
	pub(crate) track_chance: f64,
	pub(crate) track_from_notice_chance: f64,
	pub(crate) track_from_notice_delay: u32,
	pub(crate) track_attempts: u32,
}

impl Default for TrackConfig {
	fn default() -> Self {
		TrackConfig {
			daily_trace_limit: 50.0,
			daily_trace_limit_std: 3.0,
			asymptomatic_track_mult: 0.5,
			notice_chance: 0.2,
			asymptomatic_notice_mult: 0.5,
			track_from_notice_chance: 0.5,
			track_from_notice_delay: 0,
			track_attempts: 3,
			track_chance: 0.8,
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
	pub(crate) vaccine_percentile: Option<f64>,
}

impl Default for VaccineConfig {
	fn default() -> Self {
		VaccineConfig {
			vaccine_schedule: Box::new(PathBuf::from("data/test/vaccine_schedule.csv")),
			schedule_offsets: None,
			vaccine_prot: vec![(Box::new(PathBuf::from("data/test/base_vaccine.csv")), ProtFileType::Direct)],
			vaccine_percentile: None,
		}
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiseaseConfig {
	pub(crate) hosp_admit_time_prop: f64,
	pub(crate) hosp_duration: u32,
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
			hosp_duration: 10,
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
	pub(crate) policy_file: Box<PathBuf>,
}

impl Default for PolicyConfig {
	fn default() -> Self {
		PolicyConfig {
			policy_file: Box::new(PathBuf::from("data/test/policy.csv")),
		}
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalibrationConfig {
	pub(crate) only_initial_cases_infect: Option<bool>,
	pub(crate) end_after_initial_cases: Option<bool>,
}

impl Default for CalibrationConfig {
	fn default() -> Self {
		CalibrationConfig {
			only_initial_cases_infect: None,
			end_after_initial_cases: None,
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

#[derive(Default, Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct PolicyParameters {
	pub(crate) stage: u32,
	pub(crate) min_days: u32,
	pub(crate) up_hosp: Option<u32>,
	pub(crate) down_hosp: Option<u32>,
	pub(crate) up_track: Option<u32>,
	pub(crate) down_track: Option<u32>,
	pub(crate) trace_mult: f64,
	pub(crate) notice_isolate: f64,
	pub(crate) track_isolate: f64,
	pub(crate) iso_chance: f64,
	pub(crate) isolate_effect_mult: f64,
	pub(crate) mask_10: f64,
	pub(crate) mask_90: f64,
	pub(crate) gmask_10: f64,
	pub(crate) gmask_90: f64,
	pub(crate) move_radius: f64,
	pub(crate) avoid_prop: f64,
	pub(crate) avoid_time: f64,
	pub(crate) gather_freq: f64,
	pub(crate) gather_radius: f64,
	pub(crate) spread_freq: f64,
	pub(crate) worker_prop: f64,
	pub(crate) essential_prop: f64,
	pub(crate) student_prop: f64,
}

#[derive(Default, Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct WorkScheduleRow {
	pub(crate) day_index: u32,
	pub(crate) school: f64,
	pub(crate) essential: f64,
	pub(crate) work: f64,
	pub(crate) gather: f64,
	pub(crate) gather_odds: f64,
	pub(crate) spread_odds: f64,
}

#[derive(FromMap, Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct DiseaseParameters {
	pub(crate) symptomatic_time: f64,
	pub(crate) infectious_post_sympt: f64,
	pub(crate) infectious_peak_prop: f64,
	pub(crate) infectious_start_prop: f64,
	pub(crate) peak_infectivity: f64,
	pub(crate) infectivity_het_std: f64,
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
	pub(crate) incursion_day: f64,
	pub(crate) replacement_chance: f64,
	pub(crate) escape_factor: f64,
	pub(crate) base_disease: f64,
}

impl DiseaseParameters {
	pub fn has_default(self: &Self) -> bool {
		self.symptomatic_time == -100.0
			|| self.infectious_post_sympt == -100.0
			|| self.infectious_peak_prop == -100.0
			|| self.infectious_start_prop == -100.0
			|| self.peak_infectivity == -100.0
			|| self.infectivity_het_std == -100.0
			|| self.asymptomatic_prop == -100.0
			|| self.asymptomatic_at_10 == -100.0
			|| self.asymptomatic_at_90 == -100.0
			|| self.asymptomatic_infectiousness == -100.0
			|| self.fatality_risk_at_10 == -100.0
			|| self.fatality_risk_at_90 == -100.0
			|| self.hosp_risk_at_10 == -100.0
			|| self.hosp_risk_at_90 == -100.0
			|| self.hosp_days == -100.0
			|| self.icu_hosp_risk == -100.0
			|| self.icu_days == -100.0
			|| self.incursion_day == -100.0
			|| self.replacement_chance == -100.0
			|| self.escape_factor == -100.0
			|| self.base_disease == -100.0
	}
}

impl Default for DiseaseParameters {
	fn default() -> Self {
		DiseaseParameters {
			symptomatic_time: -100.0,
			infectious_post_sympt: -100.0,
			infectious_peak_prop: -100.0,
			infectious_start_prop: -100.0,
			peak_infectivity: -100.0,
			infectivity_het_std: -100.0,
			asymptomatic_prop: -100.0,
			asymptomatic_at_10: -100.0,
			asymptomatic_at_90: -100.0,
			asymptomatic_infectiousness: -100.0,
			fatality_risk_at_10: -100.0,
			fatality_risk_at_90: -100.0,
			hosp_risk_at_10: -100.0,
			hosp_risk_at_90: -100.0,
			hosp_days: -100.0,
			icu_hosp_risk: -100.0,
			icu_days: -100.0,
			incursion_day: -100.0,
			replacement_chance: -100.0,
			escape_factor: -100.0,
			base_disease: -100.0,
		}
	}
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterRow {
	parameter: String,
	mean: f64,
	std: f64,
	min: f64,
	max: f64,
	distribution: dist::InputDistType,
	covariance_matrix: Option<Box<PathBuf>>,
	covariance_row: Option<u32>,
}

#[derive(Debug, Deserialize)]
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
	pub(crate) param_percentile: Option<f64>,
}

impl Default for GlobalConfig {
	fn default() -> Self {
		GlobalConfig {
			parameter_file: Box::new(PathBuf::from("data/test/sim_parameters.csv")),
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
	model_name: String,
	model_spec_path: String,
	draw_index: Option<u64>,
	output_dir: &String,
) -> Result<(simulation::SimConfig, StdRng), Box<dyn Error>> {
	// This function is extremely silly. I had unsolveable lifetime and ownership problems with
	// using a strongly typed json reader. Also, reading the config may end up having complicated
	// optional branches.
	let full_path_string = format!("{:}/{:}.json", model_spec_path, model_name);
	print!("Reading file: {:?}\n", &full_path_string);
	let path = Path::new(&full_path_string);
	let file = std::fs::File::open(path)?;
	let reader = std::io::BufReader::new(file);
	let raw_config: serde_json::Value = serde_json::from_reader(reader)?;

	let draw_index = draw_index.unwrap_or_else(|| serde_json::from_value(raw_config["draw_index"].clone()).unwrap());
	let mut master_rng = if serde_json::from_value(raw_config["fixed_draws"].clone()).unwrap() {
		StdRng::seed_from_u64(draw_index)
	} else {
		StdRng::from_entropy()
	};

	let config = simulation::SimConfig {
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
		out_path: Box::new(PathBuf::from(format!("{}/{}/", output_dir, draw_index))),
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
	Ok((config, master_rng))
}

pub fn get_population_structure(file: &Path) -> Result<Vec<Cohort>, Box<dyn Error>> {
	let rdr = csv::Reader::from_path(file);
	let mut rows: Vec<Cohort> = Vec::new();
	for result in rdr?.deserialize() {
		let record: Cohort = result?;
		rows.push(record);
	}
	Ok(rows)
}

pub fn get_workplace_matrix(file: &Path) -> Result<HashMap<agent::WorkType, WorkerDistribution>, Box<dyn Error>> {
	let rdr = csv::Reader::from_path(file);
	let mut map: HashMap<agent::WorkType, WorkerDistribution> = HashMap::new();
	for result in rdr?.deserialize() {
		let record: WorkerDistribution = result?;
		let work_type = record.work_type.clone();
		map.insert(work_type, record);
	}
	Ok(map)
}

#[rustfmt::skip]
fn read_disease_files_table(
	config: &simulation::SimConfig,
	rng: &mut StdRng,
) -> Result<Vec<DiseaseParameters>, Box<dyn Error>> {
	let mut disease_list: Vec<DiseaseParameters> = Vec::new();
	let mut base_disease: Option<DiseaseParameters> = None;
	for path in config.disease.disease_variants.iter() {
		let rdr = csv::Reader::from_path(path.as_path());
		let mut map = structmap::GenericMap::new();
		for result in rdr?.deserialize() {
			let record: ParameterRow = result?;
			map.insert(
				record.parameter,
				structmap::value::Value::new(dist::DistType::get_distribution(
					record.distribution,
					record.mean,
					record.std,
					record.min,
					record.max)?.draw_maybe_percentile(
					&config.disease.disease_percentile,
					rng,
				)?),
			);
		}
		let mut dis = DiseaseParameters::from_genericmap(map);
		if dis.has_default() {
			return error::error("Missing row in disease file");
		}
		if dis.base_disease >= 0.0 {
			let base = disease_list.get(dis.base_disease as usize);
			if let Some(base) = base {
				// Subsequent diseases are read as multipliers, mostly on the odds scale, to apply to the base diease.
				// This is after the random values for the base disease have been drawn.
				dis.symptomatic_time           = base.symptomatic_time      * dis.symptomatic_time;
				dis.infectious_post_sympt       = base.infectious_post_sympt * dis.infectious_post_sympt;
				dis.hosp_days                   = base.hosp_days             * dis.hosp_days;
				dis.icu_days                    = base.icu_days              * dis.icu_days;
				dis.peak_infectivity            = base.peak_infectivity      * dis.peak_infectivity;
				dis.infectious_peak_prop        = util::odds_to_pr(util::pr_to_odds(base.infectious_peak_prop       ) * dis.infectious_peak_prop);
				dis.infectious_start_prop       = util::odds_to_pr(util::pr_to_odds(base.infectious_start_prop      ) * dis.infectious_start_prop);
				dis.asymptomatic_prop           = util::odds_to_pr(util::pr_to_odds(base.asymptomatic_prop          ) * dis.asymptomatic_prop);
				dis.asymptomatic_at_10          = util::odds_to_pr(util::pr_to_odds(base.asymptomatic_at_10         ) * dis.asymptomatic_at_10);
				dis.asymptomatic_at_90          = util::odds_to_pr(util::pr_to_odds(base.asymptomatic_at_90         ) * dis.asymptomatic_at_90);
				dis.asymptomatic_infectiousness = util::odds_to_pr(util::pr_to_odds(base.asymptomatic_infectiousness) * dis.asymptomatic_infectiousness);
				dis.fatality_risk_at_10         = util::odds_to_pr(util::pr_to_odds(base.fatality_risk_at_10        ) * dis.fatality_risk_at_10);
				dis.fatality_risk_at_90         = util::odds_to_pr(util::pr_to_odds(base.fatality_risk_at_90        ) * dis.fatality_risk_at_90);
				dis.hosp_risk_at_10             = util::odds_to_pr(util::pr_to_odds(base.hosp_risk_at_10            ) * dis.hosp_risk_at_10);
				dis.hosp_risk_at_90             = util::odds_to_pr(util::pr_to_odds(base.hosp_risk_at_90            ) * dis.hosp_risk_at_90);
				dis.icu_hosp_risk               = util::odds_to_pr(util::pr_to_odds(base.icu_hosp_risk              ) * dis.icu_hosp_risk);
			} else {
				return error::error_dyn(format!("Missing base protection ID {:?} for {:?}.", dis.base_disease as usize, path));
			}
		}
		disease_list.push(dis);
	}
	Ok(disease_list)
}

fn read_sim_parameters(sim_config: &simulation::SimConfig, rng: &mut StdRng) -> Result<GlobalParameters, Box<dyn Error>> {
	let rdr = csv::Reader::from_path(&*sim_config.global.parameter_file);
	let mut map = structmap::GenericMap::new();
	for result in rdr?.deserialize() {
		let record: ParameterRow = result?;
		map.insert(
			record.parameter,
			structmap::value::Value::new(
				dist::DistType::get_distribution(record.distribution, record.mean, record.std, record.min, record.max)?
					.draw_maybe_percentile(&sim_config.global.param_percentile, rng)?,
			),
		);
	}
	let dis = GlobalParameters::from_genericmap(map);
	if dis.has_default() {
		return error::error("Missing row in simulation parameter file");
	}
	Ok(dis)
}

fn read_policy_file(config: &simulation::SimConfig) -> Result<Vec<PolicyParameters>, Box<dyn Error>> {
	let rdr = csv::Reader::from_path(&*config.policy.policy_file);
	let mut rows: Vec<PolicyParameters> = Vec::new();
	let mut stage = 0;
	for result in rdr?.deserialize() {
		let record: PolicyParameters = result?;
		if record.stage != stage {
			return error::error("Policy file stages must count up from zero.");
		}
		rows.push(record);
		stage += 1;
	}
	Ok(rows)
}

fn read_work_schedule_file(config: &simulation::SimConfig) -> Result<policy::WorkSchedule, Box<dyn Error>> {
	let rdr = csv::Reader::from_path(&*config.agent.work_schedule_file);
	let mut rows: Vec<WorkScheduleRow> = Vec::new();
	let mut day_index = 0;
	for result in rdr?.deserialize() {
		let record: WorkScheduleRow = result?;
		if record.day_index != day_index {
			return error::error("Work schedule file stages must count up from zero.");
		}
		rows.push(record);
		day_index += 1;
	}
	if day_index != 7 {
		return error::error("Work schedule file must contain seven days.");
	}
	let schedule = policy::WorkSchedule {
		school: match rows.iter().map(|x| x.school).collect::<Vec<f64>>().try_into() {
			Ok(arr) => arr,
			Err(_) => panic!(),
		},
		essential: match rows.iter().map(|x| x.essential).collect::<Vec<f64>>().try_into() {
			Ok(arr) => arr,
			Err(_) => panic!(),
		},
		work: match rows.iter().map(|x| x.work).collect::<Vec<f64>>().try_into() {
			Ok(arr) => arr,
			Err(_) => panic!(),
		},
		gather: match rows.iter().map(|x| x.gather).collect::<Vec<f64>>().try_into() {
			Ok(arr) => arr,
			Err(_) => panic!(),
		},
		gather_odds: match rows.iter().map(|x| x.gather_odds).collect::<Vec<f64>>().try_into() {
			Ok(arr) => arr,
			Err(_) => panic!(),
		},
		spread_odds: match rows.iter().map(|x| x.spread_odds).collect::<Vec<f64>>().try_into() {
			Ok(arr) => arr,
			Err(_) => panic!(),
		},
	};
	Ok(schedule)
}

fn read_vaccine_scheule_offests_file(config: &simulation::SimConfig, rng: &mut StdRng) -> Result<Vec<i32>, Box<dyn Error>> {
	if let Some(file) = &config.vaccine.schedule_offsets {
		let rdr = csv::Reader::from_path(&**file);
		let mut offsets = Vec::new();
		let mut required_id: u32 = 0;
		for result in rdr?.deserialize() {
			let record: ParameterRow = result?;
			let row_id: u32 = record.parameter.trim().parse()?;
			if row_id != required_id {
				return error::error("Parameter column of schedule_offsets must start at 0 and increment by 1");
			}
			offsets.push(dist::random_round(
				dist::DistType::get_distribution(record.distribution, record.mean, record.std, record.min, record.max)?
					.draw_maybe_percentile(&None, rng)?,
				rng,
			));
			required_id += 1;
		}
		Ok(offsets)
	} else {
		Ok(Vec::new())
	}
}

fn read_number_from_map(key: &str, err_string: &str, map: &BTreeMap<String, Value>) -> Result<f64, Box<dyn Error>> {
	let value = map
		.get(key)
		.ok_or(error::raw_error(&err_string))?
		.f64()
		.ok_or(error::raw_error(&err_string))?;
	Ok(value)
}

fn process_odds_ratio_protection_file(map: BTreeMap<String, Value>) -> Result<ProtectionParameters, Box<dyn Error>> {
	let fatality = read_number_from_map("fatality", "Cannot read fatality from protection file", &map)?;
	let infectivity = read_number_from_map("infectivity", "infectivity not found", &map)?;
	let step_or = read_number_from_map("step_odds_ratio", "step_odds_ratio not found", &map)?;
	let wane_all = read_number_from_map("wane_all", "wane_all not found", &map)?;
	let escape_factor = read_number_from_map("escape_factor", "escape_factor not found", &map)?;
	let base_protection = read_number_from_map("base_protection", "base_protection not found", &map)?;

	let hosp = util::pr_to_odds(fatality) * step_or;
	let symptomatic = hosp * step_or;
	let disease = symptomatic * step_or;

	let prot = ProtectionParameters {
		infectivity: infectivity,
		infectivity_wane: wane_all,
		disease: util::odds_to_pr(disease),
		disease_wane: wane_all,
		symptomatic: util::odds_to_pr(symptomatic),
		symptomatic_wane: wane_all,
		hosp: util::odds_to_pr(hosp),
		hosp_wane: wane_all,
		fatality: fatality,
		fatality_wane: wane_all,
		escape_factor: escape_factor,
		base_protection: base_protection,
	};
	Ok(prot)
}

#[rustfmt::skip]
fn read_protection_files(
	file_list: &Vec<(Box<PathBuf>, ProtFileType)>,
	force_percentile: &Option<f64>,
	rng: &mut StdRng,
) -> Result<Vec<ProtectionParameters>, Box<dyn Error>> {
	let mut prot_list: Vec<ProtectionParameters> = Vec::new();
	for (path, file_type) in file_list.iter() {
		let rdr = csv::Reader::from_path(path.as_path());
		let mut map = structmap::GenericMap::new();
		for result in rdr?.deserialize() {
			let record: ParameterRow = result?;
			map.insert(
				record.parameter,
				structmap::value::Value::new(dist::DistType::get_distribution(
					record.distribution,
					record.mean,
					record.std,
					record.min,
					record.max)?.draw_maybe_percentile(
					force_percentile,
					rng,
				)?),
			);
		}
		let mut dis = match file_type {
			ProtFileType::Direct => ProtectionParameters::from_genericmap(map),
			ProtFileType::OddsRatioMethod => process_odds_ratio_protection_file(map)?,
		};
		if dis.has_default() {
			println!("{:?}: {:?}", path, dis);
			return error::error("Missing row in protection file");
		}
		if dis.base_protection >= 0.0 {
			let base = prot_list.get(dis.base_protection as usize);
			if let Some(base) = base {
				// Waning is already on the log odds scale.
				dis.infectivity_wane = base.infectivity_wane * dis.infectivity_wane;
				dis.symptomatic_wane = base.symptomatic_wane * dis.symptomatic_wane;
				dis.hosp_wane        = base.hosp_wane        * dis.hosp_wane;
				dis.fatality_wane    = base.fatality_wane    * dis.fatality_wane;
				dis.infectivity      = util::odds_to_pr(util::pr_to_odds(base.infectivity) * dis.infectivity);
				dis.symptomatic      = util::odds_to_pr(util::pr_to_odds(base.symptomatic) * dis.symptomatic);
				dis.hosp             = util::odds_to_pr(util::pr_to_odds(base.hosp       ) * dis.hosp);
				dis.fatality         = util::odds_to_pr(util::pr_to_odds(base.fatality   ) * dis.fatality);
			} else {
				return error::error_dyn(format!("Missing base protection ID {:?} for {:?}.", dis.base_protection as usize, path));
			}
		}
		prot_list.push(dis);
	}

	for parameters in prot_list.iter_mut() {
		parameters.infectivity = util::pr_to_ln_odds(parameters.infectivity);
		parameters.disease = util::pr_to_ln_odds(parameters.disease);
		parameters.symptomatic = util::pr_to_ln_odds(parameters.symptomatic);
		parameters.hosp = util::pr_to_ln_odds(parameters.hosp);
		parameters.fatality = util::pr_to_ln_odds(parameters.fatality);
	}
	Ok(prot_list)
}

fn read_vaccine_waves(config: &simulation::SimConfig) -> Result<Vec<VaccineWave>, Box<dyn Error>> {
	let rdr = csv::Reader::from_path(&*config.vaccine.vaccine_schedule);
	let mut wave_list: Vec<VaccineWave> = Vec::new();
	for result in rdr?.deserialize() {
		let record: VaccineWave = result?;
		wave_list.push(record);
	}
	//print!("{:?}\n", &wave_list);
	Ok(wave_list)
}

pub struct DrawParams {
	pub vaccine_waves: Vec<VaccineWave>,
	pub vaccine_protection: Vec<ProtectionParameters>,
	pub diseases: Vec<DiseaseParameters>,
	pub disease_protection: Vec<ProtectionParameters>,
	pub vaccine_schedule_offsets: Vec<i32>,
	pub policy: Vec<PolicyParameters>,
	pub work_schedule: policy::WorkSchedule,
	pub global: GlobalParameters,
}

impl DrawParams {
	pub fn new(config: &simulation::SimConfig, master_rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		Ok(DrawParams {
			vaccine_waves: read_vaccine_waves(config)?,
			vaccine_protection: read_protection_files(
				&config.vaccine.vaccine_prot,
				&config.vaccine.vaccine_percentile,
				&mut StdRng::seed_from_u64(master_rng.next_u64()),
			)?,
			diseases: read_disease_files_table(&config, &mut StdRng::seed_from_u64(master_rng.next_u64()))?,
			disease_protection: read_protection_files(
				&config.disease.post_disease_prot,
				&config.disease.disease_percentile,
				&mut StdRng::seed_from_u64(master_rng.next_u64()),
			)?,
			vaccine_schedule_offsets: read_vaccine_scheule_offests_file(&config, &mut StdRng::seed_from_u64(master_rng.next_u64()))?,
			policy: read_policy_file(&config)?,
			work_schedule: read_work_schedule_file(&config)?,
			global: read_sim_parameters(&config, &mut StdRng::seed_from_u64(master_rng.next_u64()))?,
		})
	}
}
