mod agent;
mod simulation;
mod world;
mod infection;
mod observer;

extern crate rand;

fn main() {
	println!("Main Running");

	let test_conf = simulation::SimConfig {
		world_width: 150,
		world_height: 150,
		agent_count: 50000,
		agent_speed: 1.5,
		init_infections: 1,
		seed: 32,
		sim_days: 300,
	};

	let mut state = simulation::Simulation::init_simulation(test_conf);
	state.run_simulation();
}
