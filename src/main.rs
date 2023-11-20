mod simulation;
mod world;
mod agent;

extern crate rand;

fn main() {
	println!("Main Running");

	let test_conf = simulation::SimConfig {
		world_width: 4,
		world_height: 4,
		agent_count: 20,
		seed: 32,
	};

	let mut state = simulation::Simulation::init_simulation(test_conf);
	state.run_simulation();
}



#[cfg(test)]
mod tests {
	use super::*;
	use std::rc::Rc;
	use std::cell::RefCell;

	#[test]
	fn create_and_cache_world () {
		
		let test_conf = simulation::SimConfig {
			world_width: 4,
			world_height: 4,
			agent_count: 3,
			seed: 32,
		};
	}
}