use rand::{RngCore, SeedableRng, rngs::StdRng};
use std::collections::BTreeMap;
use std::{convert::TryInto, error::Error, path::PathBuf};

use csv;
use serde::{Deserialize, Serialize};

use crate::cov_matrix::CovMatrixSet;
use crate::dist;
use crate::error;
use crate::param_readers::disease_params::DiseaseParameters;
use crate::param_readers::global_params::GlobalParameters;
use crate::param_readers::param_row::ParameterRow;
use crate::param_readers::protection_params::ProtectionParameters;
use crate::param_readers::track_params::TrackParameters;
use crate::policy;
use crate::simulation;
use crate::vaccine::VaccineWave;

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
	pub(crate) self_track_odds_mult: f64,
	pub(crate) notice_isolate: f64,
	pub(crate) track_isolate: f64,
	pub(crate) iso_chance: f64,
	pub(crate) isolate_effect_mult: f64,
	pub(crate) incursion_mult: f64,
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

fn read_policy_file(policy_file: &PathBuf) -> Result<Vec<PolicyParameters>, Box<dyn Error>> {
	println!("Reading policy file: {:?}", policy_file);
	let rdr = csv::Reader::from_path(policy_file);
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

fn read_policy_progression_days(config: &simulation::SimConfig) -> Result<Vec<(u32, Vec<PolicyParameters>)>, Box<dyn Error>> {
	let mut policy_days: Vec<(u32, Vec<PolicyParameters>)> = Vec::new();
	let mut last_day: i64 = -1;
	for (day, policy) in config.policy.policy_progression.iter() {
		policy_days.push((*day as u32, read_policy_file(&*policy)?));
		if *day < 0 {
			return error::error("Policy start day cannot be negative.");
		} else if last_day < 0 && *day != 0 {
			return error::error("First policy must start on day zero.");
		} else if *day <= last_day {
			return error::error("Policy start days must be listed in strictly ascending order.");
		}
		last_day = *day;
	}
	if policy_days.len() < 1 {
		return error::error("Policy progression must contain at least one policy.");
	}
	Ok(policy_days)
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
	pub policy_progression: Vec<(u32, Vec<PolicyParameters>)>,
	pub work_schedule: policy::WorkSchedule,
	pub global: GlobalParameters,
	pub track: TrackParameters,
}

impl DrawParams {
	pub fn new(config: &simulation::SimConfig, master_rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let mut cov_set = CovMatrixSet::new();
		Ok(DrawParams {
			vaccine_waves: read_vaccine_waves(config)?,
			vaccine_protection: ProtectionParameters::read_and_draw(
				&config.vaccine.vaccine_prot,
				&config.vaccine.vaccine_percentile,
				&mut cov_set,
				&mut StdRng::seed_from_u64(master_rng.next_u64()),
			)?,
			diseases: DiseaseParameters::read_and_draw(&config, &mut cov_set, &mut StdRng::seed_from_u64(master_rng.next_u64()))?,
			disease_protection: ProtectionParameters::read_and_draw(
				&config.disease.post_disease_prot,
				&config.disease.disease_percentile,
				&mut cov_set,
				&mut StdRng::seed_from_u64(master_rng.next_u64()),
			)?,
			vaccine_schedule_offsets: read_vaccine_scheule_offests_file(&config, &mut StdRng::seed_from_u64(master_rng.next_u64()))?,
			policy_progression: read_policy_progression_days(&config)?,
			work_schedule: read_work_schedule_file(&config)?,
			global: GlobalParameters::read_and_draw(&config, &mut cov_set, &mut StdRng::seed_from_u64(master_rng.next_u64()))?,
			track: TrackParameters::read_and_draw(&config, &mut cov_set, &mut StdRng::seed_from_u64(master_rng.next_u64()))?,
		})
	}
}
