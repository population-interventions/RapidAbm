use serde::Deserialize;
use structmap::FromMap;
use structmap_derive::FromMap;

use dist;
use util;

pub struct Protection {
	pub start_day: i32,
	pub params: ProtectionParameters,
}

#[derive(Default, FromMap, Debug, Deserialize, Clone)]
pub struct ProtectionParameters {
	pub(crate) infectivity: f64,
	pub(crate) infectivity_wane: f64,
	pub(crate) disease: f64,
	pub(crate) disease_wane: f64,
	pub(crate) symptomatic: f64,
	pub(crate) symptomatic_wane: f64,
	pub(crate) hosp: f64,
	pub(crate) hosp_wane: f64,
	pub(crate) fatality: f64,
	pub(crate) fatality_wane: f64,
	pub(crate) escape_factor: f64,
}

impl Protection {
	pub fn new(parameters: &ProtectionParameters, day: i32) -> Self {
		Protection {
			start_day: day,
			params: parameters.clone(),
		}
	}

	pub fn get_infectivity_reduction(self: &Self, day: i32, disease_escape: f64) -> f64 {
		if day < self.start_day {
			return 1.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		util::odds_to_pr(
			f64::exp(
				util::pr_to_ln_odds(self.params.infectivity)
					- self.params.infectivity_wane * f64::from(day - self.start_day),
			) / escape,
		)
	}

	pub fn get_disease_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		if day < self.start_day {
			return 1.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		util::odds_to_pr(
			f64::exp(
				util::pr_to_ln_odds(self.params.disease)
					- self.params.disease_wane * f64::from(day - self.start_day),
			) / escape,
		)
	}

	pub fn get_symptomatic_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		if day < self.start_day {
			return 1.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		util::odds_to_pr(
			f64::exp(
				util::pr_to_ln_odds(self.params.symptomatic)
					- self.params.symptomatic_wane * f64::from(day - self.start_day),
			) / escape,
		)
	}

	pub fn get_hosp_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		if day < self.start_day {
			return 1.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		util::odds_to_pr(
			f64::exp(
				util::pr_to_ln_odds(self.params.hosp)
					- self.params.hosp_wane * f64::from(day - self.start_day),
			) / escape,
		)
	}

	pub fn get_fatality_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		if day < self.start_day {
			return 1.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		util::odds_to_pr(
			f64::exp(
				util::pr_to_ln_odds(self.params.fatality)
					- self.params.fatality_wane * f64::from(day - self.start_day),
			) / escape,
		)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	//use more_asserts;
}
