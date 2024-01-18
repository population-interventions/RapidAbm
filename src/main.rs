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
extern crate csv;
extern crate gif;
extern crate more_asserts;
extern crate rand;
extern crate rand_distr;
extern crate serde;
extern crate serde_json;
extern crate structmap;
extern crate structmap_derive;

pub const MAX_AGE: i32 = 110;
pub const MAX_DIMENSION: u32 = 1_500;
pub const MAX_HOUSEHOLDS: u32 = 3_000_000;

fn main() {
	//env::set_var("RUST_BACKTRACE", "1");

	match env::current_exe() {
		Ok(exe_path) => println!("Path of this executable is: {}", exe_path.display()),
		Err(e) => println!("failed to get current exe path: {e}"),
	};

	//let config = input::read_model_spec(String::from("test_conf")).expect("Error reading model spec");
	let config = input::read_model_spec(String::from("big_conf")).expect("Error reading model spec");
	let state = simulation::Simulation::init_simulation(config);
	match state {
		Err(err) => eprint!("{:?}", err),
		Ok(state) => {
			let _ = state.run_simulation();
			()
		}
	}
}
