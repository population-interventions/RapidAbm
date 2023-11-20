use agent::Agent;
use std::cell::RefCell;
use std::rc::Rc;
use world::World;

use rand::{rngs::StdRng, thread_rng, RngCore, SeedableRng};

#[derive(Debug, Clone)]
pub struct MyError;

pub struct SimConfig {
	pub(crate) world_width: u32,
	pub(crate) world_height: u32,
	pub(crate) agent_count: u32,
	pub(crate) seed: u64,
}

pub struct Simulation {
	world: Rc<RefCell<World>>,
	agents: Vec<Rc<RefCell<Agent>>>,
	rng: StdRng,
	config: SimConfig,
}

// TODO - Implement finding agents on the same space, and then implement making them sick and printing the result

impl Simulation {
	pub fn init_simulation(config: SimConfig) -> Simulation {
		let mut master_rng = StdRng::seed_from_u64(config.seed);
		let world = Rc::new(RefCell::new(World::init_world(
			&config,
			StdRng::seed_from_u64(master_rng.next_u64()),
		)));

		let mut agents: Vec<Rc<RefCell<Agent>>> = (0..config.agent_count)
			.map(|i| -> Rc<RefCell<Agent>> {
				Rc::new(RefCell::new(Agent::init_agent(&mut world.borrow_mut(), i)))
			})
			.collect();

		let mut state = Simulation {
			world: world,
			agents: agents,
			config: config,
			rng: master_rng,
		};
		state
	}

	pub fn run_simulation(mut self: Self) {
		//print!("{:?}", self.agents);
		for agent in &mut self.agents {
			agent.borrow_mut().do_move(&mut self.world.borrow_mut());
		}
		self.world.borrow_mut().cache_agent_positions(&self.agents);
		//print!("{:?}", self.agents)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::cell::RefCell;
	use std::collections::HashSet;
	use std::rc::Rc;
	use world;

	#[test]
	fn other_agents_at_location() {
		let test_conf = SimConfig {
			world_width: 4,
			world_height: 7,
			agent_count: 2000,
			seed: thread_rng().next_u64(),
		};
		let mut state = Simulation::init_simulation(test_conf);
		state
			.world
			.borrow_mut()
			.cache_agent_positions(&state.agents);
		
		let test_agent = state.agents[0].borrow();
		let others_here = state
			.world
			.borrow_mut()
			.get_other_agents_at_location(&test_agent.location, test_agent.agent_id)
			.unwrap();

		let mut other_agents_set: HashSet<u32> = HashSet::new();
		for other in others_here.iter() {
			other_agents_set.insert(other.borrow().agent_id);
		}

		let test_agent_grid = world::IntLocation::from(&test_agent.location);
		for agent in state.agents.iter() {
			let other_agent_grid = world::IntLocation::from(&agent.borrow().location);
			if test_agent_grid == other_agent_grid {
				assert!(
					agent.borrow().agent_id == test_agent.agent_id || other_agents_set.contains(&agent.borrow().agent_id)
				);
			} else {
				assert!(!other_agents_set.contains(&agent.borrow().agent_id));
			}
		}
	}
}
