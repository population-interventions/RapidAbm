mod simulation;
mod world;
mod agent;

extern crate rand;

fn main() {
	println!("Hello, world!");

	let mut rng = rand::thread_rng();

	let test_conf = simulation::SimConfig {
		world_width: 20,
		world_height: 20,
		agent_count: 100,
	};

	let mut state = simulation::Simulation::init_simulation(&test_conf);
	state.run_simulation(&test_conf);
}
