use dist;

pub struct Protection {
	pub start_day: u32,
	pub start_immunity: f64,
	pub wane_per_day: f64,
}

impl Protection {
	pub fn new(day: u32) -> Self {
		Protection {
			start_day: day,
			start_immunity: dist::pr_to_ln_odds(0.9),
			wane_per_day: 0.02,
			// TODO, add more effects, such as reduced infectivity and infection duration.
		}
	}

	pub fn get_immunity(self: &Self, day: u32) -> f64 {
		dist::ln_odds_to_pr(self.start_immunity - self.wane_per_day * f64::from(day - self.start_day))
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	//use more_asserts;

	#[test]
	fn default_protection_test() {
		let prot = Protection::new(0);
		assert_eq!(prot.get_immunity(0), 0.9);
	}
}
