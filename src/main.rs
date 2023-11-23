mod agent;
mod dist;
mod error;
mod infection;
mod input;
mod observer;
mod simulation;
mod world;

use std::env;
use std::path::Path;
extern crate csv;
extern crate rand;
extern crate rand_distr;
extern crate serde;

fn main() {
	println!("Main Running");

	let test_conf = simulation::SimConfig {
		world_width: 60,
		world_height: 60,
		agent_count: 50,
		agent_speed: 1.5,
		init_infections: 1,
		seed: 32,
		sim_days: 30,
		house_size_mean: 3.0,
		house_size_max_deviation: 2.0,
		..simulation::SimConfig::default()
	};
	match env::current_exe() {
		Ok(exe_path) => println!("Path of this executable is: {}", exe_path.display()),
		Err(e) => println!("failed to get current exe path: {e}"),
	};
	let mut state = simulation::Simulation::init_simulation(test_conf);
	match state {
		Err(err) => eprint!("{:?}", err),
		Ok(state) => state.run_simulation(),
	}
}
