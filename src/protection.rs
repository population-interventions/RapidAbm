use rand::rngs::StdRng;
use serde::{Deserialize, Serialize};
use structmap::FromMap;
use structmap_derive::FromMap;

use crate::dist;
use crate::param_readers::protection_params::ProtectionParameters;
use crate::util;

pub struct Protection {
	pub start_day: i32,
	pub disease_prot: bool,
	pub immunity_days: u32,
	pub ramp_up_days: u32,
	pub wane_start: i32,
	pub params: ProtectionParameters,
}

impl Protection {
	fn from_other_with_prot(
		parameters: &ProtectionParameters,
		day: i32,
		mut disease_prot: bool,
		prev_protection: Option<&Protection>,
	) -> (ProtectionParameters, bool) {
		let mut params = parameters.clone();
		if !disease_prot {
			if let Some(prev_prot) = prev_protection {
				// Continue previous protection against disease
				let current_prot = prev_prot.get_disease_resistance(day, 1.0);
				if current_prot > 0.0 {
					params.disease = util::pr_to_ln_odds(current_prot);
					params.disease_wane = prev_prot.params.disease_wane;
					disease_prot = true;
				}
			}
		}
		(params, disease_prot)
	}

	pub fn new(
		parameters: &ProtectionParameters,
		day: i32,
		prev_prot: Option<&Protection>,
		disease_duration: Option<u32>,
		rng: &mut StdRng,
	) -> Self {
		let disease_prot_draw = dist::with_probability(parameters.disease_prot_chance, rng);
		let (params, disease_prot) = Self::from_other_with_prot(&parameters, day, disease_prot_draw, prev_prot);
		let ramp_up_days = dist::random_round(params.immunity_ramp_days, rng) as u32;
		let immunity_days = disease_duration.unwrap_or(0) + dist::random_round(params.post_immunity_days, rng) as u32;
		let wane_delay = dist::random_round(params.wane_delay, rng);
		Protection {
			start_day: day,
			disease_prot: disease_prot,
			ramp_up_days: ramp_up_days,
			immunity_days: immunity_days,
			wane_start: day + ramp_up_days as i32 + immunity_days as i32 + wane_delay,
			params: params,
		}
	}

	pub fn from_vaccine(parameters: &ProtectionParameters, day: i32, rng: &mut StdRng) -> Self {
		Self::new(parameters, day, None, None, rng)
	}

	fn get_effect_with_wane(self: &Self, day: i32, disease_escape: f64, base: f64, wane: f64) -> f64 {
		if day < self.start_day {
			return 0.0;
		}
		let days = (self.start_day - day) as u32;
		if days < self.immunity_days {
			return 1.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		if days < self.immunity_days + self.ramp_up_days {
			let factor = (self.immunity_days + self.ramp_up_days - days) as f64 / (self.ramp_up_days as f64);
			return util::odds_to_pr(f64::exp(base) / escape) * factor;
		}
		let wane_days = f64::from(day - self.wane_start);
		util::odds_to_pr(f64::exp(base - wane * wane_days) / escape)
	}

	pub fn get_infectivity_reduction(self: &Self, day: i32, disease_escape: f64) -> f64 {
		self.get_effect_with_wane(day, disease_escape, self.params.infectivity, self.params.infectivity_wane)
	}

	pub fn get_disease_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		if !self.disease_prot && day > self.start_day + self.immunity_days as i32 {
			return 0.0;
		}
		self.get_effect_with_wane(day, disease_escape, self.params.disease, self.params.disease_wane)
	}

	pub fn get_symptomatic_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		self.get_effect_with_wane(day, disease_escape, self.params.symptomatic, self.params.symptomatic_wane)
	}

	pub fn get_hosp_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		self.get_effect_with_wane(day, disease_escape, self.params.hosp, self.params.hosp_wane)
	}

	pub fn get_fatality_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		self.get_effect_with_wane(day, disease_escape, self.params.fatality, self.params.fatality_wane)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	//use more_asserts;
}
