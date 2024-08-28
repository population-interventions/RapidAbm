mod agent;
mod cov_matrix;
mod dist;
mod draw_reader;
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
extern crate nalgebra;
extern crate ndarray;
extern crate rand;
extern crate rand_distr;
extern crate serde;
extern crate serde_json;
extern crate statrs;
extern crate structmap;
extern crate structmap_derive;

#[cfg(not(target_os = "windows"))]
extern crate pprof;
#[cfg(not(target_os = "windows"))]
use pprof::{ProfilerGuard, protos::Message};

pub const MAX_AGE: f64 = 100.0;
pub const MAKE_CONTACT_MATRIX: bool = false;

fn run_model() {
	let args: Vec<String> = env::args().collect();
	println!("Start");

	match env::current_exe() {
		Ok(exe_path) => println!("Path of this executable is: {}", exe_path.display()),
		Err(e) => println!("failed to get current exe path: {e}"),
	};

	let init_start = Instant::now();
	let model_spec = if args.len() > 1 {
		String::from(&args[1])
	} else {
		String::from("default_conf")
	};
	let draw_index: Option<u64> = if args.len() > 2 { args[2].trim().parse::<u64>().ok() } else { None };
	let output_dir = if args.len() > 3 {
		String::from(&args[3])
	} else {
		format!("output/{}", model_spec)
	};
	let model_spec_path = if args.len() > 4 {
		String::from(&args[4])
	} else {
		String::from("model_specs")
	};

	println!("Running {} draw index {:?}, output {:?}", model_spec, draw_index, output_dir);

	let (config, master_rng) =
		input::read_model_spec(model_spec, model_spec_path, draw_index, &output_dir).expect("Error reading model spec");
	let state = simulation::Simulation::init_simulation(config, master_rng);
	let init_elapsed = init_start.elapsed();

	let sim_start = Instant::now();
	match state {
		Err(err) => eprint!("{:?}", err),
		Ok(state) => {
			let result = state.run_simulation();
			if let Err(err) = result {
				eprint!("{:?}", err);
			}
			()
		}
	}
	let sim_elapsed = sim_start.elapsed();

	println!(
		"Init: {} ms",
		(init_elapsed.as_secs() * 1_000) + (init_elapsed.subsec_nanos() / 1_000_000) as u64
	);
	println!(
		"Run: {} ms",
		(sim_elapsed.as_secs() * 1_000) + (sim_elapsed.subsec_nanos() / 1_000_000) as u64
	);
}

fn main() {
	#[cfg(feature = "benchmark")]
	{
		let guard = ProfilerGuard::new(100).unwrap();
		run_model();
		if let Ok(report) = guard.report().build() {
			let flamegraph_file = std::fs::File::create("flamegraph.svg").unwrap();
			report.flamegraph(flamegraph_file).unwrap();
		}
	}
	#[cfg(not(feature = "benchmark"))]
	{
		run_model();
	}
}
