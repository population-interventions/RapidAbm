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
extern crate more_asserts;

fn main() {
	match env::current_exe() {
		Ok(exe_path) => println!("Path of this executable is: {}", exe_path.display()),
		Err(e) => println!("failed to get current exe path: {e}"),
	};

	let test_conf = simulation::SimConfig {
		world_width: 20,
		world_height: 20,
		agent_count: 500,
		agent_speed: 1.5,
		init_infections: 1,
		seed: 32,
		sim_days: 150,
		house_size_mean: 3.0,
		house_size_max_deviation: 2.0,
		population_file: Box::new(Path::new("data/test/pop_stay_home.csv")),
	};

	let mut state = simulation::Simulation::init_simulation(test_conf);
	match state {
		Err(err) => eprint!("{:?}", err),
		Ok(state) => {let _ = state.run_simulation(); ()},
	}
}
