use std::{cell::RefCell, default::Default, error::Error, path::Path, rc::Rc};

use agent::Agent;
use error;
use observer;
use world::World;
use policy::Policy;

use rand::{rngs::StdRng, thread_rng, RngCore, SeedableRng};

pub struct SimConfig<'a> {
	pub(crate) world_width: u32,
	pub(crate) world_height: u32,
	pub(crate) gather_location_count: u32,
	pub(crate) agent_count: u32,
	pub(crate) init_infections: u32,
	pub(crate) agent_speed: f64,
	pub(crate) seed: u64,
	pub(crate) sim_days: u64,
	pub(crate) house_size_mean: f64,
	pub(crate) house_size_max_deviation: f64,
	pub(crate) population_file: Box<&'a Path>,
}

impl<'a> Default for SimConfig<'a> {
	fn default() -> Self {
		SimConfig {
			world_width: 60,
			world_height: 60,
			gather_location_count: 0,
			agent_count: 50,
			agent_speed: 1.5,
			init_infections: 1,
			seed: 32,
			sim_days: 30,
			house_size_mean: 3.0,
			house_size_max_deviation: 2.0,
			population_file: Box::new(Path::new("data/test/pop.csv")),
		}
	}
}

pub struct Simulation<'a> {
	world: Rc<RefCell<World>>,
	agents: Vec<Rc<RefCell<Agent>>>,
	rng: StdRng,
	config: SimConfig<'a>,
	policy: Policy,
}

impl<'a> Simulation<'a> {
	pub fn init_simulation(config: SimConfig) -> Result<Simulation, Box<dyn Error>> {
		let mut master_rng = StdRng::seed_from_u64(config.seed);
		let world = Rc::new(RefCell::new(World::init_world(
			&config,
			StdRng::seed_from_u64(master_rng.next_u64()),
		)?));

		let mut agents = Agent::generate_agents(&config, &mut world.borrow_mut(), &mut master_rng)?;

		let mut state = Simulation {
			world: world,
			agents: agents,
			config: config,
			rng: master_rng,
			policy: Policy {},
		};
		Ok(state)
	}

	fn run_iteration(self: &mut Self) -> Result<(), Box<dyn Error>> {
		for agent in &mut self.agents {
			agent
				.borrow_mut()
				.update_move(&mut self.world.borrow_mut(), &self.policy, &mut self.rng);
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

		let agent_states = observer::count_agent_states(&self.agents);
		print!("{}, {}, {}\n", agent_states.0, agent_states.1, agent_states.2);
		Ok(())
	}

	pub fn run_simulation(mut self: Self) -> Result<Self, Box<dyn Error>> {
		for _i in 0..self.config.sim_days {
			self.run_iteration()?;
		}
		Ok(self)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use more_asserts;
	use std::any::Any;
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
			..SimConfig::default()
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
			..SimConfig::default()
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
			world_width: 3,
			world_height: 3,
			agent_count: 2000,
			..SimConfig::default()
		};
		let mut state = Simulation::init_simulation(test_conf);
		match state {
			Err(err) => {
				// Ideally I would cast to error::ModelSpecError, but I'm not going to
				// spend all afternoon figuring out why it isn't working just for a test.
				assert_eq!(
					format!("{:?}", err),
					String::from(r#"ModelSpecError { source: "could not find space for houses" }"#)
				);
			}
			_ => assert!(false),
		}
	}

	#[test]
	fn everyone_stays_home() {
		let test_conf = SimConfig {
			world_width: 20,
			world_height: 20,
			agent_count: 500,
			sim_days: 150,
			population_file: Box::new(Path::new("data/test/pop_stay_home.csv")),
			..SimConfig::default()
		};
		let mut state = Simulation::init_simulation(test_conf);
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::count_agent_states(&state.agents);
		more_asserts::assert_gt!(agent_states.0, 480);
	}

	#[test]
	fn infect_everyone() {
		let test_conf = SimConfig {
			world_width: 20,
			world_height: 20,
			agent_count: 500,
			sim_days: 150,
			population_file: Box::new(Path::new("data/test/pop.csv")),
			..SimConfig::default()
		};
		let mut state = Simulation::init_simulation(test_conf);
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::count_agent_states(&state.agents);
		more_asserts::assert_gt!(agent_states.2, 480);
	}

	#[test]
	fn infect_half_huge_house() {
		let test_conf = SimConfig {
			world_width: 20,
			world_height: 20,
			agent_count: 500,
			sim_days: 150,
			house_size_mean: 250.0,
			house_size_max_deviation: 2.0,
			population_file: Box::new(Path::new("data/test/pop_stay_home.csv")),
			..SimConfig::default()
		};
		let mut state = Simulation::init_simulation(test_conf);
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::count_agent_states(&state.agents);
		assert!(agent_states.0 > 240 && agent_states.0 < 260);
	}
}
