use simulation;

pub struct World {
	width: u32,
	height: u32,
}

impl World {
	pub fn init_world(config: simulation::SimConfig) -> World {
		World {
			width: config.world_width,
			height: config.world_height,
		}
	}
}
