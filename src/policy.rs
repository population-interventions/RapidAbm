pub struct Policy;

impl Policy {
	pub fn gather_chance(self: &Self) -> f64 {
		0.1
	}

	pub fn gather_radius(self: &Self) -> f64 {
		8.0
	}
}
