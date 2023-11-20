use world::World;
use agent::Agent;
use rand::Rng;
use std::rc::Rc;
use std::cell::RefCell;

use std::error::Error;

#[derive(Debug, Clone)]
pub struct MyError;

pub struct SimConfig {
	pub(crate) world_width: u32,
	pub(crate) world_height: u32,
	pub(crate) agent_count: u32,
	pub(crate) seed: i64,
}

pub struct Simulation {
	world: Rc<RefCell<World>>,
	agents: Vec<Rc<RefCell<Agent>>>,
	rng: rand::rngs::ThreadRng,
	config: SimConfig,
}

// TODO - Implement finding agents on the same space, and then implement making them sick and printing the result

impl Simulation {
	pub fn init_simulation(config: SimConfig) -> Simulation {
		let world = Rc::new(RefCell::new(World::init_world(&config)));

		let mut agents: Vec<Rc<RefCell<Agent>>> = (0..config.agent_count).map(
			|i| -> Rc<RefCell<Agent>> {Rc::new(RefCell::new(Agent::init_agent(world.clone(), i)))}).collect();

		let mut state = Simulation {
			world: world,
			agents: agents,
			config: config,
			rng: rand::thread_rng(),
		};
		state
	}

	pub fn run_simulation(mut self: Self) {
		
		//print!("{:?}", self.agents);
		for agent in &mut self.agents {
			agent.borrow_mut().do_move();
		}
		self.world.borrow_mut().cache_agent_positions(&self.agents);
		//print!("{:?}", self.agents)
	}
}