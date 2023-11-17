use simulation;
use rand::Rng;

pub struct World {
	width: u32,
	height: u32,
	rng: rand::rngs::ThreadRng,
}

#[derive(Debug)]
pub struct Location {
	x: f64,
	y: f64,
}

impl World {
	pub fn init_world(config: &simulation::SimConfig) -> World {
		World {
			width: config.world_width,
			height: config.world_height,
			rng: rand::thread_rng(),
		}
	}

	pub fn sample_location(self: &mut Self) -> Location {
		Location {
			x: self.rng.gen::<f64>() * f64::from(self.width),
			y: self.rng.gen::<f64>() * f64::from(self.height),
		}
	}

	pub fn move_in_random_direction(self: &mut Self, loc: &Location, max_distance: &f64) -> Location {
		let distance = self.rng.gen::<f64>() * max_distance;
		let angle = self.rng.gen::<f64>() * std::f64::consts::PI;
		Location {
			x: (loc.x + distance * angle.cos()) % f64::from(self.width),
			y: (loc.y + distance * angle.sin()) % f64::from(self.height),
		}
	}
}
