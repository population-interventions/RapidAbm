mod agent;
mod dist;
mod error;
mod family;
mod fancy_output;
mod infection;
mod input;
mod observer;
mod policy;
mod protection;
mod simulation;
mod vaccine;
mod world;

use std::env;
use std::path::Path;
extern crate csv;
extern crate gif;
extern crate more_asserts;
extern crate rand;
extern crate rand_distr;
extern crate serde;
extern crate structmap;
extern crate structmap_derive;

pub const MAX_AGE: i32 = 110;

fn main() {
	//env::set_var("RUST_BACKTRACE", "1");

	match env::current_exe() {
		Ok(exe_path) => println!("Path of this executable is: {}", exe_path.display()),
		Err(e) => println!("failed to get current exe path: {e}"),
	};

	let test_conf = simulation::SimConfig {
		world_width: 150,
		world_height: 150,
		family_generator: family::FamilyGenerator::Normal,
		agent_count: 20_000,
		agent_speed: 10.5,
		work_radius: 15.0,
		gather_location_count: 50,
		work_location_count: 50,
		essential_location_count: 50,
		school_location_count: 50,
		init_infections: 2_000,
		seed: 32,
		sim_days: 60,
		parameter_file: Box::new(Path::new("data/test/parameters.csv")),
		population_file: Box::new(Path::new("data/test/pop.csv")),
		workplace_matrix_file: Box::new(Path::new("data/test/workplace_matrix.csv")),
		output_file: Some(Box::new(Path::new("output/daily_output.csv"))),
		output_gif: false,
		vaccine_period: 100.0,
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
