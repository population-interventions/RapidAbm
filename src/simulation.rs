use world;

pub fn hello_simulation() {
	println!("Hello, simulation!");
}

pub struct SimConfig {
	pub(crate) world_width: u32,
	pub(crate) world_height: u32,
	pub(crate) agent_count: u32,
}

struct Simulation {
	world: world::World,
}

pub fn run_simulation(config: SimConfig) {
	let mut state = Simulation {
		world: world::World::init_world(config),
	};
}
