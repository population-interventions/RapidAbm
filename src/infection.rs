use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use std::{cell::Ref, cell::RefCell, convert::AsRef, error::Error, ops::RangeBounds, rc::Rc, slice::Iter};

use agent::Agent;
use dist;
use input::SimParameters;
use observer::Observer;
use protection::Protection;
use simulation::SimConfig;
use world::World;

use crate::MAX_AGE;

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum InfectStatus {
	Unknown,
	Tracked,
	Hospitalised,
	Icu,
}

pub struct Infection {
	pub non_infectious_period: f64,
	pub peak_strength: f64,
	pub peak_day: f64,
	pub max_days: f64,
	pub days: u32,
	pub status: InfectStatus,
	pub track_attempts_remaining: u32,
	pub track_chance: f64,
	pub asymptomatic_mult: Option<f64>,
	pub self_track_day: Option<u32>,
	pub hosp_day: Option<u32>,
	pub icu_day: Option<u32>,
	pub fatality_day: Option<u32>,
	pub source: Option<Rc<RefCell<Agent>>>,
	pub post_immunity: Protection,
}

pub struct InfectionGenerator {
	non_infectious_period: f64,
	peak_day: f64,
	infection_duration: f64,
	peak_strength: f64,
	hosp_admit_day: u32,
	fatality_day: u32,
	track_attempts: u32,
	track_chance: f64,
	asymptomatic_track_mult: f64,
	self_track_chance: f64,
	self_track_day: u32,
	asymptomatic_chance: [f64; MAX_AGE as usize],
	hosp_chance: [f64; MAX_AGE as usize],
	fataly_chance: [f64; MAX_AGE as usize],
	icu_given_hosp_chance: f64,
	asymptomatic_infectiousness: f64,
	rng: StdRng,
}

impl InfectionGenerator {
	fn generate_outcome_age_cache(base: f64, at_10: f64, at_90: f64) -> [f64; MAX_AGE as usize] {
		let at_10_ln_odds = dist::pr_to_ln_odds(base * at_10);
		let at_90_ln_odds = dist::pr_to_ln_odds(base * at_90);
		let gradient = (at_90_ln_odds - at_10_ln_odds) / 80.0;
		let intercept = at_10_ln_odds - 10.0 * gradient;

		//print!("Lower pin {:?}, upper pin {:?}\n", at_10, at_90);
		let mut chance: [f64; MAX_AGE as usize] = [0.0; MAX_AGE as usize];
		for age in 0..MAX_AGE as usize {
			chance[age] = dist::ln_odds_to_pr(intercept + (age as f64) * gradient);
			//print!("{:?}, {:?}\n", age, chance[age]);
		}
		chance
	}

	pub fn new(
		config: &SimConfig,
		parameters: &SimParameters,
		rng: StdRng,
	) -> Result<InfectionGenerator, Box<dyn Error>> {
		let infection_duration = parameters.incubation_days + parameters.infectious_days;
		let peak_day = parameters.incubation_days;
		let non_infectious_period = parameters.incubation_days * parameters.incubation_infective_time_prop;

		let mut gen = InfectionGenerator {
			non_infectious_period: non_infectious_period,
			peak_day: peak_day,
			infection_duration: infection_duration,
			peak_strength: 0.5, // TODO, read these from config or parameters
			hosp_admit_day: f64::floor(infection_duration * 0.5) as u32, // TODO, read these from config or parameters
			fatality_day: f64::floor(infection_duration * 0.8) as u32, // TODO, read these from config or parameters
			track_attempts: 3,  // TODO, read these from config or parameters
			track_chance: 0.8,  // TODO, read these from config or parameters
			asymptomatic_track_mult: 0.5, // TODO, read these from config or parameters
			self_track_chance: 0.2, // TODO, read these from config or parameters
			self_track_day: 9,  // TODO, read these from config or parameters
			asymptomatic_chance: InfectionGenerator::generate_outcome_age_cache(
				parameters.asymptomatic_prop,
				parameters.asymptomatic_at_10,
				parameters.asymptomatic_at_90,
			),
			hosp_chance: InfectionGenerator::generate_outcome_age_cache(
				1.0,
				parameters.hosp_risk_at_10,
				parameters.hosp_risk_at_90,
			),
			fataly_chance: InfectionGenerator::generate_outcome_age_cache(
				1.0,
				parameters.fatality_risk_at_10,
				parameters.fatality_risk_at_90,
			),
			icu_given_hosp_chance: parameters.icu_hosp_risk,
			asymptomatic_infectiousness: parameters.asymptomatic_infectiousness,
			rng: rng,
		};
		Ok(gen)
	}

	pub fn new_infection(
		self: &mut Self,
		source: Option<Rc<RefCell<Agent>>>,
		reciever: &Agent,
		opt_obs: Option<&mut Observer>,
		day: u32,
	) -> Infection {
		let asymptomatic_mult = if dist::with_probability(
			self.asymptomatic_chance[reciever.person_type.age as usize],
			&mut self.rng,
		) {
			Some(self.asymptomatic_infectiousness)
		} else {
			None
		};

		if let Some(observer) = opt_obs {
			observer.infection_event(asymptomatic_mult.is_none());
		}

		let mut peak_strength = self.peak_strength;
		let mut track_chance = self.track_chance;
		if asymptomatic_mult.is_none() {
			peak_strength *= self.asymptomatic_infectiousness;
			track_chance *= self.asymptomatic_track_mult;
		}

		let self_track_day =
			if asymptomatic_mult.is_none() && dist::with_probability(self.self_track_chance, &mut self.rng) {
				Some(self.self_track_day)
			} else {
				None
			};

		let hosp_day =
			if dist::with_probability(self.hosp_chance[reciever.person_type.age as usize], &mut self.rng) {
				Some(self.hosp_admit_day)
			} else {
				None
			};

		let icu_day =
			if hosp_day.is_some() && dist::with_probability(self.icu_given_hosp_chance, &mut self.rng) {
				Some(self.hosp_admit_day)
			} else {
				None
			};

		let fatality_day = if dist::with_probability(
			self.fataly_chance[reciever.person_type.age as usize],
			&mut self.rng,
		) {
			Some(self.fatality_day)
		} else {
			None
		};

		Infection {
			non_infectious_period: self.non_infectious_period,
			peak_strength: peak_strength,
			peak_day: self.peak_day,
			max_days: self.infection_duration,
			days: 0,
			status: InfectStatus::Unknown,
			track_attempts_remaining: self.track_attempts,
			track_chance: track_chance,
			self_track_day: self_track_day,
			asymptomatic_mult: asymptomatic_mult,
			hosp_day: hosp_day,
			icu_day: icu_day,
			fatality_day: fatality_day,
			source: source,
			post_immunity: Protection::new(day),
		}
	}
}

impl Infection {
	pub fn progress_diease(
		self: &mut Self,
		host_home_id: u32,
		world: &World,
		observer: &mut Observer,
		rng: &mut StdRng,
	) -> bool {
		self.days += 1;
		if f64::from(self.days) >= self.max_days {
			return true;
		}
		let old_status = self.status.clone();
		if self.status < InfectStatus::Icu {
			if let Some(icu_day) = self.icu_day {
				if icu_day <= self.days {
					self.status = InfectStatus::Icu;
				}
			}
		}
		if self.status < InfectStatus::Hospitalised {
			// TODO, implement counting towards hospital capacity, which
			// might mean extending how long the disease lasts. This would
			// naturally count agents in hospital.
			if let Some(hosp_day) = self.hosp_day {
				if hosp_day <= self.days {
					self.status = InfectStatus::Hospitalised;
				}
			}
		}
		if self.status < InfectStatus::Tracked {
			if let Some(self_track_day) = self.self_track_day {
				if self_track_day <= self.days {
					self.status = InfectStatus::Tracked;
				}
			}
		}
		if self.status < InfectStatus::Tracked && self.track_attempts_remaining > 0 {
			if let Some(source) = &self.source {
				// TODO, implement tracking capacity (some limit per day?)
				let make_track_attempt = {
					let source_borrow: &Agent = &source.borrow();
					if let Some(source_infection) = &source_borrow.infection {
						if source_infection.status >= InfectStatus::Tracked {
							true
						} else {
							false
						}
					} else if let Some(source_infection) = &source_borrow.previous_infection {
						if source_infection.status >= InfectStatus::Tracked {
							true
						} else {
							false
						}
					} else {
						false
					}
				};
				if make_track_attempt {
					self.track_attempts_remaining -= 1;
					if dist::with_probability(self.track_chance, rng) {
						self.status = InfectStatus::Tracked;
					}
				}
			}
		}
		if self.status < InfectStatus::Tracked {
			let others_in_house = world.get_infected_agent_ids_in_house(host_home_id);
			if let Some(others_iter) = others_in_house {
				for other_id in others_iter {
					if let Some(other) = world.agents_ordered.get(*other_id as usize) {
						if let Ok(other_borrow) = other.try_borrow() {
							// The current agent has its own home_id
							if let Some(infection) = &other_borrow.infection {
								if infection.status >= InfectStatus::Tracked {
									self.status = InfectStatus::Tracked;
								}
							}
						}
					}
				}
			}
		}
		if old_status != self.status {
			observer.infection_status_change_event(&old_status, &self.status)
		}
		// TODO, implement fatality tracking?
		false
	}

	pub fn get_infectivity(self: &Self, agent: &Agent, day: u32) -> f64 {
		let days = f64::from(self.days);
		if days < self.non_infectious_period {
			return 0.0;
		}

		let mut strength = self.peak_strength
			* self.asymptomatic_mult.unwrap_or(1.0)
			* if days < self.peak_day {
				1.0 - (days - self.non_infectious_period) / (self.peak_day - self.non_infectious_period)
			} else {
				(days - self.peak_day) / (self.max_days - self.peak_day)
			};
		if let Some(prev_infection) = &agent.previous_infection {
			strength *= 1.0 - prev_infection.post_immunity.get_immunity(day);
		}
		if let Some(vaccine) = &agent.vaccination {
			strength *= 1.0 - vaccine.get_immunity(day);
		}
		f64::max(0.0, strength)
	}
}
