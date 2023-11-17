use world::World;
use agent::Agent;

pub struct SimConfig {
	pub(crate) world_width: u32,
	pub(crate) world_height: u32,
	pub(crate) agent_count: u32,
}

pub struct Simulation {
	world: World,
	agents: Vec<Agent>,
	config: SimConfig,
}

impl Simulation {
	pub fn init_simulation(config: SimConfig) -> Simulation {
		let mut world = World::init_world(&config);

		let mut agents: Vec<Agent> = (1..config.agent_count).map(|_| -> Agent {Agent::init_agent(world.sample_location())}).collect();

		let mut state = Simulation {
			world: world,
			agents: agents,
			config: config,
		};
		state
	}

	pub fn run_simulation(self: Self) {
		print!("{:?}", self.agents)
	}
}