use nalgebra::{Cholesky, DMatrix};
use ndarray::{Array1, Array2};
use rand::{Rng, SeedableRng, rngs::StdRng};
use statrs::distribution::ContinuousCDF;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::{error::Error, fmt};

use crate::csv;
use crate::error;
use crate::serde::{Deserialize, Serialize};

use crate::dist;

pub struct CovMatrixSet {
	result_cache: HashMap<PathBuf, Vec<f64>>,
}

impl CovMatrixSet {
	pub fn new() -> CovMatrixSet {
		CovMatrixSet {
			result_cache: HashMap::new(),
		}
	}

	pub fn get_correlated_percentiles(self: &mut Self, file: &PathBuf, row: u32, rng: &mut StdRng) -> Result<f64, Box<dyn Error>> {
		if let Some(values) = self.result_cache.get(file) {
			if let Some(v) = values.get(row as usize) {
				return Ok(*v);
			} else {
				return error::error_dyn(format!(
					"Covariance cannot read row {} from {:?} (rows are zero indexed)",
					row, file
				));
			}
		}
		println!("Reading covariance matrix file {:?}", file);
		let rdr = csv::ReaderBuilder::new().has_headers(false).from_path(file);
		let mut flat_vector = Vec::<f64>::new();
		let mut size = 0;
		for result in rdr?.deserialize() {
			let mut record: Vec<f64> = result?;
			size = record.len();
			flat_vector.append(&mut record);
		}

		let std_dist = statrs::distribution::Normal::new(0.0, 1.0)?;
		let result = generate_samples_from_covariance(&flat_vector, size, rng);
		let result = result.iter().map(|x| std_dist.cdf(*x)).collect();
		self.result_cache.insert(file.clone(), result);
		self.get_correlated_percentiles(file, row, rng)
	}
}

fn generate_samples_from_covariance(flat_vector: &Vec<f64>, size: usize, rng: &mut StdRng) -> Vec<f64> {
	let array = DMatrix::from_row_slice(size, size, &flat_vector);
	let chol = Cholesky::new(array).expect("Matrix is not positive-semi-definite");
	let decomposition = chol.l();
	let normals: Array1<f64> = Array1::from_iter(
		(0..size)
			.map(|_| dist::draw_normal(0.0, 1.0, -100.0, 100.0, rng).unwrap())
			.into_iter(),
	);
	let factors = Array2::from_shape_vec((size, size), Vec::<f64>::from(decomposition.as_slice())).unwrap();
	let result: Vec<f64> = Vec::<f64>::from(factors.t().dot(&normals).as_slice().unwrap());
	result
}

#[cfg(test)]
mod tests {
	use super::*;
	use more_asserts;

	fn calculate_covariance(x: &Vec<f64>, y: &Vec<f64>) -> Option<f64> {
		if x.len() != y.len() || x.len() == 0 {
			return None; // Lengths must be the same and non-zero
		}
		let n = x.len() as f64;
		let mean_x = x.iter().sum::<f64>() / n;
		let mean_y = y.iter().sum::<f64>() / n;
		let cov: f64 = x.iter().zip(y.iter()).map(|(&xi, &yi)| (xi - mean_x) * (yi - mean_y)).sum::<f64>() / n;
		Some(cov)
	}

	#[test]
	fn chol_test() {
		let flat_matrix: Vec<f64> = vec![1.0, 0.5, 0.2, 0.5, 1.0, 0.3, 0.2, 0.3, 1.0];

		let mut pos_1 = Vec::<f64>::new();
		let mut pos_2 = Vec::<f64>::new();
		let mut pos_3 = Vec::<f64>::new();
		for i in 0..1_000_000 {
			let mut rng = StdRng::seed_from_u64(i);
			let sample = generate_samples_from_covariance(&flat_matrix, 3, &mut rng);
			pos_1.push(sample[0]);
			pos_2.push(sample[1]);
			pos_3.push(sample[2]);
		}

		println!("Covariance {}, {}: {}", 1, 2, calculate_covariance(&pos_1, &pos_2).unwrap());
		println!("Covariance {}, {}: {}", 1, 3, calculate_covariance(&pos_1, &pos_3).unwrap());
		println!("Covariance {}, {}: {}", 2, 3, calculate_covariance(&pos_2, &pos_3).unwrap());
		assert!(false);
	}
}
