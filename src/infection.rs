use std::{cell::RefCell, rc::Rc};

use agent::Agent;
use protection::Protection;

pub struct Infection {
	peak_strength: f64,
	peak_time: f64,
	max_days: f64,
	days: u32,
	source: Option<Rc<RefCell<Agent>>>,
	post_immunity: Protection,
}

impl Infection {
	pub fn new(source: Option<Rc<RefCell<Agent>>>, day: u32) -> Self {
		Infection {
			peak_strength: 0.5,
			peak_time: 6.0,
			max_days: 14.0,
			days: 0,
			source: source,
			post_immunity: Protection::new(day),
		}
	}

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
		strength
	}
}
