mod agent;
mod contact_trace;
mod cov_matrix;
mod dist;
mod draw_reader;
mod error;
mod family;
mod fancy_output;
mod infection;
mod input;
mod observer;
mod param_readers;
mod policy;
mod profile;
mod protection;
mod simulation;
mod util;
mod vaccine;
mod world;

use std::env;
use std::time::Instant;
extern crate ahash;
extern crate chrono;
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

pub const MAX_AGE: f64 = 100.0;
pub const MAKE_CONTACT_MATRIX: bool = false;

fn run_model(
	model_spec: &String,
	model_spec_path: &String,
	index: &Option<u64>,
	param_draw: &Option<u64>,
	sim_draw: &Option<u64>,
	output_dir: &String,
) {
	println!("Start");
	let init_start = Instant::now();

	match env::current_exe() {
		Ok(exe_path) => println!("Path of this executable is: {}", exe_path.display()),
		Err(e) => println!("failed to get current exe path: {e}"),
	};
	println!(
		"Running {}, index {:?}, param draw {:?}, sim draw {:?}, output {:?}",
		model_spec, index, param_draw, sim_draw, output_dir
	);

	let (config, param_rng, sim_rng) = input::read_model_spec(&model_spec, &model_spec_path, &index, &param_draw, &sim_draw, &output_dir)
		.expect("Error reading model spec");
	let state = simulation::Simulation::init_simulation(config, param_rng, sim_rng);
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
	let args: Vec<String> = env::args().collect();
	let model_spec = if args.len() > 1 {
		String::from(&args[1])
	} else {
		String::from("tiny_x")
	};
	let model_index: Option<u64> = if args.len() > 2 { args[2].trim().parse::<u64>().ok() } else { None };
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
	let init_draw = if args.len() > 5 {
		args[5].trim().parse::<u64>().ok()
	} else {
		model_index.clone()
	};
	let sim_draw = if args.len() > 6 {
		args[6].trim().parse::<u64>().ok()
	} else {
		init_draw.clone()
	};

	#[cfg(feature = "_profile_broken")]
	{
		// cargo run --release --features benchmark -- small_flu
		use chrono::Local;
		use pprof::ProfilerGuard;
		let guard = ProfilerGuard::new(50_000).unwrap();
		run_model(&model_spec, &model_spec_path, &model_index, &output_dir);
		match guard.report().build() {
			Ok(report) => {
				println!("Building flamegraph");
				let mut options = pprof::flamegraph::Options::default();
				let now = Local::now();
				let formatted_time = now.format("%Y-%m-%dT%H:%M:%S").to_string();
				options.title = format!("Flamegraph {} {}", &model_spec, &formatted_time);
				options.image_width = Some(1900);
				let _ = std::fs::create_dir("../flamegraph");
				let file = std::fs::File::create(format!("../flamegraph/{}-{}.svg", &model_spec, &formatted_time)).unwrap();
				report.flamegraph_with_options(file, &mut options).unwrap();
			}
			Err(e) => {
				println!("Error generating flamegraph: {:?}", e);
			}
		}
	}
	#[cfg(not(feature = "_profile_broken"))]
	{
		run_model(&model_spec, &model_spec_path, &model_index, &init_draw, &sim_draw, &output_dir);
	}
}
