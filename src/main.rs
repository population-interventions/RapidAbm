mod agent;
mod dist;
mod error;
mod fancy_output;
mod infection;
mod input;
mod observer;
mod policy;
mod protection;
mod family;
mod simulation;
mod world;

use std::env;
use std::path::Path;
extern crate csv;
extern crate gif;
extern crate more_asserts;
extern crate rand;
extern crate rand_distr;
extern crate serde;

pub const MAX_AGE: i32 = 110;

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
		gather_location_count: 150,
		init_infections: 1,
		seed: 32,
		sim_days: 200,
		house_size_mean: 3.0,
		house_size_max_deviation: 2.0,
		population_file: Box::new(Path::new("data/test/pop.csv")),
		output_gif: true,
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
