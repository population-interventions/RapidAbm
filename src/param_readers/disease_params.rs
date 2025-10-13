use rand::rngs::StdRng;
use std::error::Error;

use csv;
use serde::{Deserialize, Serialize};
use structmap::FromMap;
use structmap_derive::FromMap;

use crate::cov_matrix::CovMatrixSet;
use crate::error;
use crate::param_readers::field_count::FieldCount;
use crate::param_readers::param_row::ParameterRow;
use crate::simulation;
use crate::util;

#[derive(FromMap, Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct DiseaseParameters {
	pub(crate) symptomatic_time: f64,
	pub(crate) symptomatic_time_het_std: f64,
	pub(crate) infectious_post_sympt: f64,
	pub(crate) infectious_peak_prop: f64,
	pub(crate) infectious_start_prop: f64,
	pub(crate) peak_infectivity: f64,
	pub(crate) infectivity_het_std: f64,
	pub(crate) asymptomatic_prop: f64,
	pub(crate) asymptomatic_at_10: f64,
	pub(crate) asymptomatic_at_90: f64,
	pub(crate) asymptomatic_infectiousness: f64,
	pub(crate) fatality_risk_at_10: f64,
	pub(crate) fatality_risk_at_90: f64,
	pub(crate) hosp_risk_at_10: f64,
	pub(crate) hosp_risk_at_90: f64,
	pub(crate) hosp_days: f64,
	pub(crate) icu_hosp_risk: f64,
	pub(crate) icu_days: f64,
	pub(crate) incursion_day: f64,
	pub(crate) replacement_chance: f64,
	pub(crate) escape_factor: f64,
	pub(crate) base_disease: f64,
	pub(crate) sympt_haly_cost_per_day: f64,
	pub(crate) hosp_haly_cost_per_day: f64,
	pub(crate) icu_haly_cost_per_day: f64,
	pub(crate) hosp_haly_cost_base: f64,
	pub(crate) icu_haly_cost_base: f64,
}

impl Default for DiseaseParameters {
	fn default() -> Self {
		DiseaseParameters {
			symptomatic_time: -100.0,
			symptomatic_time_het_std: -100.0,
			infectious_post_sympt: -100.0,
			infectious_peak_prop: -100.0,
			infectious_start_prop: -100.0,
			peak_infectivity: -100.0,
			infectivity_het_std: -100.0,
			asymptomatic_prop: -100.0,
			asymptomatic_at_10: -100.0,
			asymptomatic_at_90: -100.0,
			asymptomatic_infectiousness: -100.0,
			fatality_risk_at_10: -100.0,
			fatality_risk_at_90: -100.0,
			hosp_risk_at_10: -100.0,
			hosp_risk_at_90: -100.0,
			hosp_days: -100.0,
			icu_hosp_risk: -100.0,
			icu_days: -100.0,
			incursion_day: -100.0,
			replacement_chance: -100.0,
			escape_factor: -100.0,
			base_disease: -100.0,
			sympt_haly_cost_per_day: -100.0,
			hosp_haly_cost_per_day: -100.0,
			icu_haly_cost_per_day: -100.0,
			hosp_haly_cost_base: -100.0,
			icu_haly_cost_base: -100.0,
		}
	}
}

impl DiseaseParameters {
	pub fn has_default(self: &Self) -> bool {
		self.symptomatic_time == -100.0
			|| self.symptomatic_time_het_std == -100.0
			|| self.infectious_post_sympt == -100.0
			|| self.infectious_peak_prop == -100.0
			|| self.infectious_start_prop == -100.0
			|| self.peak_infectivity == -100.0
			|| self.infectivity_het_std == -100.0
			|| self.asymptomatic_prop == -100.0
			|| self.asymptomatic_at_10 == -100.0
			|| self.asymptomatic_at_90 == -100.0
			|| self.asymptomatic_infectiousness == -100.0
			|| self.fatality_risk_at_10 == -100.0
			|| self.fatality_risk_at_90 == -100.0
			|| self.hosp_risk_at_10 == -100.0
			|| self.hosp_risk_at_90 == -100.0
			|| self.hosp_days == -100.0
			|| self.icu_hosp_risk == -100.0
			|| self.icu_days == -100.0
			|| self.incursion_day == -100.0
			|| self.replacement_chance == -100.0
			|| self.escape_factor == -100.0
			|| self.base_disease == -100.0
			|| self.sympt_haly_cost_per_day == -100.0
			|| self.hosp_haly_cost_per_day == -100.0
			|| self.icu_haly_cost_per_day == -100.0
			|| self.hosp_haly_cost_base == -100.0
			|| self.icu_haly_cost_base == -100.0
	}


#[rustfmt::skip]
	pub fn read_and_draw(
	config: &simulation::SimConfig,
	cov_set: &mut CovMatrixSet,
	rng: &mut StdRng,
) -> Result<Vec<DiseaseParameters>, Box<dyn Error>> {
	let mut disease_list: Vec<DiseaseParameters> = Vec::new();
	for path in config.disease.disease_variants.iter() {
		println!("Reading disease file: {:?}", path);
		let rdr = csv::Reader::from_path(path.as_path());
		let mut map = structmap::GenericMap::new();
		for result in rdr?.deserialize() {
			let record: ParameterRow = result?;
			let value = record.read_row_value(&config.disease.disease_percentile, cov_set, rng)?;
			map.insert(record.parameter, value);
		}
		if (&map).len() != DiseaseParameters::field_count() {
			println!("{:?}", map);
			return error::error("Incorrect field count in disease file");
		}
		let mut dis = DiseaseParameters::from_genericmap(map);
		if dis.has_default() {
			println!("{:?}", dis);
			return error::error("Missing row in disease file");
		}
		if dis.base_disease >= 0.0 {
			let base = disease_list.get(dis.base_disease as usize);
			if let Some(base) = base {
				// Subsequent diseases are read as multipliers, mostly on the odds scale, to apply to the base diease.
				// This is after the random values for the base disease have been drawn.
				dis.symptomatic_time            = base.symptomatic_time      * dis.symptomatic_time;
				dis.infectious_post_sympt       = base.infectious_post_sympt * dis.infectious_post_sympt;
				dis.hosp_days                   = base.hosp_days             * dis.hosp_days;
				dis.icu_days                    = base.icu_days              * dis.icu_days;
				dis.peak_infectivity            = base.peak_infectivity      * dis.peak_infectivity;
				dis.infectious_peak_prop        = util::odds_to_pr(util::pr_to_odds(base.infectious_peak_prop       ) * dis.infectious_peak_prop);
				dis.infectious_start_prop       = util::odds_to_pr(util::pr_to_odds(base.infectious_start_prop      ) * dis.infectious_start_prop);
				dis.asymptomatic_prop           = util::odds_to_pr(util::pr_to_odds(base.asymptomatic_prop          ) * dis.asymptomatic_prop);
				dis.asymptomatic_at_10          = util::odds_to_pr(util::pr_to_odds(base.asymptomatic_at_10         ) * dis.asymptomatic_at_10);
				dis.asymptomatic_at_90          = util::odds_to_pr(util::pr_to_odds(base.asymptomatic_at_90         ) * dis.asymptomatic_at_90);
				dis.asymptomatic_infectiousness = util::odds_to_pr(util::pr_to_odds(base.asymptomatic_infectiousness) * dis.asymptomatic_infectiousness);
				dis.fatality_risk_at_10         = util::odds_to_pr(util::pr_to_odds(base.fatality_risk_at_10        ) * dis.fatality_risk_at_10);
				dis.fatality_risk_at_90         = util::odds_to_pr(util::pr_to_odds(base.fatality_risk_at_90        ) * dis.fatality_risk_at_90);
				dis.hosp_risk_at_10             = util::odds_to_pr(util::pr_to_odds(base.hosp_risk_at_10            ) * dis.hosp_risk_at_10);
				dis.hosp_risk_at_90             = util::odds_to_pr(util::pr_to_odds(base.hosp_risk_at_90            ) * dis.hosp_risk_at_90);
				dis.icu_hosp_risk               = util::odds_to_pr(util::pr_to_odds(base.icu_hosp_risk              ) * dis.icu_hosp_risk);
			} else {
				return error::error_dyn(format!("Missing base protection ID {:?} for {:?}.", dis.base_disease as usize, path));
			}
		}
		disease_list.push(dis);
	}
	Ok(disease_list)
}
}
