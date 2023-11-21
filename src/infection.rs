pub struct Infection {
	peak_strength: f64,
	peak_time: f64,
	max_days: f64,
	days: u32,
}

impl Infection {
	pub fn init_infection() -> Self {
		Infection {
			peak_strength: 0.5,
			peak_time: 6.0,
			max_days: 14.0,
			days: 0,
		}
	}

	pub fn progress_diease(self: &mut Self, days: u32) -> bool {
		self.days += 1;
		f64::from(self.days) < self.max_days
	}

	pub fn get_infectivity(self: &Self) -> f64 {
		self.peak_strength
			* if f64::from(self.days) < self.peak_time {
				1.0 - f64::from(self.days) / self.peak_time
			} else {
				(f64::from(self.days) - self.peak_time) / (self.max_days - self.peak_time)
			}
	}
}
