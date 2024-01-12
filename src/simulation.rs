use error;
use rand::{rngs::StdRng, thread_rng, RngCore, SeedableRng};
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, default::Default, error::Error, path::PathBuf, rc::Rc};

use agent::Agent;
use family::Family;
use fancy_output::Gif;
use infection::InfectionGenerator;
use observer::Observer;
use policy::Policy;
use world::World;

use input::{self, SimParameters};
use observer;

#[derive(PartialEq, Debug, Clone, Deserialize)]
pub enum FamilyGenerator {
	Normal,
	Huge,
}

#[derive(Debug)]
pub struct SimConfig {
	pub(crate) world_width: u32,
	pub(crate) world_height: u32,
	pub(crate) gather_location_count: u32,
	pub(crate) work_location_count: u32,
	pub(crate) essential_location_count: u32,
	pub(crate) school_location_count: u32,
	pub(crate) family_generator: FamilyGenerator,
	pub(crate) agent_count: u32,
	pub(crate) init_infections: u32,
	pub(crate) agent_speed: f64,
	pub(crate) work_radius: f64,
	pub(crate) seed: u64,
	pub(crate) sim_days: u32,
	pub(crate) parameter_file: Box<PathBuf>,
	pub(crate) population_file: Box<PathBuf>,
	pub(crate) workplace_matrix_file: Box<PathBuf>,
	pub(crate) output_file: Option<Box<PathBuf>>,
	pub(crate) output_gif: bool,
	pub(crate) vaccine_period: f64, // Temporary, how many days it takes to vaccinate everyone.
}

impl Default for SimConfig {
	fn default() -> Self {
		SimConfig {
			world_width: 60,
			world_height: 60,
			gather_location_count: 0,
			work_location_count: 0,
			essential_location_count: 0,
			school_location_count: 0,
			family_generator: FamilyGenerator::Normal,
			agent_count: 50,
			agent_speed: 1.5,
			work_radius: 15.0,
			init_infections: 1,
			seed: 32,
			sim_days: 30,
			parameter_file: Box::new(PathBuf::from("data/test/parameters.csv")),
			population_file: Box::new(PathBuf::from("data/test/pop.csv")),
			workplace_matrix_file: Box::new(PathBuf::from("data/test/workplace_matrix.csv")),
			output_file: None,
			output_gif: false,
			vaccine_period: 100.0,
		}
	}
}

pub struct Simulation {
	world: Rc<RefCell<World>>,
	observer: Observer,
	agents: Vec<Rc<RefCell<Agent>>>,
	rng: StdRng,
	config: SimConfig,
	parameters: SimParameters,
	infection_generator: InfectionGenerator,
	policy: Policy,
	out_gif: Option<Gif>,
}

impl Simulation {
	pub fn init_simulation(config: SimConfig) -> Result<Simulation, Box<dyn Error>> {
		let mut master_rng = StdRng::seed_from_u64(config.seed);
		let parameters = input::read_parameters_table(&config, &mut master_rng)?;
		//print!("{:?}\n", parameters);

		let world = Rc::new(RefCell::new(World::init_world(
			&config,
			StdRng::seed_from_u64(master_rng.next_u64()),
		)?));
		let mut infection_generator =
			InfectionGenerator::new(&config, &parameters, StdRng::seed_from_u64(master_rng.next_u64()))?;

		let (mut agents, agents_ordered) = Agent::generate_agents(
			&config,
			&mut world.borrow_mut(),
			&mut infection_generator,
			match config.family_generator {
				FamilyGenerator::Normal => &Family::get_random_family,
				FamilyGenerator::Huge => &Family::get_huge_family,
			},
			&mut master_rng,
		)?;
		world.borrow_mut().set_agents_ordered(agents_ordered);

		let opt_out_gif = if config.output_gif {
			let mut out_gif = Gif::new(
				String::from("output/output.gif"),
				world.borrow().width as u16,
				world.borrow().height as u16,
			);
			out_gif.add_frame(&agents);
			Some(out_gif)
		} else {
			None
		};

		let mut state = Simulation {
			world: world,
			observer: Observer::new(&agents),
			agents: agents,
			config: config,
			parameters: parameters,
			infection_generator: infection_generator,
			rng: master_rng,
			policy: Policy {},
			out_gif: opt_out_gif,
		};
		Ok(state)
	}

	fn run_iteration(self: &mut Self, day: u32) -> Result<(), Box<dyn Error>> {
		let mut world = self.world.borrow_mut();
		for agent in &mut self.agents {
			let mut agent_mut = agent.borrow_mut();
			agent_mut.update_move(&mut world, &self.policy, &mut self.rng);
			agent_mut.update_vaccine(&day);
			agent_mut.progress_infection(&mut world, &mut self.observer, &mut self.rng);
		}

		for agent in &mut self.agents {
			agent.borrow_mut().recieve_infections(
				&mut world,
				&mut self.infection_generator,
				Some(&mut self.observer),
				day,
				&mut self.rng,
			);
		}

		if let Some(gif) = &mut self.out_gif {
			gif.add_frame(&self.agents);
		}

		//for agent in &mut self.agents {
		//	agent
		//		.borrow_mut()
		//		.move_home(&mut world, &self.policy, &mut self.rng);
		//}
		//for agent in &mut self.agents {
		//	agent
		//		.borrow_mut()
		//		.recieve_infections(&mut world, day, &mut self.rng);
		//}

		if let Some(gif) = &mut self.out_gif {
			gif.add_frame(&self.agents);
		}
		self.observer.update(day, &self.agents);
		let observer_status = self.observer.get_current_status();
		print!(
			"{}, {}, {}\n",
			observer_status.cur_healthy, observer_status.cur_infected, observer_status.cur_recovered
		);
		Ok(())
	}

	pub fn run_simulation(mut self: Self) -> Result<Self, Box<dyn Error>> {
		for day in 0..self.config.sim_days {
			self.run_iteration(day)?;
		}
		self.observer.write_output(&self.config)?;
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
			population_file: Box::new(PathBuf::from("data/test/pop_stay_home.csv")),
			..SimConfig::default()
		};
		let mut state = Simulation::init_simulation(test_conf);
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::get_current_agent_states(&state.agents);
		more_asserts::assert_gt!(agent_states.healthy, 480);
	}

	#[test]
	fn infect_everyone() {
		let test_conf = SimConfig {
			world_width: 18,
			world_height: 18,
			agent_count: 500,
			work_radius: 100.0,
			gather_location_count: 10,
			work_location_count: 10,
			essential_location_count: 10,
			school_location_count: 10,
			init_infections: 10,
			sim_days: 150,
			population_file: Box::new(PathBuf::from("data/test/pop.csv")),
			vaccine_period: 1000000000.0,
			..SimConfig::default()
		};
		let mut state = Simulation::init_simulation(test_conf);
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::get_current_agent_states(&state.agents);
		more_asserts::assert_lt!(agent_states.healthy, 20);
		more_asserts::assert_gt!(agent_states.infected, 300);
	}

	#[test]
	fn vaccinate_everyone() {
		let test_conf = SimConfig {
			world_width: 18,
			world_height: 18,
			agent_count: 500,
			work_radius: 100.0,
			gather_location_count: 10,
			work_location_count: 10,
			essential_location_count: 10,
			school_location_count: 10,
			init_infections: 10,
			sim_days: 150,
			population_file: Box::new(PathBuf::from("data/test/pop.csv")),
			vaccine_period: 1.0,
			..SimConfig::default()
		};
		let mut state = Simulation::init_simulation(test_conf);
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::get_current_agent_states(&state.agents);
		more_asserts::assert_lt!(agent_states.healthy, 20);
		more_asserts::assert_lt!(agent_states.infected, 300);
	}

	#[test]
	fn infect_half_huge_house() {
		let test_conf = SimConfig {
			world_width: 200,
			world_height: 200,
			agent_count: 500,
			family_generator: FamilyGenerator::Huge,
			sim_days: 150,
			population_file: Box::new(PathBuf::from("data/test/pop_stay_home.csv")),
			..SimConfig::default()
		};
		let mut state = Simulation::init_simulation(test_conf);
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::get_current_agent_states(&state.agents);
		assert!(agent_states.healthy > 240 && agent_states.healthy < 260);
	}
}
