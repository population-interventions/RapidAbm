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
mod util;
mod vaccine;
mod world;

use std::env;
use std::time::Instant;
extern crate ahash;
extern crate csv;
extern crate gif;
extern crate more_asserts;
extern crate rand;
extern crate rand_distr;
extern crate serde;
extern crate serde_json;
extern crate structmap;
extern crate structmap_derive;

pub const MAX_AGE: f64 = 105.0;

fn main() {
	let args: Vec<String> = env::args().collect();
	dbg!(args);

	//env::set_var("RUST_BACKTRACE", "1");

	match env::current_exe() {
		Ok(exe_path) => println!("Path of this executable is: {}", exe_path.display()),
		Err(e) => println!("failed to get current exe path: {e}"),
	};
	let init_start = Instant::now();

	//let config = input::read_model_spec(String::from("test_conf")).expect("Error reading model spec");
	let config = input::read_model_spec(String::from("big_real_conf")).expect("Error reading model spec");
	let state = simulation::Simulation::init_simulation(config);
	let init_elapsed = init_start.elapsed();

	let sim_start = Instant::now();
	match state {
		Err(err) => eprint!("{:?}", err),
		Ok(state) => {
			let _ = state.run_simulation();
			()
		}
	}
	let sim_elapsed = sim_start.elapsed();

	println!("Init: {} ms", (init_elapsed.as_secs() * 1_000) + (init_elapsed.subsec_nanos() / 1_000_000) as u64);
	println!("Run: {} ms", (sim_elapsed.as_secs() * 1_000) + (sim_elapsed.subsec_nanos() / 1_000_000) as u64);
}
