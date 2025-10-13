use crate::MAX_AGE;
use crate::error;
use std::collections::BTreeMap;
use std::{cmp::Ord, error::Error};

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

pub fn apply_odds_to_pr(pr: f64, odds: f64) -> f64 {
	if odds == 1.0 {
		pr
	} else {
		odds_to_pr(pr_to_odds(pr) * odds)
	}
}

pub fn checked_pr_to_ln_odds(value: f64) -> Result<f64, Box<dyn Error>> {
	let output = pr_to_ln_odds(value);
	if !output.is_finite() {
		return error::error_dyn(format!("checked_pr_to_ln_odds tried to convert {:?} to {:?}", value, output));
	}
	Ok(output)
}

pub fn optional_bounds<T: Ord>(value: T, lower: Option<T>, upper: Option<T>) -> T {
	let mut value = value;
	if let Some(upper) = upper {
		value = T::min(value, upper);
	}
	if let Some(lower) = lower {
		value = T::max(value, lower);
	}
	value
}

pub fn generate_outcome_age_cache(base: f64, at_10: f64, at_90: f64) -> [f64; MAX_AGE as usize] {
	if at_10 == 0.0 || at_90 == 0.0 {
		return [0.0; MAX_AGE as usize];
	}
	let at_10_ln_odds = pr_to_ln_odds(base * at_10);
	let at_90_ln_odds = pr_to_ln_odds(base * at_90);
	let gradient = (at_90_ln_odds - at_10_ln_odds) / 80.0;
	let intercept = at_10_ln_odds - 10.0 * gradient;

	//print!("Lower pin {:?}, upper pin {:?}\n", at_10, at_90);
	let mut chance: [f64; MAX_AGE as usize] = [0.0; MAX_AGE as usize];
	for age in 0..MAX_AGE as usize {
		chance[age] = ln_odds_to_pr(intercept + (age as f64) * gradient);
		//print!("{:?}, {:?}\n", age, chance[age]);
	}
	chance
}

pub fn generate_adult_outcome_age_cache(base: f64, at_20: f64, at_100: f64, to_zero_at: usize) -> [f64; MAX_AGE as usize] {
	if at_20 == 0.0 || at_100 == 0.0 {
		return [0.0; MAX_AGE as usize];
	}
	let at_20_ln_odds = pr_to_ln_odds(base * at_20);
	let at_100_ln_odds = pr_to_ln_odds(base * at_100);
	let gradient = (at_100_ln_odds - at_20_ln_odds) / 80.0;
	let intercept = at_20_ln_odds - 20.0 * gradient;

	let mut chance: [f64; MAX_AGE as usize] = [0.0; MAX_AGE as usize];
	if to_zero_at < 19 {
		for age in (to_zero_at + 1)..20 as usize {
			chance[age] = at_20 * (age - to_zero_at) as f64 / (20.0 - to_zero_at as f64);
			//print!("{:?}, {:?}\n", age, chance[age]);
		}
	}
	for age in 20..MAX_AGE as usize {
		chance[age] = ln_odds_to_pr(intercept + (age as f64) * gradient);
		//print!("{:?}, {:?}\n", age, chance[age]);
	}
	chance
}

pub fn read_number_from_map(key: &str, err_string: &str, map: &BTreeMap<String, structmap::value::Value>) -> Result<f64, Box<dyn Error>> {
	let value = map
		.get(key)
		.ok_or(error::raw_error(&err_string))?
		.f64()
		.ok_or(error::raw_error(&err_string))?;
	Ok(value)
}
