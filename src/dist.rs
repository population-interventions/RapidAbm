use rand::{rngs::StdRng, Rng, SeedableRng};
use rand_distr::{Beta, Distribution, Normal};
use serde::Deserialize;
use std::{error::Error, fmt};

use family;

#[derive(Debug, Clone, PartialEq)]
pub struct UncertaintySpecifiationError {
	pub details: String,
}

#[derive(PartialEq, Deserialize, Debug, std::cmp::Eq, Hash, Clone)]
pub enum DistType {
	Uniform,
	LogUniform,
	LogOddsUniform,
	Fixed,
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

pub fn pr_to_ln_odds(value: f64) -> f64 {
	f64::ln(value / (1.0 - value))
}

pub fn ln_odds_to_pr(value: f64) -> f64 {
	f64::exp(value) / (1.0 + f64::exp(value))
}

pub fn pr_to_odds(value: f64) -> f64 {
	value / (1.0 - value)
}

pub fn odds_to_pr(value: f64) -> f64 {
	value / (1.0 + value)
}

pub fn draw_uniform_integer(lower: f64, upper: f64, rng: &mut StdRng) -> i32 {
	if lower == upper {
		return lower as i32
	}
	rng.gen_range(lower..upper).floor() as i32
}

pub fn draw_uniform(lower: f64, upper: f64, rng: &mut StdRng) -> f64 {
	rng.gen_range(lower..upper)
}

pub fn draw_log_uniform(lower: f64, upper: f64, rng: &mut StdRng) -> f64 {
	f64::exp(rng.gen_range(f64::ln(lower)..f64::ln(upper)))
}

pub fn with_probability(prob: f64, rng: &mut StdRng) -> bool {
	draw_uniform(0.0, 1.0, rng) < prob
}

pub fn draw_sex(male_chance: f64, rng: &mut StdRng) -> family::Sex {
	if with_probability(male_chance, rng) {
		family::Sex::Male
	} else {
		family::Sex::Female
	}
}

pub fn draw_normal_integer(
	mean: f64,
	std: f64,
	lower: i32,
	upper: i32,
	rng: &mut StdRng,
) -> Result<i32, Box<dyn Error>> {
	let normal = Normal::new(mean + 0.5, std)?;
	let mut result = normal.sample(rng).floor() as i32;
	while result < lower || result >= upper {
		result = normal.sample(rng).floor() as i32;
	}
	Ok(result)
}

pub fn draw_normal(
	mean: f64,
	std: f64,
	lower: f64,
	upper: f64,
	rng: &mut StdRng,
) -> Result<f64, Box<dyn Error>> {
	let normal = Normal::new(mean, std)?;
	let mut result = normal.sample(rng);
	while result < lower || result >= upper {
		result = normal.sample(rng);
	}
	Ok(result)
}

pub fn beta(mean: f64, std: f64, rng: &mut StdRng) -> Result<f64, Box<dyn Error>> {
	let varn = f64::powf(std, 2.0);
	let nu = mean * (1.0 - mean) / varn;
	let alpha = mean * nu;
	let beta = (1.0 - mean) * nu;
	let beta_dist = Beta::new(alpha, beta)?;
	Ok(beta_dist.sample(rng))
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

pub fn draw_beta_integer(
	mean: f64,
	std: f64,
	lower: u32,
	upper: u32,
	rng: &mut StdRng,
) -> Result<u32, Box<dyn Error>> {
	let range = (upper as f64 - lower as f64);
	let mean = (mean + 0.5 - lower as f64) / range;
	let std = std / range;
	let draw = beta(mean, std, rng)?;
	let result = draw * range + lower as f64;
	Ok(u32::max(
		lower,
		u32::min(upper, f64::max(0.0, result).floor() as u32),
	))
}

pub fn draw_generic(
	dist_type: &DistType,
	mean: f64,
	std: f64,
	lower: f64,
	upper: f64,
	draw_percentile: &Option<f64>,
	rng: &mut StdRng,
) -> f64 {
	if let Some(percentile) = draw_percentile {
		return match dist_type {
			DistType::Uniform => (lower * (1.0 - percentile) + upper) * percentile,
			DistType::LogUniform => {
				f64::exp(f64::ln(lower) * (1.0 - percentile) + f64::ln(upper) * percentile)
			}
			DistType::LogOddsUniform => {
				ln_odds_to_pr(pr_to_ln_odds(lower) * (1.0 - percentile) + pr_to_ln_odds(upper) * percentile)
			}
			DistType::Fixed => mean,
		};
	}
	match dist_type {
		DistType::Uniform => draw_uniform(lower, upper, rng),
		DistType::LogUniform => draw_log_uniform(lower, upper, rng),
		DistType::LogOddsUniform => odds_to_pr(draw_log_uniform(lower, upper, rng)),
		DistType::Fixed => mean,
	}
}

pub fn pick_random_option<T: Clone>(
	item_list: &Vec<RandomItem<T>>,
	rng: &mut StdRng,
) -> Result<T, Box<dyn Error>> {
	let mut total: f64 = 0.0;
	for item in item_list.iter() {
		total += item.chance;
	}
	if total > 1.0000000000001 || total < 0.999999999 {
		return Err(Box::new(UncertaintySpecifiationError {
			details: String::from(format!(
				"total probability of random options sums to {:?} instead of 1",
				total
			)),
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
		details: String::from(format!(
			"total probability of random options sums to {:?} instead of 1",
			total
		)),
	}));
}

pub fn pick_random_option_mut_ref<'a, T>(
	item_list: &'a mut Vec<RandomItem<T>>,
	rng: &mut StdRng,
) -> Result<&'a mut T, Box<dyn Error>> {
	let mut total: f64 = 0.0;
	for item in item_list.iter() {
		total += item.chance;
	}
	if total != 1.0 {
		return Err(Box::new(UncertaintySpecifiationError {
			details: String::from(format!(
				"total probability of random options sums to {:?} instead of 1",
				total
			)),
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
		details: String::from(format!(
			"total probability of random options sums to {:?} instead of 1",
			total
		)),
	}));
}

pub fn pick_random_option_ref<'a, T>(
	item_list: &'a Vec<RandomItem<T>>,
	rng: &mut StdRng,
) -> Result<&'a T, Box<dyn Error>> {
	let mut total: f64 = 0.0;
	for item in item_list.iter() {
		total += item.chance;
	}
	if total != 1.0 {
		return Err(Box::new(UncertaintySpecifiationError {
			details: String::from(format!(
				"total probability of random options sums to {:?} instead of 1",
				total
			)),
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
		details: String::from(format!(
			"total probability of random options sums to {:?} instead of 1",
			total
		)),
	}));
}
