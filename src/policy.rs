use std::error::Error;
use serde::Deserialize;

use agent::WorkType;
use simulation::SimConfig;
use input;

#[derive(Default, Debug, Deserialize, Clone)]
pub struct PolicyStage {
	pub(crate) stage: u32,
	pub(crate) up_hosp: Option<u32>,
	pub(crate) down_hosp: Option<u32>,
	pub(crate) up_track: Option<u32>,
	pub(crate) down_track: Option<u32>,
	pub(crate) trace_mult: f64,
	pub(crate) notice_isolate: f64,
	pub(crate) track_isolate: f64,
	pub(crate) isolate_effectiveness: f64,
	pub(crate) mask_10: f64, // TODO cache these like the disease 10 to 90 parameters.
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

pub struct Policy {
	pub current_stage: u32,
	stage_parameters: Vec<PolicyStage>,
}

impl Policy {
	pub fn new(config: &SimConfig) -> Result<Self, Box<dyn Error>> {
		let policy = Policy {
			current_stage: config.init_stage,
			stage_parameters: input::read_policy_file(config)?,
		};
		Ok(policy)
	}
	
	pub fn super_spread_chance(self: &Self) -> f64 {
		self.stage_parameters.get(self.current_stage as usize).unwrap().spread_freq
	}
	pub fn gather_chance(self: &Self) -> f64 {
		self.stage_parameters.get(self.current_stage as usize).unwrap().gather_freq
	}
	pub fn gather_radius(self: &Self) -> f64 {
		self.stage_parameters.get(self.current_stage as usize).unwrap().gather_radius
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
