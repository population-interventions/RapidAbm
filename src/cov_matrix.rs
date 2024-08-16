use ndarray::{Array1, Array2};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::{error::Error, fmt};

use csv;
use error;
use serde::{Deserialize, Serialize};

pub struct CovMatrixSet {
	result_cache: HashMap<PathBuf, Vec<f64>>,
}

impl CovMatrixSet {
	pub fn new() -> CovMatrixSet {
		CovMatrixSet {
			result_cache: HashMap::new(),
		}
	}

	pub fn get_percentile(self: &mut Self, file: &PathBuf, row: u32) -> Result<f64, Box<dyn Error>> {
		if let Some(values) = self.result_cache.get(file) {
			if let Some(v) = values.get(row as usize) {
				return Ok(*v);
			} else {
				return error::error_dyn(format!("Covariance cannot read row {} from {:?} (zero-index)", row, file));
			}
		}

		let rdr = csv::Reader::from_path(file);
		for result in rdr?.deserialize() {
			let record: Vec<f64> = result?;
			println!("{:?}", record);
		}

		//let size = cov_matrix.len();
		//let flat: Vec<f64> = cov_matrix.into_iter().flatten().map(|x| *x).collect();
		//let array = DMatrix::from_row_slice(size, size, &flat);
		//let chol = Cholesky::new(array).expect("Matrix is not positive-definite");
		//let decomposition = chol.l();
		//// Random number generator
		//let mut rng = StdRng::seed_from_u64(seed);
		//
		//let normals: Array1<f64> = Array1::from_iter((0..size).map(|_| draw_normal(0.0, 1.0, -100.0, 100.0, &mut rng).unwrap()).into_iter());
		//let factors = Array2::from_shape_vec((size, size), Vec::<f64>::from(decomposition.as_slice())).unwrap();
		//let result: Vec::<f64> = Vec::<f64>::from(factors.t().dot(&normals).as_slice().unwrap());
		//Some(result)

		Ok(0.5)
	}
}
