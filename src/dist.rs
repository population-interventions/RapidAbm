use rand::{rngs::StdRng, RngCore, SeedableRng};
use rand_distr::{Beta, Distribution, Normal};
use std::{cell::RefCell, error::Error, rc::Rc};

pub fn rounded_normal_dist(mean: f64, std: f64, rng: &mut StdRng) -> Result<u32, Box<dyn Error>> {
	let normal = Normal::new(mean, std)?;
	Ok(f64::max(0.0, normal.sample(rng)).round() as u32)
}

pub fn offset_beta(
	mean: f64,
	max_deviation: f64,
	alpha_beta: f64,
	rng: &mut StdRng,
) -> Result<f64, Box<dyn Error>> {
	let beta = Beta::new(alpha_beta, alpha_beta)?;
	Ok(mean + (beta.sample(rng) - 0.5) * max_deviation * 2.0)
}

pub fn rounded_offset_beta(
	mean: f64,
	max_deviation: f64,
	alpha_beta: f64,
	rng: &mut StdRng,
) -> Result<u32, Box<dyn Error>> {
	Ok(f64::max(0.0, offset_beta(mean, max_deviation, alpha_beta, rng)?).round() as u32)
}
