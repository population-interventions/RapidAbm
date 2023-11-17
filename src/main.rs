mod simulation;
mod world;

fn main() {
	println!("Hello, world!");
	simulation::hello_simulation();

	let test_conf = simulation::SimConfig {
		world_width: 20,
		world_height: 20,
		agent_count: 100,
	};

	simulation::run_simulation(test_conf);
}
