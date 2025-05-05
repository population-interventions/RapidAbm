use rand::{rngs::StdRng, seq::SliceRandom, RngCore, SeedableRng};
use std::collections::{BTreeMap, HashMap};
use std::{self, convert::TryInto, error::Error, path::Path, path::PathBuf};

use csv;
use serde::{Deserialize, Serialize};
use serde_json;
use structmap::FromMap;
use structmap_derive::FromMap;

use agent;
use cov_matrix::CovMatrixSet;
use dist;
use error;
use policy;
use protection::{ProtFileType, ProtectionParameters};
use simulation::{self, GlobalParameters};
use util;
use vaccine::VaccineWave;

#[derive(Default, Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct PolicyParameters {
	pub(crate) stage: u32,
	pub(crate) min_days: u32,
	pub(crate) up_hosp: Option<u32>,
	pub(crate) down_hosp: Option<u32>,
	pub(crate) up_track_new: Option<u32>,
	pub(crate) down_track_new: Option<u32>,
	pub(crate) tr_up_period: Option<u32>,
	pub(crate) tr_down_period: Option<u32>,
	pub(crate) trace_mult: f64,
	pub(crate) notice_isolate: f64,
	pub(crate) track_isolate: f64,
	pub(crate) iso_chance: f64,
	pub(crate) isolate_effect_mult: f64,
	pub(crate) mask_zero_at: u32,
	pub(crate) mask_20: f64,
	pub(crate) mask_100: f64,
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

#[derive(FromMap, Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct DiseaseParameters {
	pub(crate) symptomatic_time: f64,
	pub(crate) symptomatic_time_het_std: f64,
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
			|| self.symptomatic_time_het_std == -100.0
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
			symptomatic_time_het_std: -100.0,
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
	cov_matrix: Option<Box<PathBuf>>,
	cov_row: Option<u32>,
}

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

fn get_percentile(
	cov_set: &mut CovMatrixSet,
	record: &ParameterRow,
	force: &Option<f64>,
	rng: &mut StdRng,
) -> Result<Option<f64>, Box<dyn Error>> {
	if let Some(v) = force {
		return Ok(Some(*v));
	}
	if record.cov_matrix.is_none() || record.cov_row.is_none() {
		if let Some(row) = record.cov_row {
			return error::error_dyn(format!("Covariance row {:?} found with no file", row));
		} else if let Some(file) = &record.cov_matrix {
			return error::error_dyn(format!("Covariance file {:?} found with no row", file));
		}
		return Ok(None);
	}
	let value = cov_set.get_correlated_percentiles(record.cov_matrix.as_ref().unwrap(), record.cov_row.unwrap(), rng)?;
	Ok(Some(value))
}

fn read_row_value(
	record: &ParameterRow,
	maybe_percentile: &Option<f64>,
	cov_set: &mut CovMatrixSet,
	rng: &mut StdRng,
) -> Result<structmap::value::Value, Box<dyn Error>> {
	let percentile = get_percentile(cov_set, record, maybe_percentile, rng)?;
	Ok(structmap::value::Value::new(
		dist::DistType::get_distribution(record.distribution, record.mean, record.std, record.min, record.max)?
			.draw_maybe_percentile(&percentile, rng)?,
	))
}

#[rustfmt::skip]
fn read_disease_files_table(
	config: &simulation::SimConfig,
	cov_set: &mut CovMatrixSet,
	rng: &mut StdRng,
) -> Result<Vec<DiseaseParameters>, Box<dyn Error>> {
	let mut disease_list: Vec<DiseaseParameters> = Vec::new();
	let mut base_disease: Option<DiseaseParameters> = None;
	for path in config.disease.disease_variants.iter() {
		println!("Reading disease file: {:?}", path);
		let rdr = csv::Reader::from_path(path.as_path());
		let mut map = structmap::GenericMap::new();
		for result in rdr?.deserialize() {
			let record: ParameterRow = result?;
			let value = read_row_value(&record, &config.disease.disease_percentile, cov_set, rng)?;
			map.insert(record.parameter, value);
		}
		if (&map).len() != DiseaseParameters::field_count() {
			println!("{:?}", map);
			return error::error("Incorrect field count in disease file");
		}
		let mut dis = DiseaseParameters::from_genericmap(map);
		if dis.has_default() {
			println!("{:?}", dis);
			return error::error("Missing row in disease file");
		}
		if dis.base_disease >= 0.0 {
			let base = disease_list.get(dis.base_disease as usize);
			if let Some(base) = base {
				// Subsequent diseases are read as multipliers, mostly on the odds scale, to apply to the base diease.
				// This is after the random values for the base disease have been drawn.
				dis.symptomatic_time            = base.symptomatic_time      * dis.symptomatic_time;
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

fn read_sim_parameters(
	sim_config: &simulation::SimConfig,
	cov_set: &mut CovMatrixSet,
	rng: &mut StdRng,
) -> Result<GlobalParameters, Box<dyn Error>> {
	println!("Reading sim parameters file: {:?}", &*sim_config.global.parameter_file);
	let rdr = csv::Reader::from_path(&*sim_config.global.parameter_file);
	let mut map = structmap::GenericMap::new();
	for result in rdr?.deserialize() {
		let record: ParameterRow = result?;
		let value = read_row_value(&record, &sim_config.global.param_percentile, cov_set, rng)?;
		map.insert(record.parameter, value);
	}
	if (&map).len() != GlobalParameters::field_count() {
		println!("{:?}", map);
		return error::error("Incorrect field count in simulation parameter file");
	}
	let dis = GlobalParameters::from_genericmap(map);
	if dis.has_default() {
		println!("{:?}", dis);
		return error::error("Missing row in simulation parameter file");
	}
	Ok(dis)
}

fn read_policy_file(config: &simulation::SimConfig) -> Result<Vec<PolicyParameters>, Box<dyn Error>> {
	println!("Reading policy file: {:?}", &*config.policy.policy_file);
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
	println!("Reading work schedule file: {:?}", &*config.agent.work_schedule_file);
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
		println!("Reading vaccine offsets file: {:?}", &**file);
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

const ODDS_RATIO_PARAM_COUNT: usize = 10;
fn process_odds_ratio_protection_file(map: BTreeMap<String, Value>) -> Result<ProtectionParameters, Box<dyn Error>> {
	let fatality = read_number_from_map("fatality", "Cannot read fatality from protection file", &map)?;
	let infectivity = read_number_from_map("infectivity", "infectivity not found", &map)?;
	let disease_prot_chance = read_number_from_map("disease_prot_chance", "disease_prot_chance not found", &map)?;
	let post_immunity_days = read_number_from_map("post_immunity_days", "post_immunity_days not found", &map)?;
	let immunity_ramp_days = read_number_from_map("immunity_ramp_days", "immunity_ramp_days not found", &map)?;
	let wane_delay = read_number_from_map("wane_delay", "wane_delay not found", &map)?;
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
		post_immunity_days: post_immunity_days,
		immunity_ramp_days: immunity_ramp_days,
		disease: util::odds_to_pr(disease),
		disease_wane: wane_all,
		disease_prot_chance: disease_prot_chance,
		symptomatic: util::odds_to_pr(symptomatic),
		symptomatic_wane: wane_all,
		hosp: util::odds_to_pr(hosp),
		hosp_wane: wane_all,
		fatality: fatality,
		fatality_wane: wane_all,
		wane_delay: wane_delay,
		escape_factor: escape_factor,
		base_protection: base_protection,
	};
	Ok(prot)
}

#[rustfmt::skip]
fn read_protection_files(
	file_list: &Vec<(Box<PathBuf>, ProtFileType)>,
	force_percentile: &Option<f64>,
	cov_set: &mut CovMatrixSet,
	rng: &mut StdRng,
) -> Result<Vec<ProtectionParameters>, Box<dyn Error>> {
	let mut prot_list: Vec<ProtectionParameters> = Vec::new();
	for (path, file_type) in file_list.iter() {
		println!("Reading protection file: {:?}", path);
		let rdr = csv::Reader::from_path(path.as_path());
		let mut map = structmap::GenericMap::new();
		for result in rdr?.deserialize() {
			let record: ParameterRow = result?;
			let value = read_row_value(&record, force_percentile, cov_set, rng)?;
			map.insert(record.parameter, value);
		}
		if *file_type == ProtFileType::Direct && (&map).len() != ProtectionParameters::field_count() {
			println!("{:?}", map);
			return error::error("Incorrect field count in protection file");
		}
		if *file_type == ProtFileType::OddsRatioMethod && (&map).len() != ODDS_RATIO_PARAM_COUNT {
			println!("{:?}", map);
			return error::error("Incorrect field count in protection file");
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
				dis.disease_prot_chance = base.disease_prot_chance * dis.disease_prot_chance;
				dis.post_immunity_days  = base.post_immunity_days  * dis.post_immunity_days;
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
	println!("Reading vaccine waves file: {:?}", &*config.vaccine.vaccine_schedule);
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
		let mut cov_set = CovMatrixSet::new();
		Ok(DrawParams {
			vaccine_waves: read_vaccine_waves(config)?,
			vaccine_protection: read_protection_files(
				&config.vaccine.vaccine_prot,
				&config.vaccine.vaccine_percentile,
				&mut cov_set,
				&mut StdRng::seed_from_u64(master_rng.next_u64()),
			)?,
			diseases: read_disease_files_table(&config, &mut cov_set, &mut StdRng::seed_from_u64(master_rng.next_u64()))?,
			disease_protection: read_protection_files(
				&config.disease.post_disease_prot,
				&config.disease.disease_percentile,
				&mut cov_set,
				&mut StdRng::seed_from_u64(master_rng.next_u64()),
			)?,
			vaccine_schedule_offsets: read_vaccine_scheule_offests_file(&config, &mut StdRng::seed_from_u64(master_rng.next_u64()))?,
			policy: read_policy_file(&config)?,
			work_schedule: read_work_schedule_file(&config)?,
			global: read_sim_parameters(&config, &mut cov_set, &mut StdRng::seed_from_u64(master_rng.next_u64()))?,
		})
	}
}
