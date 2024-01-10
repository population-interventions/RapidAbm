use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use std::{cell::Ref, cell::RefCell, convert::AsRef, error::Error, rc::Rc, slice::Iter};

use agent::Agent;
use dist;
use input::SimParameters;
use protection::Protection;
use simulation::SimConfig;

use crate::MAX_AGE;

pub struct Infection {
	non_infectious_period: f64,
	peak_strength: f64,
	peak_day: f64,
	max_days: f64,
	days: u32,
	known: bool,
	track_attempts: u32,
	asymptomatic_mult: Option<f64>,
	hosp_day: Option<f64>,
	icu_day: Option<f64>,
	fatality_day: Option<f64>,
	source: Option<Rc<RefCell<Agent>>>,
	post_immunity: Protection,
}

pub struct InfectionGenerator {
	non_infectious_period: f64,
	peak_day: f64,
	infection_duration: f64,
	peak_strength: f64,
	hosp_admit_day: f64,
	fatality_day: f64,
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
			peak_strength: 0.5,                       // TODO, read these from config or parameters
			hosp_admit_day: infection_duration * 0.5, // TODO, read these from config or parameters
			fatality_day: infection_duration * 0.8,   // TODO, read these from config or parameters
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
			peak_strength: self.peak_strength,
			peak_day: self.peak_day,
			max_days: self.infection_duration,
			days: 0,
			known: false,
			track_attempts: 0,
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
	pub fn progress_diease(self: &mut Self, days: u32) -> bool {
		self.days += 1;
		// TODO, use hospitalisation, tracking, icu, fatality etc
		f64::from(self.days) < self.max_days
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
