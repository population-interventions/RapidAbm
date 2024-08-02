use rand::rngs::StdRng;
use std::error::Error;

use agent::{Agent, WorkType};
use infection::InfectStatus;
use input::{self, PolicyParameters};
use observer::Observer;
use simulation::{SimConfig, SimParameters};

use dist;
use util;

use crate::MAX_AGE;

#[derive(Debug)]
pub struct WorkSchedule {
	pub(crate) school: [f64; 7],
	pub(crate) essential: [f64; 7],
	pub(crate) work: [f64; 7],
	pub(crate) gather: [f64; 7],
	pub(crate) gather_odds: [f64; 7],
	pub(crate) spread_odds: [f64; 7],
}

#[derive(Debug, Clone)]
pub struct PolicyStage {
	pub(crate) stage: u32,
	pub(crate) min_days: u32,
	pub(crate) up_hosp: Option<u32>,
	pub(crate) down_hosp: Option<u32>,
	pub(crate) up_track: Option<u32>,
	pub(crate) down_track: Option<u32>,
	pub(crate) trace_mult: f64,
	pub(crate) notice_isolate: f64,
	pub(crate) track_isolate: f64,
	pub(crate) isolate_effect: f64,
	pub(crate) iso_chance: f64,
	pub(crate) bad_mask_effect: f64,
	pub(crate) good_mask_effect: f64,
	pub(crate) mask_wearning: [f64; MAX_AGE as usize],
	pub(crate) good_mask_prop: [f64; MAX_AGE as usize],
	pub(crate) move_radius: f64,
	pub(crate) avoid_prop: f64,
	pub(crate) avoid_time: f64,
	pub(crate) gather_freq: [f64; 7],
	pub(crate) gather_radius: f64,
	pub(crate) spread_freq: [f64; 7],
	pub(crate) worker_prop: f64,
	pub(crate) essential_prop: f64,
	pub(crate) student_prop: f64,
	pub(crate) incursion_probability: f64,
}

pub struct Policy {
	pub current_stage_index: u32,
	pub current_stage: PolicyStage,
	pub days_in_stage: u32,
	stage_parameters: Vec<PolicyStage>,
	work_schedule: WorkSchedule,
	rng: StdRng,
}

impl PolicyStage {
	pub fn new(config: &SimConfig, raw: &PolicyParameters, work_schedule: &WorkSchedule) -> Self {
		let isolate_effect = config.global.isolation_effect;
		let bad_mask_effect = config.global.bad_mask_effect;
		let good_mask_effect = config.global.good_mask_effect;
		let isolate_effect = util::odds_to_pr(util::pr_to_odds(isolate_effect) * raw.isolate_effect_mult);

		PolicyStage {
			// There must be a better syntax for this.
			stage: raw.stage,
			min_days: raw.min_days,
			up_hosp: raw.up_hosp,
			down_hosp: raw.down_hosp,
			up_track: raw.up_track,
			down_track: raw.down_track,
			trace_mult: raw.trace_mult,
			notice_isolate: raw.notice_isolate,
			track_isolate: raw.track_isolate,
			isolate_effect: isolate_effect,
			iso_chance: raw.iso_chance,
			mask_wearning: util::generate_outcome_age_cache(1.0, raw.mask_10, raw.mask_90),
			good_mask_prop: util::generate_outcome_age_cache(1.0, raw.gmask_10, raw.gmask_90),
			bad_mask_effect: bad_mask_effect,
			good_mask_effect: good_mask_effect,
			move_radius: raw.move_radius,
			avoid_prop: raw.avoid_prop,
			avoid_time: raw.avoid_time,
			gather_freq: work_schedule
				.gather_odds
				.map(|x| util::odds_to_pr(util::pr_to_odds(raw.gather_freq) * x)),
			gather_radius: raw.gather_radius,
			spread_freq: work_schedule
				.spread_odds
				.map(|x| util::odds_to_pr(util::pr_to_odds(raw.spread_freq) * x)),
			worker_prop: raw.worker_prop,
			essential_prop: raw.essential_prop,
			student_prop: raw.student_prop,
			incursion_probability: config.global.incursion_probability,
		}
	}
}

impl Policy {
	pub fn new(config: &SimConfig, rng: StdRng) -> Result<Self, Box<dyn Error>> {
		let raw_policy = input::read_policy_file(config)?;
		let work_schedule = input::read_work_schedule_file(config)?;
		let mut stage_parameters = Vec::new();
		for raw in raw_policy.iter() {
			stage_parameters.push(PolicyStage::new(config, &raw, &work_schedule));
		}
		let current_stage_index = config.init.stage;
		let policy = Policy {
			current_stage_index: current_stage_index,
			current_stage: stage_parameters
				.get(current_stage_index as usize)
				.unwrap()
				.clone(),
			days_in_stage: 0,
			stage_parameters: stage_parameters,
			work_schedule: work_schedule,
			rng: rng,
		};
		Ok(policy)
	}

	pub fn update_stage(self: &mut Self, observer: &Observer) {
		let current_status = observer.get_current_status();
		let mut stage_direction: i32 = 0;
		if self.days_in_stage >= self.current_stage.min_days {
			if let Some(down_hosp) = self.current_stage.down_hosp {
				if down_hosp > current_status.cur_hosp {
					stage_direction = -1;
				}
			}
			if let Some(down_track) = self.current_stage.down_track {
				if down_track > current_status.cur_tracked {
					stage_direction = -1;
				}
			}
		}
		if let Some(up_hosp) = self.current_stage.up_hosp {
			if up_hosp <= current_status.cur_hosp {
				stage_direction = 1;
			}
		}
		if let Some(up_track) = self.current_stage.up_track {
			if up_track <= current_status.cur_tracked {
				stage_direction = 1;
			}
		}
		if stage_direction != 0 {
			self.current_stage_index = (self.current_stage_index as i32 + stage_direction) as u32;
			self.current_stage = self
				.stage_parameters
				.get(self.current_stage_index as usize)
				.unwrap()
				.clone();
			self.days_in_stage = 0;
		} else {
			self.days_in_stage += 1;
		}
	}

	pub fn get_trace_mult(self: &Self) -> f64 {
		self.current_stage.trace_mult
	}

	pub fn get_move_radius(self: &Self, agent: &Agent) -> f64 {
		self.current_stage.move_radius * agent.speed
	}

	pub fn get_isolate_effect(self: &mut Self, agent: &Agent) -> (f64, bool) {
		if let Some(infection) = &agent.infection {
			let isolate_prop = match infection.status {
				InfectStatus::Noticed => self.current_stage.notice_isolate,
				InfectStatus::Tracked => self.current_stage.track_isolate,
				_ => 0.0,
			};
			if agent.isolate_prop < isolate_prop
				&& dist::with_probability(self.current_stage.iso_chance, &mut self.rng)
			{
				return (self.current_stage.isolate_effect, true);
			}
		}
		(0.0, false)
	}

	pub fn get_avoid_effect(self: &mut Self, agent: &Agent) -> f64 {
		let mut avoid_prop = self.current_stage.avoid_prop;
		if agent.avoid_modifier != 1.0 {
			avoid_prop = util::odds_to_pr(util::pr_to_odds(avoid_prop) * agent.avoid_modifier);
		}
		if agent.avoid_prop < avoid_prop
			&& dist::with_probability(self.current_stage.avoid_time, &mut self.rng)
		{
			return 1.0;
		}
		0.0
	}

	pub fn get_mask_effect(self: &Self, agent: &Agent) -> f64 {
		let age = agent.person_type.age;
		let age_mask_wearning = self.current_stage.mask_wearning[age as usize];
		if agent.mask_prop >= age_mask_wearning {
			return 0.0;
		}
		let age_good_mask_wearning = self.current_stage.good_mask_prop[age as usize];
		if agent.mask_prop / age_mask_wearning >= age_good_mask_wearning {
			return self.current_stage.bad_mask_effect;
		}
		self.current_stage.good_mask_effect
	}

	pub fn super_spread_chance(self: &Self, week_day: u32) -> f64 {
		self.current_stage.spread_freq[week_day as usize]
	}

	pub fn gather_chance(self: &Self, week_day: u32) -> f64 {
		self.current_stage.gather_freq[week_day as usize]
	}

	pub fn gather_radius(self: &Self) -> f64 {
		self.current_stage.gather_radius
	}

	pub fn work_chance(self: &Self, work_type: &WorkType, work_place_type: &WorkType, week_day: u32) -> f64 {
		(match work_place_type {
			WorkType::Essential => self.work_schedule.essential[week_day as usize],
			WorkType::Student => self.work_schedule.school[week_day as usize],
			WorkType::Gather => self.work_schedule.gather[week_day as usize],
			WorkType::Worker => self.work_schedule.work[week_day as usize],
			WorkType::None => 0.0,
		}) * (match work_type {
			WorkType::Essential => self.current_stage.essential_prop,
			WorkType::Student => self.current_stage.student_prop,
			WorkType::Gather => self.current_stage.worker_prop,
			WorkType::Worker => self.current_stage.worker_prop,
			WorkType::None => 0.0,
		})
	}

	pub fn get_incursion_probability(self: &Self) -> f64 {
		self.current_stage.incursion_probability
	}
}
