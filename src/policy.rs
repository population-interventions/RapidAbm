use rand::{RngCore, SeedableRng, rngs::StdRng, seq::SliceRandom};
use std::error::Error;

use crate::agent::{Agent, WorkType};
use crate::draw_reader::{DrawParams, PolicyParameters};
use crate::infection::InfectStatus;
use crate::observer::Observer;
use crate::param_readers::global_params::GlobalParameters;
use crate::simulation::SimConfig;

use crate::dist;
use crate::util;

use crate::MAX_AGE;

#[derive(Debug, Clone)]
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
	pub(crate) up_track_new: Option<u32>,
	pub(crate) down_track_new: Option<u32>,
	pub(crate) tr_up_period: Option<u32>,
	pub(crate) tr_down_period: Option<u32>,
	pub(crate) trace_mult: f64,
	pub(crate) self_track_odds_mult: f64,
	pub(crate) notice_isolate: f64,
	pub(crate) track_isolate: f64,
	pub(crate) isolate_effect: f64,
	pub(crate) iso_chance: f64,
	pub(crate) bad_mask_effect_or: f64,
	pub(crate) good_mask_effect_or: f64,
	pub(crate) mask_wearing: [f64; MAX_AGE as usize],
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
	pub(crate) incursion_rate: f64,
}

pub struct Policy {
	pub current_stage_index: u32,
	pub current_stage: PolicyStage,
	pub days_in_stage: u32,
	max_stage: Option<u32>,
	min_stage: Option<u32>,
	stage_parameters: Vec<PolicyStage>,
	stage_progression: Vec<(u32, Vec<PolicyStage>)>,
	work_schedule: WorkSchedule,
	rng: StdRng,
	incursion_rng: StdRng,
}

impl PolicyStage {
	pub fn new(config: &SimConfig, draw_params: &DrawParams, raw: &PolicyParameters, work_schedule: &WorkSchedule) -> Self {
		let isolate_effect = draw_params.global.isolation_effect;
		let bad_mask_effect_or = draw_params.global.bad_mask_effect_or;
		let good_mask_effect_or = draw_params.global.good_mask_effect_or;
		let isolate_effect = util::odds_to_pr(util::pr_to_odds(isolate_effect) * raw.isolate_effect_mult);

		let mask_wearing_or = config.policy.mask_wearing_or.unwrap_or(1.0);
		let good_mask_wearing_or = config.policy.good_mask_wearing_or.unwrap_or(1.0);
		let mask_wearing = util::generate_adult_outcome_age_cache(
			1.0,
			util::apply_odds_to_pr(raw.mask_20, mask_wearing_or),
			util::apply_odds_to_pr(raw.mask_100, mask_wearing_or),
			raw.mask_zero_at as usize,
		);
		let good_mask_wearing = util::generate_outcome_age_cache(
			1.0,
			util::apply_odds_to_pr(raw.gmask_10, good_mask_wearing_or),
			util::apply_odds_to_pr(raw.gmask_90, good_mask_wearing_or),
		);
		//println!(
		//	"mask_wearing {:?}: {:?}",
		//	raw.stage,
		//	mask_wearing
		//		.iter()
		//		.map(|x| format!("{:.0}%", x * 100.0))
		//		.collect::<Vec<String>>()
		//		.join(" ")
		//);
		PolicyStage {
			// There must be a better syntax for this.
			stage: raw.stage,
			min_days: raw.min_days,
			up_hosp: raw.up_hosp,
			down_hosp: raw.down_hosp,
			up_track_new: raw.up_track_new,
			down_track_new: raw.down_track_new,
			tr_up_period: raw.tr_up_period,
			tr_down_period: raw.tr_down_period,
			trace_mult: raw.trace_mult,
			self_track_odds_mult: raw.self_track_odds_mult,
			notice_isolate: raw.notice_isolate,
			track_isolate: raw.track_isolate,
			isolate_effect: isolate_effect,
			iso_chance: raw.iso_chance,
			mask_wearing,
			good_mask_prop: good_mask_wearing,
			bad_mask_effect_or,
			good_mask_effect_or,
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
			incursion_rate: raw.incursion_mult * draw_params.global.incursion_rate * config.global.incursion_mult,
		}
	}
}

impl Policy {
	pub fn new(config: &SimConfig, draw_params: &DrawParams, mut rng: StdRng) -> Result<Self, Box<dyn Error>> {
		let mut progression = Vec::new();
		for raw in draw_params.policy_progression.iter() {
			let mut stage_parameters = Vec::new();
			for raw_stage in raw.1.iter() {
				stage_parameters.push(PolicyStage::new(&config, &draw_params, &raw_stage, &draw_params.work_schedule));
			}
			progression.push((raw.0, stage_parameters));
		}
		progression.reverse(); // So that the last element is the next policy progression to implement
		let mut max_stage = config.policy.max_stage;
		let mut min_stage = config.policy.min_stage;
		if let Some(fixed_stage) = config.policy.fixed_stage {
			max_stage = Some(fixed_stage);
			min_stage = Some(fixed_stage);
		}
		let current_stage_index = util::optional_bounds(config.init.stage, min_stage, max_stage);
		let stage_parameters = progression.pop().unwrap().1;
		let incursion_rng = StdRng::seed_from_u64(rng.next_u64());
		let policy = Policy {
			current_stage_index: current_stage_index,
			current_stage: stage_parameters.get(current_stage_index as usize).unwrap().clone(),
			days_in_stage: 0,
			max_stage: max_stage,
			min_stage: min_stage,
			stage_parameters: stage_parameters,
			stage_progression: progression,
			work_schedule: draw_params.work_schedule.clone(),
			rng: rng,
			incursion_rng: incursion_rng,
		};
		Ok(policy)
	}

	pub fn update_stage_and_progression(self: &mut Self, observer: &Observer, day: u32) {
		if let Some(last) = self.stage_progression.last() {
			if day >= last.0 {
				self.stage_parameters = self.stage_progression.pop().unwrap().1;
			}
		}
		let current_status = observer.get_current_status();
		let mut stage_direction: i32 = 0;
		if self.days_in_stage >= self.current_stage.min_days {
			if let Some(down_hosp) = self.current_stage.down_hosp {
				if current_status.cur_hosp <= down_hosp {
					stage_direction = -1;
				}
			}
			if let Some(down_track_new) = self.current_stage.down_track_new {
				if observer.get_new_tracked_in_recent_past(self.current_stage.tr_down_period.unwrap()) <= down_track_new {
					stage_direction = -1;
				}
			}
		}
		if let Some(up_hosp) = self.current_stage.up_hosp {
			if current_status.cur_hosp >= up_hosp {
				stage_direction = 1;
			}
		}
		if let Some(up_track_new) = self.current_stage.up_track_new {
			if observer.get_new_tracked_in_recent_past(self.current_stage.tr_up_period.unwrap()) >= up_track_new {
				stage_direction = 1;
			}
		}
		if stage_direction > 0 {
			if let Some(max_stage) = self.max_stage {
				if self.current_stage_index >= max_stage {
					stage_direction = 0;
				}
			}
		} else if stage_direction < 0 {
			if let Some(min_stge) = self.min_stage {
				if self.current_stage_index <= min_stge {
					stage_direction = 0;
				}
			}
		}
		if stage_direction != 0 {
			self.current_stage_index = (self.current_stage_index as i32 + stage_direction) as u32;
			self.current_stage = self.stage_parameters.get(self.current_stage_index as usize).unwrap().clone();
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
			if agent.isolate_prop < isolate_prop && dist::with_probability(self.current_stage.iso_chance, &mut self.rng) {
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
		if agent.avoid_prop < avoid_prop && dist::with_probability(self.current_stage.avoid_time, &mut self.rng) {
			return 1.0;
		}
		0.0
	}

	pub fn get_mask_effect_or(self: &Self, agent: &Agent) -> f64 {
		let age = agent.person_type.age;
		let age_mask_wearing = self.current_stage.mask_wearing[age as usize];
		if agent.mask_prop >= age_mask_wearing {
			return 1.0;
		}
		let age_good_mask_wearning = self.current_stage.good_mask_prop[age as usize];
		if agent.mask_prop / age_mask_wearing >= age_good_mask_wearning {
			return self.current_stage.bad_mask_effect_or;
		}
		self.current_stage.good_mask_effect_or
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

	pub fn get_incursion_count(self: &mut Self) -> usize {
		self.current_stage.incursion_rate.floor() as usize
			+ if dist::with_probability(self.current_stage.incursion_rate.fract(), &mut self.incursion_rng) {
				1
			} else {
				0
			}
	}
}
