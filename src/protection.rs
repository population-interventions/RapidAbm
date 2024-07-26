use serde::{Deserialize, Serialize};
use structmap::FromMap;
use structmap_derive::FromMap;

use util;

pub struct Protection {
	pub start_day: i32,
	pub params: ProtectionParameters,
}

#[derive(PartialEq, Debug, Clone, Serialize, Deserialize)]
pub enum ProtFileType {
	Direct,
	OddsRatioMethod,
}

#[derive(FromMap, Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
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
	pub(crate) base_protection: f64,
}

impl ProtectionParameters {
	pub fn has_default(self: &Self) -> bool {
		self.infectivity == -100.0
			|| self.infectivity_wane == -100.0
			|| self.disease == -100.0
			|| self.disease_wane == -100.0
			|| self.symptomatic == -100.0
			|| self.symptomatic_wane == -100.0
			|| self.hosp == -100.0
			|| self.hosp_wane == -100.0
			|| self.fatality == -100.0
			|| self.fatality_wane == -100.0
			|| self.escape_factor == -100.0
			|| self.base_protection == -100.0
	}
}

impl Default for ProtectionParameters {
	fn default() -> Self {
		ProtectionParameters {
			infectivity: -100.0,
			infectivity_wane: -100.0,
			disease: -100.0,
			disease_wane: -100.0,
			symptomatic: -100.0,
			symptomatic_wane: -100.0,
			hosp: -100.0,
			hosp_wane: -100.0,
			fatality: -100.0,
			fatality_wane: -100.0,
			escape_factor: -100.0,
			base_protection: -100.0,
		}
	}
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
			return 0.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		util::odds_to_pr(
			f64::exp(
				self.params.infectivity - self.params.infectivity_wane * f64::from(day - self.start_day),
			) / escape,
		)
	}

	pub fn get_disease_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		if day < self.start_day {
			return 0.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		util::odds_to_pr(
			f64::exp(self.params.disease - self.params.disease_wane * f64::from(day - self.start_day))
				/ escape,
		)
	}

	pub fn get_symptomatic_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		if day < self.start_day {
			return 0.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		util::odds_to_pr(
			f64::exp(
				self.params.symptomatic - self.params.symptomatic_wane * f64::from(day - self.start_day),
			) / escape,
		)
	}

	pub fn get_hosp_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		if day < self.start_day {
			return 0.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		util::odds_to_pr(
			f64::exp(self.params.hosp - self.params.hosp_wane * f64::from(day - self.start_day)) / escape,
		)
	}

	pub fn get_fatality_resistance(self: &Self, day: i32, disease_escape: f64) -> f64 {
		if day < self.start_day {
			return 0.0;
		}
		let escape = f64::max(1.0, disease_escape / self.params.escape_factor);
		util::odds_to_pr(
			f64::exp(self.params.fatality - self.params.fatality_wane * f64::from(day - self.start_day))
				/ escape,
		)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	//use more_asserts;
}
