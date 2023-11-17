use world;
use agent;

pub struct SimConfig {
	pub(crate) world_width: u32,
	pub(crate) world_height: u32,
	pub(crate) agent_count: u32,
}

pub struct Simulation {
	world: world::World,
}

impl Simulation {
	pub fn init_simulation(config: &SimConfig) -> Simulation {
		let mut world = world::World::init_world(config);
		let mut state = Simulation {
			world: world,
		};
		state
	}

	pub fn run_simulation(self: Self, config: &SimConfig) {
	}
}