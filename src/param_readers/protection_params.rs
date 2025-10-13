use rand::rngs::StdRng;
use std::error::Error;

use csv;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use structmap::FromMap;
use structmap_derive::FromMap;

use crate::cov_matrix::CovMatrixSet;
use crate::error;
use crate::observer::OutEntry;
use crate::param_readers::field_count::FieldCount;
use crate::param_readers::param_row::ParameterRow;
use crate::util;

const ODDS_RATIO_PARAM_COUNT: usize = 10;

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

	fn process_odds_ratio_protection_file(map: BTreeMap<String, structmap::value::Value>) -> Result<ProtectionParameters, Box<dyn Error>> {
		let fatality = util::read_number_from_map("fatality", "Cannot read fatality from protection file", &map)?;
		let infectivity = util::read_number_from_map("infectivity", "infectivity not found", &map)?;
		let disease_prot_chance = util::read_number_from_map("disease_prot_chance", "disease_prot_chance not found", &map)?;
		let post_immunity_days = util::read_number_from_map("post_immunity_days", "post_immunity_days not found", &map)?;
		let immunity_ramp_days = util::read_number_from_map("immunity_ramp_days", "immunity_ramp_days not found", &map)?;
		let wane_delay = util::read_number_from_map("wane_delay", "wane_delay not found", &map)?;
		let step_or = util::read_number_from_map("step_odds_ratio", "step_odds_ratio not found", &map)?;
		let wane_all = util::read_number_from_map("wane_all", "wane_all not found", &map)?;
		let escape_factor = util::read_number_from_map("escape_factor", "escape_factor not found", &map)?;
		let base_protection = util::read_number_from_map("base_protection", "base_protection not found", &map)?;

		let hosp = util::pr_to_odds(fatality) * step_or;
		let symptomatic = hosp * step_or;
		let disease = symptomatic * step_or;

		let prot = ProtectionParameters {
			infectivity: infectivity,
			infectivity_wane: wane_all,
			post_immunity_days: post_immunity_days,
			immunity_ramp_days: immunity_ramp_days,
			disease: util::odds_to_pr(disease),
			disease_wane: wane_all,
			disease_prot_chance: disease_prot_chance,
			symptomatic: util::odds_to_pr(symptomatic),
			symptomatic_wane: wane_all,
			hosp: util::odds_to_pr(hosp),
			hosp_wane: wane_all,
			fatality: fatality,
			fatality_wane: wane_all,
			wane_delay: wane_delay,
			escape_factor: escape_factor,
			base_protection: base_protection,
		};
		Ok(prot)
	}

	#[rustfmt::skip]
	pub fn read_and_draw(
		file_list: &Vec<(Box<PathBuf>, ProtFileType)>,
		force_percentile: &Option<f64>,
		cov_set: &mut CovMatrixSet,
		rng: &mut StdRng,
	) -> Result<Vec<ProtectionParameters>, Box<dyn Error>> {
		let mut prot_list: Vec<ProtectionParameters> = Vec::new();
		for (path, file_type) in file_list.iter() {
			println!("Reading protection file: {:?}", path);
			let rdr = csv::Reader::from_path(path.as_path());
			let mut map = structmap::GenericMap::new();
			for result in rdr?.deserialize() {
				let record: ParameterRow = result?;
				let value = record.read_row_value(force_percentile, cov_set, rng)?;
				map.insert(record.parameter, value);
			}
			if *file_type == ProtFileType::Direct && (&map).len() != ProtectionParameters::field_count() {
				println!("{:?}", map);
				return error::error("Incorrect field count in protection file");
			}
			if *file_type == ProtFileType::OddsRatioMethod && (&map).len() != ODDS_RATIO_PARAM_COUNT {
				println!("{:?}", map);
				return error::error("Incorrect field count in protection file");
			}
			let mut dis = match file_type {
				ProtFileType::Direct => ProtectionParameters::from_genericmap(map),
				ProtFileType::OddsRatioMethod => Self::process_odds_ratio_protection_file(map)?,
			};
			if dis.has_default() {
				println!("{:?}: {:?}", path, dis);
				return error::error("Missing row in protection file");
			}
			if dis.base_protection >= 0.0 {
				let base = prot_list.get(dis.base_protection as usize);
				if let Some(base) = base {
					dis.disease_prot_chance = base.disease_prot_chance * dis.disease_prot_chance;
					dis.post_immunity_days  = base.post_immunity_days  * dis.post_immunity_days;
					// Waning is already on the log odds scale.
					dis.infectivity_wane = base.infectivity_wane * dis.infectivity_wane;
					dis.symptomatic_wane = base.symptomatic_wane * dis.symptomatic_wane;
					dis.hosp_wane        = base.hosp_wane        * dis.hosp_wane;
					dis.fatality_wane    = base.fatality_wane    * dis.fatality_wane;
					dis.infectivity      = util::odds_to_pr(util::pr_to_odds(base.infectivity) * dis.infectivity);
					dis.symptomatic      = util::odds_to_pr(util::pr_to_odds(base.symptomatic) * dis.symptomatic);
					dis.hosp             = util::odds_to_pr(util::pr_to_odds(base.hosp       ) * dis.hosp);
					dis.fatality         = util::odds_to_pr(util::pr_to_odds(base.fatality   ) * dis.fatality);
				} else {
					return error::error_dyn(format!("Missing base protection ID {:?} for {:?}.", dis.base_protection as usize, path));
				}
			}
			prot_list.push(dis);
		}

		for parameters in prot_list.iter_mut() {
			parameters.infectivity = util::pr_to_ln_odds(parameters.infectivity);
			parameters.disease = util::pr_to_ln_odds(parameters.disease);
			parameters.symptomatic = util::pr_to_ln_odds(parameters.symptomatic);
			parameters.hosp = util::pr_to_ln_odds(parameters.hosp);
			parameters.fatality = util::pr_to_ln_odds(parameters.fatality);
		}
		Ok(prot_list)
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
