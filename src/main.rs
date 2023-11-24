mod agent;
mod dist;
mod error;
mod infection;
mod input;
mod observer;
mod policy;
mod simulation;
mod world;
mod protection;

use std::env;
use std::path::Path;
extern crate csv;
extern crate more_asserts;
extern crate rand;
extern crate rand_distr;
extern crate serde;

fn main() {
	match env::current_exe() {
		Ok(exe_path) => println!("Path of this executable is: {}", exe_path.display()),
		Err(e) => println!("failed to get current exe path: {e}"),
	};

	let test_conf = simulation::SimConfig {
		world_width: 80,
		world_height: 80,
		agent_count: 5000,
		agent_speed: 1.5,
		gather_location_count: 500,
		init_infections: 1,
		seed: 32,
		sim_days: 150,
		house_size_mean: 3.0,
		house_size_max_deviation: 2.0,
		population_file: Box::new(Path::new("data/test/pop.csv")),
	};

	let mut state = simulation::Simulation::init_simulation(test_conf);
	match state {
		Err(err) => eprint!("{:?}", err),
		Ok(state) => {
			let _ = state.run_simulation();
			()
		}
	}
}
