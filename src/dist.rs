use nalgebra::{Cholesky, DMatrix};
use ndarray::{Array1, Array2};
use rand::{Rng, SeedableRng, rngs::StdRng};
use rand_distr::{Beta, Distribution, Gamma, Normal};
use serde::{Deserialize, Serialize};
use statrs::distribution::ContinuousCDF;
use std::{error::Error, fmt};

use crate::error;
use crate::family;
use crate::util;

#[derive(Debug, Clone, PartialEq)]
pub struct UncertaintySpecifiationError {
	pub details: String,
}

#[derive(PartialEq, Serialize, Deserialize, Debug, std::cmp::Eq, Hash, Clone, Copy)]
pub enum InputDistType {
	Beta,
	Normal,
	LogNormal,
	Gamma,
	Uniform,
	LogUniform,
	LogOddsUniform,
	Fixed,
}

#[derive(Debug)]
pub enum DistType {
	Beta {
		dist: Beta<f64>,
		alpha: f64,
		beta: f64,
		scale: f64,
		offset: f64,
	},
	Normal {
		dist: Normal<f64>,
		mean: f64,
		std: f64,
		lower: f64,
		upper: f64,
	},
	LogNormal {
		log_dist: Normal<f64>,
		log_mean: f64,
		log_std: f64,
		log_lower: Option<f64>,
		log_upper: f64,
	},
	Gamma {
		dist: Gamma<f64>,
		shape: f64,
		scale: f64,
		lower: Option<f64>,
		upper: f64,
	},
	Uniform {
		lower: f64,
		upper: f64,
	},
	LogUniform {
		log_lower: f64,
		log_upper: f64,
	},
	LogOddsUniform {
		logodd_lower: f64,
		logodd_upper: f64,
	},
	Fixed {
		value: f64,
	},
}

impl DistType {
	pub fn get_distribution(distribution: InputDistType, mean: f64, std: f64, lower: f64, upper: f64) -> Result<DistType, Box<dyn Error>> {
		Ok(match distribution {
			InputDistType::Beta => DistType::get_beta_parameters(mean, std, lower, upper)?,
			InputDistType::Normal => DistType::Normal {
				dist: Normal::new(mean, std)?,
				mean: mean,
				std: std,
				lower: lower,
				upper: upper,
			},
			InputDistType::LogNormal => DistType::get_log_normal_parameters(mean, std, lower, upper)?,
			InputDistType::Gamma => DistType::get_gamma_parameters(mean, std, lower, upper)?,
			InputDistType::Uniform => DistType::Uniform {
				lower: lower,
				upper: upper,
			},
			InputDistType::LogUniform => DistType::LogUniform {
				log_lower: f64::ln(lower),
				log_upper: f64::ln(upper),
			},
			InputDistType::LogOddsUniform => DistType::LogOddsUniform {
				logodd_lower: util::checked_pr_to_ln_odds(lower)?,
				logodd_upper: util::checked_pr_to_ln_odds(upper)?,
			},
			InputDistType::Fixed => DistType::Fixed { value: mean },
		})
	}

	fn get_log_normal_parameters(mean: f64, std: f64, lower: f64, upper: f64) -> Result<DistType, Box<dyn Error>> {
		let log_mean = f64::ln(mean.powi(2) / f64::sqrt(mean.powi(2) + std.powi(2)));
		let log_std = f64::sqrt(f64::ln(1.0 + std.powi(2) / mean.powi(2)));
		Ok(DistType::LogNormal {
			log_dist: Normal::new(log_mean, log_std)?,
			log_mean: mean.ln(),
			log_std: std.ln(),
			log_upper: upper.ln(),
			log_lower: if lower > 0.0 { Some(lower.ln()) } else { None },
		})
	}

	fn get_gamma_parameters(mean: f64, std: f64, lower: f64, upper: f64) -> Result<DistType, Box<dyn Error>> {
		let shape = f64::powi(mean / std, 2);
		let scale = f64::powi(std, 2) / mean;
		Ok(DistType::Gamma {
			dist: Gamma::new(shape, scale)?,
			shape: shape,
			scale: scale,
			upper: upper,
			lower: if lower > 0.0 { Some(lower) } else { None },
		})
	}

	fn get_normal_percentile(mean: f64, std: f64, lower: Option<f64>, upper: Option<f64>, percentile: f64) -> Result<f64, Box<dyn Error>> {
		let dist = statrs::distribution::Normal::new(mean, std)?;
		let lower_percentile = if let Some(lower) = lower { dist.cdf(lower) } else { 0.0 };
		let upper_percentile = if let Some(upper) = upper { dist.cdf(upper) } else { 1.0 };
		let percentile = lower_percentile + (upper_percentile - lower_percentile) * percentile;
		Ok(dist.inverse_cdf(percentile))
	}

	fn get_gamma_percentile(
		shape: f64,
		scale: f64,
		lower: Option<f64>,
		upper: Option<f64>,
		percentile: f64,
	) -> Result<f64, Box<dyn Error>> {
		let dist = statrs::distribution::Gamma::new(shape, scale)?;
		let lower_percentile = if let Some(lower) = lower { dist.cdf(lower) } else { 0.0 };
		let upper_percentile = if let Some(upper) = upper { dist.cdf(upper) } else { 1.0 };
		let percentile = lower_percentile + (upper_percentile - lower_percentile) * percentile;
		Ok(dist.inverse_cdf(percentile))
	}

	fn get_beta_parameters(mean: f64, std: f64, lower: f64, upper: f64) -> Result<DistType, Box<dyn Error>> {
		let mean = (mean - lower) / (upper - lower);
		let std = std / (upper - lower);
		let varn = f64::powf(std, 2.0);
		let nu = mean * (1.0 - mean) / varn;
		let alpha = mean * nu;
		let beta = (1.0 - mean) * nu;
		Ok(DistType::Beta {
			dist: Beta::new(alpha, beta)?,
			alpha: alpha,
			beta: beta,
			scale: (upper - lower),
			offset: lower,
		})
	}

	fn beta_draw(beta_dist: &Beta<f64>, scale: &f64, offset: &f64, rng: &mut StdRng) -> f64 {
		let result = beta_dist.sample(rng);
		let result = result * scale + offset;
		result
	}

	fn get_beta_percentile(alpha: f64, beta: f64, scale: f64, offset: f64, percentile: f64) -> Result<f64, Box<dyn Error>> {
		let dist = statrs::distribution::Beta::new(alpha, beta)?;
		Ok(dist.inverse_cdf(percentile) * scale + offset)
	}

	pub fn draw_maybe_percentile(self: &Self, draw_percentile: &Option<f64>, rng: &mut StdRng) -> Result<f64, Box<dyn Error>> {
		if let Some(percentile) = draw_percentile {
			return match self {
				DistType::Beta {
					dist,
					alpha,
					beta,
					scale,
					offset,
				} => Ok(DistType::get_beta_percentile(*alpha, *beta, *scale, *offset, *percentile)?),
				DistType::Normal {
					dist,
					mean,
					std,
					lower,
					upper,
				} => Ok(DistType::get_normal_percentile(
					*mean,
					*std,
					Some(*lower),
					Some(*upper),
					*percentile,
				)?),
				DistType::LogNormal {
					log_dist,
					log_mean,
					log_std,
					log_lower,
					log_upper,
				} => Ok(DistType::get_normal_percentile(*log_mean, *log_std, *log_lower, Some(*log_upper), *percentile)?.exp()),
				DistType::Gamma {
					dist,
					shape,
					scale,
					lower,
					upper,
				} => Ok(DistType::get_gamma_percentile(*shape, *scale, *lower, Some(*upper), *percentile)?),
				DistType::Uniform { lower, upper } => Ok(lower * (1.0 - percentile) + upper * percentile),
				DistType::LogUniform { log_lower, log_upper } => Ok(f64::exp(*log_lower * (1.0 - percentile) + *log_upper * percentile)),
				DistType::LogOddsUniform {
					logodd_lower,
					logodd_upper,
				} => Ok(util::ln_odds_to_pr(*logodd_lower * (1.0 - percentile) + *logodd_upper * percentile)),
				DistType::Fixed { value } => Ok(*value),
			};
		}
		Ok(self.draw(rng))
	}

	pub fn draw(self: &Self, rng: &mut StdRng) -> f64 {
		match self {
			DistType::Beta {
				dist,
				alpha,
				beta,
				scale,
				offset,
			} => DistType::beta_draw(dist, scale, offset, rng),
			DistType::Normal {
				dist,
				mean,
				std,
				lower,
				upper,
			} => draw_normal_from_dist(dist, *lower, *upper, rng),
			DistType::LogNormal {
				log_dist,
				log_mean,
				log_std,
				log_lower,
				log_upper,
			} => draw_normal_from_dist(log_dist, log_lower.unwrap_or(-1000000000.0), *log_upper, rng).exp(),
			DistType::Gamma {
				dist,
				shape,
				scale,
				lower,
				upper,
			} => draw_gamma_from_dist(dist, lower.unwrap_or(-1000000000.0), *upper, rng),
			DistType::Uniform { lower, upper } => draw_uniform(*lower, *upper, rng),
			DistType::LogUniform { log_lower, log_upper } => f64::exp(draw_uniform(*log_lower, *log_upper, rng)),
			DistType::LogOddsUniform {
				logodd_lower,
				logodd_upper,
			} => util::ln_odds_to_pr(draw_uniform(*logodd_lower, *logodd_upper, rng)),
			DistType::Fixed { value } => *value,
		}
	}
}

impl fmt::Display for UncertaintySpecifiationError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "model spec error: {:?}", self.details)
	}
}

impl Error for UncertaintySpecifiationError {
	fn description(&self) -> &str {
		&self.details
	}
}

#[derive(Debug)]
pub struct RandomItem<T> {
	pub chance: f64,
	pub value: T,
}

impl<T> RandomItem<T> {
	pub fn new(chance: f64, value: T) -> RandomItem<T> {
		RandomItem {
			chance: chance,
			value: value,
		}
	}
}

pub fn init_rng(seed: u64) -> StdRng {
	StdRng::seed_from_u64(seed)
}

pub fn draw_uniform_integer(lower: f64, upper: f64, rng: &mut StdRng) -> i32 {
	if lower == upper {
		return lower as i32;
	}
	rng.gen_range(lower..upper).floor() as i32
}

pub fn draw_uniform(lower: f64, upper: f64, rng: &mut StdRng) -> f64 {
	rng.gen_range(lower..upper)
}

pub fn random_round(value: f64, rng: &mut StdRng) -> i32 {
	if value == 0.0 {
		value as i32
	} else {
		(value + rng.gen_range(0.0..1.0)).floor() as i32
	}
}

pub fn draw_log_uniform(lower: f64, upper: f64, rng: &mut StdRng) -> f64 {
	f64::exp(rng.gen_range(f64::ln(lower)..f64::ln(upper)))
}

pub fn with_probability(prob: f64, rng: &mut StdRng) -> bool {
	if prob == 0.0 {
		false
	} else if prob == 1.0 {
		true
	} else {
		draw_uniform(0.0, 1.0, rng) < prob
	}
}

pub fn draw_sex(male_chance: f64, rng: &mut StdRng) -> family::Sex {
	if with_probability(male_chance, rng) {
		family::Sex::Male
	} else {
		family::Sex::Female
	}
}

pub fn draw_normal_integer(mean: f64, std: f64, lower: f64, upper: f64, rng: &mut StdRng) -> Result<i32, Box<dyn Error>> {
	if std == 0.0 {
		return Ok(mean.floor() as i32);
	}
	let normal = Normal::new(mean, std)?;
	let lower: f64 = lower - 0.5;
	let upper: f64 = upper - 0.5;
	let mut result = normal.sample(rng);
	while result < lower || result >= upper {
		result = normal.sample(rng);
	}
	Ok((result + 0.5).floor() as i32)
}

pub fn draw_normal_from_dist(dist: &Normal<f64>, lower: f64, upper: f64, rng: &mut StdRng) -> f64 {
	let mut result = dist.sample(rng);
	while result < lower || result >= upper {
		result = dist.sample(rng);
	}
	result
}

pub fn draw_gamma_from_dist(dist: &Gamma<f64>, lower: f64, upper: f64, rng: &mut StdRng) -> f64 {
	let mut result = dist.sample(rng);
	while result < lower || result >= upper {
		result = dist.sample(rng);
	}
	result
}

pub fn draw_normal(mean: f64, std: f64, lower: f64, upper: f64, rng: &mut StdRng) -> Result<f64, Box<dyn Error>> {
	let normal = Normal::new(mean, std)?;
	let mut result = normal.sample(rng);
	while result < lower || result >= upper {
		result = normal.sample(rng);
	}
	Ok(result)
}

pub fn draw_log_normal(mean: f64, std: f64, lower: f64, upper: f64, rng: &mut StdRng) -> Result<f64, Box<dyn Error>> {
	if std <= 0.0 {
		return Ok(mean);
	}
	let dist = DistType::get_log_normal_parameters(mean, std, lower, upper)?;
	Ok(dist.draw(rng))
}

pub fn beta(mean: f64, std: f64, lower: f64, upper: f64, rng: &mut StdRng) -> Result<f64, Box<dyn Error>> {
	let mean = (mean - lower) / (upper - lower);
	let std = std / (upper - lower);
	let varn = f64::powf(std, 2.0);
	let nu = mean * (1.0 - mean) / varn;
	let alpha = mean * nu;
	let beta = (1.0 - mean) * nu;
	let beta_dist = Beta::new(alpha, beta)?;
	let result = beta_dist.sample(rng);
	let result = result * (upper - lower) + lower;
	Ok(result)
}

pub fn offset_beta(mean: f64, max_deviation: f64, alpha_beta: f64, rng: &mut StdRng) -> Result<f64, Box<dyn Error>> {
	let beta = Beta::new(alpha_beta, alpha_beta)?;
	Ok(mean + (beta.sample(rng) - 0.5) * max_deviation * 2.0)
}

pub fn rounded_offset_beta(mean: f64, max_deviation: f64, alpha_beta: f64, rng: &mut StdRng) -> Result<u32, Box<dyn Error>> {
	Ok(f64::max(0.0, offset_beta(mean, max_deviation, alpha_beta, rng)?).round() as u32)
}

pub fn draw_beta_integer(mean: f64, std: f64, lower: u32, upper: u32, rng: &mut StdRng) -> Result<u32, Box<dyn Error>> {
	let range = (upper as f64 - lower as f64);
	let mean = (mean + 0.5 - lower as f64) / range;
	let std = std / range;
	let draw = beta(mean, std, 0.0, 1.0, rng)?;
	let result = draw * range + lower as f64;
	Ok(u32::max(lower, u32::min(upper, f64::max(0.0, result).floor() as u32)))
}

pub fn pick_random_option<T: Clone>(item_list: &Vec<RandomItem<T>>, rng: &mut StdRng) -> Result<T, Box<dyn Error>> {
	let mut total: f64 = 0.0;
	for item in item_list.iter() {
		total += item.chance;
	}
	if total > 1.0000000000001 || total < 0.999999999 {
		return Err(Box::new(UncertaintySpecifiationError {
			details: String::from(format!("total probability of random options sums to {:?} instead of 1", total)),
		}));
	}
	let mut total: f64 = 0.0;
	let draw = draw_uniform(0.0, 1.0, rng);
	for item in item_list.iter() {
		total += item.chance;
		if draw < total {
			return Ok(item.value.clone());
		}
	}
	return Err(Box::new(UncertaintySpecifiationError {
		details: String::from(format!("total probability of random options sums to {:?} instead of 1", total)),
	}));
}

pub fn pick_random_option_mut_ref<'a, T>(item_list: &'a mut Vec<RandomItem<T>>, rng: &mut StdRng) -> Result<&'a mut T, Box<dyn Error>> {
	let mut total: f64 = 0.0;
	for item in item_list.iter() {
		total += item.chance;
	}
	if total != 1.0 {
		return Err(Box::new(UncertaintySpecifiationError {
			details: String::from(format!("total probability of random options sums to {:?} instead of 1", total)),
		}));
	}
	let mut total: f64 = 0.0;
	let draw = draw_uniform(0.0, 1.0, rng);
	for item in item_list.iter_mut() {
		total += item.chance;
		if draw < total {
			return Ok(&mut item.value);
		}
	}
	return Err(Box::new(UncertaintySpecifiationError {
		details: String::from(format!("total probability of random options sums to {:?} instead of 1", total)),
	}));
}

pub fn pick_random_option_ref<'a, T>(item_list: &'a Vec<RandomItem<T>>, rng: &mut StdRng) -> Result<&'a T, Box<dyn Error>> {
	let mut total: f64 = 0.0;
	for item in item_list.iter() {
		total += item.chance;
	}
	if total != 1.0 {
		return Err(Box::new(UncertaintySpecifiationError {
			details: String::from(format!("total probability of random options sums to {:?} instead of 1", total)),
		}));
	}
	let mut total: f64 = 0.0;
	let draw = draw_uniform(0.0, 1.0, rng);
	for item in item_list.iter() {
		total += item.chance;
		if draw < total {
			return Ok(&item.value);
		}
	}
	return Err(Box::new(UncertaintySpecifiationError {
		details: String::from(format!("total probability of random options sums to {:?} instead of 1", total)),
	}));
}

pub fn get_mean_std(value_list: &Vec<f64>) -> (f64, f64) {
	let mean = value_list.iter().sum::<f64>() / value_list.len() as f64;
	let variance = value_list.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / value_list.len() as f64;
	let std = variance.sqrt();
	(mean, std)
}

#[cfg(test)]
mod tests {
	use super::*;
	use more_asserts;
	
	fn assert_within_tolerance(result: f64, target: f64, tolerance: f64) {
		more_asserts::assert_gt!(result, target - tolerance);
		more_asserts::assert_lt!(result, target + tolerance);
	}

	#[test]
	fn test_gamma() {
		let mut rng = StdRng::seed_from_u64(12);
		let dist = DistType::get_distribution(InputDistType::Gamma, 1.4, 0.2, 0.1, 8.0).unwrap();

		let mut results: Vec<f64> = Vec::new();
		for _ in 0..100000 {
			results.push(dist.draw(&mut rng));
		}
		let (mean, std) = get_mean_std(&results);
		println!("{:?}, {:?}", &mean, &std);
		assert_within_tolerance(mean, 1.4, 0.01);
		assert_within_tolerance(std, 0.2, 0.01);
	}
	
	#[test]
	fn test_log_normal() {
		let mut rng = StdRng::seed_from_u64(12);
		let dist = DistType::get_distribution(InputDistType::LogNormal, 8.94, 4.65, 0.001, 400.0).unwrap();

		let mut results: Vec<f64> = Vec::new();
		for _ in 0..1000000 {
			results.push(dist.draw(&mut rng));
		}
		let (mean, std) = get_mean_std(&results);
		println!("{:?}, {:?}", &mean, &std);
		assert_within_tolerance(mean, 8.94, 0.01);
		assert_within_tolerance(std, 4.65, 0.01);
	}
	
	#[test]
	fn test_log_odds_uniform() {
		let mut rng = StdRng::seed_from_u64(12);
		let dist = DistType::get_distribution(InputDistType::LogOddsUniform, 0.0, 0.0, 1e-6, 0.02).unwrap();

		let mut results: Vec<f64> = Vec::new();
		for _ in 0..1000000 {
			results.push(dist.draw(&mut rng));
		}
		let min = results.iter().min_by(|a, b| a.partial_cmp(b).unwrap()).unwrap();
		let max = results.iter().max_by(|a, b| a.partial_cmp(b).unwrap()).unwrap();
		println!("{:?}, {:?}", &min, &max);
		assert_within_tolerance(*min, 1e-6, 0.01);
		assert_within_tolerance(*max, 0.02, 0.01);
	}
	
	#[test]
	fn draw_from_list() {
		let mut rng = StdRng::seed_from_u64(12);
		let item_list = vec![
			RandomItem { chance: 0.0, value: 0 },
			RandomItem { chance: 0.8, value: 1 },
			RandomItem { chance: 0.0, value: 2 },
			RandomItem { chance: 0.2, value: 3 },
		];

		let mut results: Vec<u32> = Vec::new();
		for _ in 0..10000 {
			results.push(pick_random_option(&item_list, &mut rng).unwrap());
		}
		let total: u32 = results.iter().sum();
		more_asserts::assert_gt!(total, 13800);
		more_asserts::assert_lt!(total, 14200);
	}

	#[test]
	fn draw_from_list_exact() {
		let mut rng = StdRng::seed_from_u64(12);
		let item_list = vec![
			RandomItem { chance: 0.0, value: 0 },
			RandomItem { chance: 1.0, value: 1 },
			RandomItem { chance: 0.0, value: 2 },
			RandomItem { chance: 0.0, value: 3 },
		];

		let mut results: Vec<u32> = Vec::new();
		for _ in 0..10000 {
			results.push(pick_random_option(&item_list, &mut rng).unwrap());
		}
		let total: u32 = results.iter().sum();
		assert_eq!(total, 10000);
	}
}
