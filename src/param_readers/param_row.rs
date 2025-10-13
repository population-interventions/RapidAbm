use rand::rngs::StdRng;
use serde::Deserialize;
use std::{error::Error, path::PathBuf};

use crate::cov_matrix::CovMatrixSet;
use crate::dist;
use crate::error;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterRow {
	pub parameter: String,
	pub mean: f64,
	pub std: f64,
	pub min: f64,
	pub max: f64,
	pub distribution: dist::InputDistType,
	pub cov_matrix: Option<Box<PathBuf>>,
	pub cov_row: Option<u32>,
}

fn get_percentile(
	cov_set: &mut CovMatrixSet,
	record: &ParameterRow,
	force: &Option<f64>,
	rng: &mut StdRng,
) -> Result<Option<f64>, Box<dyn Error>> {
	if let Some(v) = force {
		return Ok(Some(*v));
	}
	if record.cov_matrix.is_none() || record.cov_row.is_none() {
		if let Some(row) = record.cov_row {
			return error::error_dyn(format!("Covariance row {:?} found with no file", row));
		} else if let Some(file) = &record.cov_matrix {
			return error::error_dyn(format!("Covariance file {:?} found with no row", file));
		}
		return Ok(None);
	}
	let value = cov_set.get_correlated_percentiles(record.cov_matrix.as_ref().unwrap(), record.cov_row.unwrap(), rng)?;
	Ok(Some(value))
}

impl ParameterRow {
	pub fn read_row_value(
		self: &Self,
		maybe_percentile: &Option<f64>,
		cov_set: &mut CovMatrixSet,
		rng: &mut StdRng,
	) -> Result<structmap::value::Value, Box<dyn Error>> {
		let percentile = get_percentile(cov_set, self, maybe_percentile, rng)?;
		Ok(structmap::value::Value::new(
			dist::DistType::get_distribution(self.distribution, self.mean, self.std, self.min, self.max)?
				.draw_maybe_percentile(&percentile, rng)?,
		))
	}
}
