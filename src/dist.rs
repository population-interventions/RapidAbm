use rand::{rngs::StdRng, Rng, RngCore, SeedableRng};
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

pub fn beta(mean: f64, std: f64, rng: &mut StdRng) -> Result<f64, Box<dyn Error>> {
	let varn = f64::powf(std, 2.0);
	let nu = mean * (1.0 - mean) / varn;
	let alpha = mean * nu;
	let beta = (1.0 - mean) * nu;
	let beta_dist = Beta::new(alpha, beta)?;
	Ok(beta_dist.sample(rng))
}

pub fn with_probability(prob: f64, rng: &mut StdRng) -> bool {
	rng.gen_range(0.0..1.0) < prob
}

pub fn pr_to_ln_odds(value: f64) -> f64 {
	f64::ln(value / (1.0 - value))
}

pub fn ln_odds_to_pr(value: f64) -> f64 {
	f64::exp(value) / (1.0 + f64::exp(value))
}
