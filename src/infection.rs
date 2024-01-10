use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use std::{cell::Ref, cell::RefCell, convert::AsRef, error::Error, rc::Rc, slice::Iter};

use agent::Agent;
use input::SimParameters;
use protection::Protection;
use simulation::SimConfig;

pub struct Infection {
	non_infectious_period: f64,
	peak_strength: f64,
	peak_time: f64,
	max_days: f64,
	days: u32,
	asymptomatic_mult: Option<f64>,
	hosp_day: Option<f64>,
	icu_day: Option<f64>,
	death_day: Option<f64>,
	source: Option<Rc<RefCell<Agent>>>,
	post_immunity: Protection,
}

pub struct InfectionGenerator {
	rng: StdRng,
}

impl InfectionGenerator {
	pub fn new(
		config: &SimConfig,
		parameters: &SimParameters,
		rng: StdRng,
	) -> Result<InfectionGenerator, Box<dyn Error>> {
		let mut gen = InfectionGenerator { rng: rng };
		Ok(gen)
	}

	pub fn new_infection(
		self: &mut Self,
		source: Option<Rc<RefCell<Agent>>>,
		reciever: &Agent,
		day: u32,
	) -> Infection {
		Infection {
			non_infectious_period: 1.5,
			peak_strength: 0.5,
			peak_time: 6.0,
			max_days: 14.0,
			days: 0,
			asymptomatic_mult: None,
			hosp_day: None,
			icu_day: None,
			death_day: None,
			source: source,
			post_immunity: Protection::new(day),
		}
	}
}

impl Infection {
	pub fn progress_diease(self: &mut Self, days: u32) -> bool {
		self.days += 1;
		f64::from(self.days) < self.max_days
	}

	pub fn get_infectivity(self: &Self, agent: &Agent, day: u32) -> f64 {
		let mut strength = self.peak_strength
			* if f64::from(self.days) < self.peak_time {
				1.0 - f64::from(self.days) / self.peak_time
			} else {
				(f64::from(self.days) - self.peak_time) / (self.max_days - self.peak_time)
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
