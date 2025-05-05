use rand::rngs::StdRng;
use serde::{Deserialize, Serialize};
use structmap::FromMap;
use structmap_derive::FromMap;

use dist;
use observer::OutEntry;
use util;

#[derive(PartialEq, Debug, Clone, Serialize, Deserialize)]
pub enum ProtFileType {
	Direct,
	OddsRatioMethod,
}

#[derive(FromMap, Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct ProtectionParameters {
	pub(crate) infectivity: f64,
	pub(crate) infectivity_wane: f64,
	pub(crate) post_immunity_days: f64,
	pub(crate) disease: f64,
	pub(crate) disease_wane: f64,
	pub(crate) disease_prot_chance: f64,
	pub(crate) symptomatic: f64,
	pub(crate) symptomatic_wane: f64,
	pub(crate) hosp: f64,
	pub(crate) hosp_wane: f64,
	pub(crate) fatality: f64,
	pub(crate) fatality_wane: f64,
	pub(crate) immunity_ramp_days: f64,
	pub(crate) wane_delay: f64,
	pub(crate) escape_factor: f64,
	pub(crate) base_protection: f64,
}

impl ProtectionParameters {
	pub fn has_default(self: &Self) -> bool {
		self.infectivity == -100.0
			|| self.infectivity_wane == -100.0
			|| self.disease == -100.0
			|| self.disease_wane == -100.0
			|| self.disease_prot_chance == -100.0
			|| self.symptomatic == -100.0
			|| self.symptomatic_wane == -100.0
			|| self.hosp == -100.0
			|| self.hosp_wane == -100.0
			|| self.fatality == -100.0
			|| self.fatality_wane == -100.0
			|| self.immunity_ramp_days == -100.0
			|| self.wane_delay == -100.0
			|| self.escape_factor == -100.0
			|| self.base_protection == -100.0
	}

	#[cfg_attr(rustfmt, rustfmt_skip)]
	pub fn write_init_state(self: &Self, name: &str, id: i32) -> Vec<OutEntry> {
		let mut output = Vec::<OutEntry>::new();
		output.push(OutEntry::new(name, id, "infectivity", util::ln_odds_to_pr(self.infectivity)));
		output.push(OutEntry::new(name, id, "post_immunity_days", self.post_immunity_days));
		output.push(OutEntry::new(name, id, "disease", util::ln_odds_to_pr(self.disease)));
		output.push(OutEntry::new(name, id, "disease_prot_chance", self.disease_prot_chance));
		output.push(OutEntry::new(name, id, "symptomatic", util::ln_odds_to_pr(self.symptomatic)));
		output.push(OutEntry::new(name, id, "hosp", util::ln_odds_to_pr(self.hosp)));
		output.push(OutEntry::new(name, id, "fatality", util::ln_odds_to_pr(self.fatality)));
		output.push(OutEntry::new(name, id, "hosp_to_death_odds", self.hosp.exp() / self.fatality.exp()));
		output.push(OutEntry::new(name, id, "pop_fatality_protect",
			1.0 - self.disease_prot_chance * (1.0 - util::ln_odds_to_pr(self.fatality))
			* (1.0 - util::ln_odds_to_pr(self.disease))));
		output.push(OutEntry::new(name, id, "wane_or_100_fatality",
				f64::exp(self.fatality_wane * -100.0)));
		output.push(OutEntry::new(name, id, "wane_delay", self.wane_delay));
		output.push(OutEntry::new(name, id, "immunity_ramp_days", self.immunity_ramp_days));
		output.push(OutEntry::new(name, id, "infectivity_wane_ln_odds", self.infectivity_wane));
		output.push(OutEntry::new(name, id, "disease_wane_ln_odds", self.disease_wane));
		output.push(OutEntry::new(name, id, "symptomatic_wane_ln_odds", self.symptomatic_wane));
		output.push(OutEntry::new(name, id, "hosp_wane_ln_odds", self.hosp_wane));
		output.push(OutEntry::new(name, id, "fatality_wane_ln_odds", self.fatality_wane));
		output
	}
}

impl Default for ProtectionParameters {
	fn default() -> Self {
		ProtectionParameters {
			infectivity: -100.0,
			infectivity_wane: -100.0,
			post_immunity_days: -100.0,
			disease: -100.0,
			disease_wane: -100.0,
			disease_prot_chance: -100.0,
			symptomatic: -100.0,
			symptomatic_wane: -100.0,
			hosp: -100.0,
			hosp_wane: -100.0,
			fatality: -100.0,
			fatality_wane: -100.0,
			wane_delay: -100.0,
			immunity_ramp_days: -100.0,
			escape_factor: -100.0,
			base_protection: -100.0,
		}
	}
}

impl ProtectionParameters {
	fn from_other_with_prot(
		parameters: &ProtectionParameters,
		day: i32,
		mut disease_prot: bool,
		prev_protection: Option<&Protection>,
	) -> (Self, bool) {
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
}

pub struct Protection {
	pub start_day: i32,
	pub disease_prot: bool,
	pub immunity_days: u32,
	pub ramp_up_days: u32,
	pub wane_start: i32,
	pub params: ProtectionParameters,
}

impl Protection {
	pub fn new(
		parameters: &ProtectionParameters,
		day: i32,
		prev_prot: Option<&Protection>,
		disease_duration: Option<u32>,
		rng: &mut StdRng,
	) -> Self {
		let disease_prot_draw = dist::with_probability(parameters.disease_prot_chance, rng);
		let (params, disease_prot) = ProtectionParameters::from_other_with_prot(&parameters, day, disease_prot_draw, prev_prot);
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
