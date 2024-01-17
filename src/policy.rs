use std::error::Error;

use agent::WorkType;
use input::{self, PolicyParameters};
use simulation::{SimConfig, SimParameters};
use util;

use crate::MAX_AGE;

#[derive(Debug, Clone)]
pub struct PolicyStage {
	pub(crate) stage: u32,
	pub(crate) up_hosp: Option<u32>,
	pub(crate) down_hosp: Option<u32>,
	pub(crate) up_track: Option<u32>,
	pub(crate) down_track: Option<u32>,
	pub(crate) trace_mult: f64,
	pub(crate) notice_isolate: f64,
	pub(crate) track_isolate: f64,
	pub(crate) isolate_effect: f64,
	pub(crate) bad_mask_effect: f64,
	pub(crate) good_mask_effect: f64,
	pub(crate) mask_wearning: [f64; MAX_AGE as usize],
	pub(crate) good_mask_prop: [f64; MAX_AGE as usize],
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

pub struct Policy {
	pub current_stage: u32,
	stage_parameters: Vec<PolicyStage>,
}

impl PolicyStage {
	pub fn new(config: &SimConfig, parameters: &SimParameters, raw: &PolicyParameters) -> Self {
		let isolate_effect = parameters.isolation_effect;
		let bad_mask_effect = parameters.bad_mask_effect;
		let good_mask_effect = parameters.good_mask_effect;
		let isolate_effect =
			util::odds_to_pr(util::pr_to_odds(isolate_effect) * raw.isolate_effect_mult);

		PolicyStage {
			// There must be a better syntax for this.
			stage: raw.stage,
			up_hosp: raw.up_hosp,
			down_hosp: raw.down_hosp,
			up_track: raw.up_track,
			down_track: raw.down_track,
			trace_mult: raw.trace_mult,
			notice_isolate: raw.notice_isolate,
			track_isolate: raw.track_isolate,
			isolate_effect: isolate_effect,
			mask_wearning: util::generate_outcome_age_cache(1.0, raw.mask_10, raw.mask_90),
			good_mask_prop: util::generate_outcome_age_cache(1.0, raw.gmask_10, raw.gmask_90),
			bad_mask_effect: bad_mask_effect,
			good_mask_effect: good_mask_effect,
			move_radius: raw.move_radius,
			avoid_prop: raw.avoid_prop,
			avoid_time: raw.avoid_time,
			gather_freq: raw.gather_freq,
			gather_radius: raw.gather_radius,
			spread_freq: raw.spread_freq,
			worker_prop: raw.worker_prop,
			essential_prop: raw.essential_prop,
			student_prop: raw.student_prop,
		}
	}
}

impl Policy {
	pub fn new(config: &SimConfig, parameters: &SimParameters) -> Result<Self, Box<dyn Error>> {
		let raw_policy = input::read_policy_file(config)?;
		let mut stage_parameters = Vec::new();
		for raw in raw_policy.iter() {
			stage_parameters.push(PolicyStage::new(config, parameters, &raw));
		}
		let policy = Policy {
			current_stage: config.init_stage,
			stage_parameters: stage_parameters,
		};
		Ok(policy)
	}

	pub fn super_spread_chance(self: &Self) -> f64 {
		self.stage_parameters
			.get(self.current_stage as usize)
			.unwrap()
			.spread_freq
	}
	pub fn gather_chance(self: &Self) -> f64 {
		self.stage_parameters
			.get(self.current_stage as usize)
			.unwrap()
			.gather_freq
	}
	pub fn gather_radius(self: &Self) -> f64 {
		self.stage_parameters
			.get(self.current_stage as usize)
			.unwrap()
			.gather_radius
	}
	pub fn work_chance(self: &Self, work_type: &WorkType) -> f64 {
		// TODO have policies
		match work_type {
			WorkType::Essential => 0.8,
			WorkType::Gather => 0.5,
			WorkType::None => 0.0,
			WorkType::Student => 0.7,
			WorkType::Worker => 0.6,
		}
	}
}
