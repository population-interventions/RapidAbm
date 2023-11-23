use std::{cell::RefCell, error::Error, path::Path, rc::Rc};

use agent::Agent;
use error;
use observer;
use world::World;

use rand::{rngs::StdRng, thread_rng, RngCore, SeedableRng};

pub struct SimConfig<'a> {
	pub(crate) world_width: u32,
	pub(crate) world_height: u32,
	pub(crate) agent_count: u32,
	pub(crate) init_infections: u32,
	pub(crate) agent_speed: f64,
	pub(crate) seed: u64,
	pub(crate) sim_days: u64,
	pub(crate) population_file: Box<&'a Path>,
}

pub struct Simulation<'a> {
	world: Rc<RefCell<World>>,
	agents: Vec<Rc<RefCell<Agent>>>,
	rng: StdRng,
	config: SimConfig<'a>,
}

// TODO - Implement finding agents on the same space, and then implement making them sick and printing the result

impl<'a> Simulation<'a> {
	pub fn init_simulation(config: SimConfig) -> Result<Simulation, Box<dyn Error>> {
		let mut master_rng = StdRng::seed_from_u64(config.seed);
		let world = Rc::new(RefCell::new(World::init_world(
			&config,
			StdRng::seed_from_u64(master_rng.next_u64()),
		)));

		let mut agents = Agent::generate_agents(&config, &mut world.borrow_mut(), &mut master_rng)?;

		let mut state = Simulation {
			world: world,
			agents: agents,
			config: config,
			rng: master_rng,
		};
		Ok(state)
	}

	fn run_iteration(self: &mut Self) {
		for agent in &mut self.agents {
			agent.borrow_mut().do_move(&mut self.world.borrow_mut());
		}

		for agent in &mut self.agents {
			agent.borrow_mut().progress_infection();
		}

		self.world.borrow_mut().cache_agent_positions(&self.agents);
		for agent in &mut self.agents {
			agent
				.borrow_mut()
				.recieve_infections(&self.world.borrow(), &mut self.rng);
		}

		observer::count_agent_states(&self.agents);
	}

	pub fn run_simulation(mut self: Self) {
		for i in 0..self.config.sim_days {
			self.run_iteration();
		}
		//print!("{:?}", self.agents);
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
			world_width: 400,
			world_height: 400,
			agent_count: 2000,
			init_infections: 4,
			agent_speed: 4.0,
			sim_days: 1,
			seed: thread_rng().next_u64(),
			population_file: Box::new(Path::new("data/trial/pop.csv")),
		};
		let mut state = Simulation::init_simulation(test_conf).unwrap();
		state.world.borrow_mut().cache_agent_positions(&state.agents);

		let test_agent = state.agents[0].borrow();
		let others_here = state
			.world
			.borrow_mut()
			.get_other_agents_at_location(&test_agent.location, test_agent.agent_id)
			.unwrap();

		let mut other_agents_set: HashSet<u32> = HashSet::new();
		for other in others_here.iter() {
			assert!(other.borrow().agent_id != test_agent.agent_id);
			other_agents_set.insert(other.borrow().agent_id);
		}

		let test_agent_grid = world::Patch::from(&test_agent.location);
		for agent in state.agents.iter() {
			let other_agent_grid = world::Patch::from(&agent.borrow().location);
			if test_agent_grid == other_agent_grid {
				assert!(
					agent.borrow().agent_id == test_agent.agent_id
						|| other_agents_set.contains(&agent.borrow().agent_id)
				);
			} else {
				assert!(!other_agents_set.contains(&agent.borrow().agent_id));
			}
		}
	}

	#[test]
	fn all_agents_at_location() {
		let test_conf = SimConfig {
			world_width: 400,
			world_height: 400,
			agent_count: 2000,
			init_infections: 4,
			agent_speed: 4.0,
			sim_days: 1,
			seed: thread_rng().next_u64(),
			population_file: Box::new(Path::new("data/trial/pop.csv")),
		};
		let mut state = Simulation::init_simulation(test_conf).unwrap();
		state.world.borrow_mut().cache_agent_positions(&state.agents);

		let test_agent = state.agents[0].borrow();
		let others_here = state
			.world
			.borrow_mut()
			.get_agents_at_location(&test_agent.location, test_agent.agent_id)
			.unwrap()
			.to_owned();

		let mut other_agents_set: HashSet<u32> = HashSet::new();
		for other in others_here.iter() {
			other_agents_set.insert(other.borrow().agent_id);
		}

		let test_agent_grid = world::Patch::from(&test_agent.location);
		for agent in state.agents.iter() {
			let other_agent_grid = world::Patch::from(&agent.borrow().location);
			if test_agent_grid == other_agent_grid {
				assert!(other_agents_set.contains(&agent.borrow().agent_id));
			} else {
				assert!(!other_agents_set.contains(&agent.borrow().agent_id));
			}
		}
	}

	#[test]
	fn not_enough_housing_space() {
		let test_conf = SimConfig {
			world_width: 4,
			world_height: 7,
			agent_count: 2000,
			init_infections: 4,
			agent_speed: 4.0,
			sim_days: 1,
			seed: thread_rng().next_u64(),
			population_file: Box::new(Path::new("data/trial/pop.csv")),
		};
		let mut state = Simulation::init_simulation(test_conf);
		match state {
			Err(err) => {
				let err = err.as_ref().downcast_ref::<error::ModelSpecError>();
				match err {
					Some(err) => {
						assert!(
							err.source == String::from("could not find space for houses"),
							"Error: {}",
							err.source
						);
					}
					_ => assert!(false),
				}
			}
			_ => assert!(false),
		}
	}
}
