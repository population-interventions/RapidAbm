pub struct Policy;
use agent::WorkType;

impl Policy {
	pub fn super_spread_chance(self: &Self) -> f64 {
		0.005
	}
	pub fn gather_chance(self: &Self) -> f64 {
		0.06
	}
	pub fn gather_radius(self: &Self) -> f64 {
		8.0
	}
	pub fn work_chance(self: &Self, work_type: &WorkType) -> f64 {
		// TODO have policies
		match work_type {
			WorkType::Essential => 0.8,
			WorkType::Gather => 0.5,
			WorkType::None => 0.0,
			WorkType::Student => 0.7,
			WorkType::Worker => 0.6,
		}
	}
}
