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

#[derive(FromMap, Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct GlobalParameters {
	pub(crate) isolation_effect: f64,
	pub(crate) bad_mask_effect_or: f64,
	pub(crate) good_mask_effect_or: f64,
	pub(crate) infectivity_draw: f64,
	pub(crate) max_house_spread: f64,
	pub(crate) incursion_probability: f64,
	pub(crate) start_week_day: f64,
}

impl Default for GlobalParameters {
	fn default() -> Self {
		GlobalParameters {
			isolation_effect: -100.0,
			bad_mask_effect_or: -100.0,
			good_mask_effect_or: -100.0,
			infectivity_draw: -100.0,
			max_house_spread: -100.0,
			incursion_probability: -100.0,
			start_week_day: -100.0,
		}
	}
}

impl GlobalParameters {
	pub fn has_default(self: &Self) -> bool {
		self.isolation_effect == -100.0
			|| self.bad_mask_effect_or == -100.0
			|| self.good_mask_effect_or == -100.0
			|| self.infectivity_draw == -100.0
			|| self.max_house_spread == -100.0
			|| self.incursion_probability == -100.0
			|| self.start_week_day == -100.0
	}

	pub fn read_and_draw(
		sim_config: &simulation::SimConfig,
		cov_set: &mut CovMatrixSet,
		rng: &mut StdRng,
	) -> Result<GlobalParameters, Box<dyn Error>> {
		println!("Reading sim parameters file: {:?}", &*sim_config.global.parameter_file);
		let rdr = csv::Reader::from_path(&*sim_config.global.parameter_file);
		let mut map = structmap::GenericMap::new();
		for result in rdr?.deserialize() {
			let record: ParameterRow = result?;
			let value = record.read_row_value(&sim_config.global.param_percentile, cov_set, rng)?;
			map.insert(record.parameter, value);
		}
		if (&map).len() != GlobalParameters::field_count() {
			println!("{:?}", map);
			return error::error("Incorrect field count in simulation parameter file");
		}
		let dis = GlobalParameters::from_genericmap(map);
		if dis.has_default() {
			println!("{:?}", dis);
			return error::error("Missing row in simulation parameter file");
		}
		Ok(dis)
	}
}
