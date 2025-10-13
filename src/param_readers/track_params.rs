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
pub struct TrackParameters {
	pub(crate) daily_trace_limit: f64,
	pub(crate) daily_trace_limit_std: f64,
	pub(crate) asymptomatic_track_mult: f64,
	pub(crate) notice_chance: f64,
	pub(crate) asymptomatic_notice_mult: f64,
	pub(crate) track_chance: f64,
	pub(crate) track_from_notice_chance: f64,
	pub(crate) pervasive_track_chance: f64,
}

impl Default for TrackParameters {
	fn default() -> Self {
		TrackParameters {
			daily_trace_limit: -100.0,
			daily_trace_limit_std: -100.0,
			asymptomatic_track_mult: -100.0,
			notice_chance: -100.0,
			asymptomatic_notice_mult: -100.0,
			track_chance: -100.0,
			track_from_notice_chance: -100.0,
			pervasive_track_chance: -100.0,
		}
	}
}

impl TrackParameters {
	pub fn has_default(self: &Self) -> bool {
		self.daily_trace_limit == -100.0
			|| self.daily_trace_limit_std == -100.0
			|| self.asymptomatic_track_mult == -100.0
			|| self.notice_chance == -100.0
			|| self.asymptomatic_notice_mult == -100.0
			|| self.track_chance == -100.0
			|| self.pervasive_track_chance == -100.0
	}

	pub fn read_and_draw(
		sim_config: &simulation::SimConfig,
		cov_set: &mut CovMatrixSet,
		rng: &mut StdRng,
	) -> Result<TrackParameters, Box<dyn Error>> {
		println!("Reading track parameters file: {:?}", &*sim_config.track.track_file);
		let rdr = csv::Reader::from_path(&*sim_config.track.track_file);
		let mut map = structmap::GenericMap::new();
		for result in rdr?.deserialize() {
			let record: ParameterRow = result?;
			let value = record.read_row_value(&sim_config.track.param_percentile, cov_set, rng)?;
			map.insert(record.parameter, value);
		}
		if (&map).len() != TrackParameters::field_count() {
			println!("{:?}", map);
			return error::error("Incorrect field count in track parameter file");
		}
		let dis = TrackParameters::from_genericmap(map);
		if dis.has_default() {
			println!("{:?}", dis);
			return error::error("Missing row in track parameter file");
		}
		Ok(dis)
	}
}
