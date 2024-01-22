use rand::{rngs::StdRng, seq::SliceRandom, RngCore, SeedableRng};
use serde::Deserialize;
use std::{cell::RefCell, default::Default, error::Error, path::PathBuf, rc::Rc};
use structmap::FromMap;
use structmap_derive::FromMap;

use agent::Agent;
use family::Family;
use fancy_output::Gif;
use infection::InfectionSelector;
use observer::Observer;
use policy::Policy;
use vaccine::VaccineRollout;
use world::World;

use dist;
use input;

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
	pub(crate) init_stage: u32,
	pub(crate) agent_speed: f64,
	pub(crate) work_radius: f64,
	pub(crate) infectivity_mult: f64,
	pub(crate) daily_trace_limit: f64,
	pub(crate) daily_trace_limit_std: f64,
	pub(crate) seed: u64,
	pub(crate) sim_days: u32,
	pub(crate) hosp_admit_time_prop: f64,
	pub(crate) asymptomatic_track_mult: f64,
	pub(crate) notice_chance: f64,
	pub(crate) asymptomatic_notice_mult: f64,
	pub(crate) notice_time_prop: f64,
	pub(crate) track_from_notice_chance: f64,
	pub(crate) track_attempts: u32,
	pub(crate) track_chance: f64,
	pub(crate) hosp_duration: u32,
	pub(crate) default_disease_id: Option<u32>,
	pub(crate) disease_files: Vec<Box<PathBuf>>,
	pub(crate) post_disease_prot: Vec<Box<PathBuf>>,
	pub(crate) disease_percentile: Option<f64>,
	pub(crate) vaccine_prot: Vec<Box<PathBuf>>,
	pub(crate) vaccine_percentile: Option<f64>,
	pub(crate) vaccine_schedule: Box<PathBuf>,
	pub(crate) population_file: Box<PathBuf>,
	pub(crate) parameter_file: Box<PathBuf>,
	pub(crate) param_percentile: Option<f64>,
	pub(crate) policy_file: Box<PathBuf>,
	pub(crate) workplace_matrix_file: Box<PathBuf>,
	pub(crate) output_file: Option<Box<PathBuf>>,
	pub(crate) output_gif: bool,
}

#[derive(FromMap, Debug, Deserialize, Clone)]
pub struct SimParameters {
	pub(crate) isolation_effect: f64,
	pub(crate) bad_mask_effect: f64,
	pub(crate) good_mask_effect: f64,
}

impl SimParameters {
	pub fn has_default(self: &Self) -> bool {
		self.isolation_effect == -100.0 ||
		self.bad_mask_effect == -100.0 ||
		self.good_mask_effect == -100.0
	}
}

impl Default for SimParameters {
	fn default() -> Self {
		SimParameters {
			isolation_effect: -100.0,
			bad_mask_effect: -100.0,
			good_mask_effect: -100.0,
		}
	}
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
			init_stage: 0,
			infectivity_mult: 0.5,
			daily_trace_limit: 50.0,
			daily_trace_limit_std: 3.0,
			seed: 32,
			sim_days: 30,
			hosp_admit_time_prop: 0.8,
			asymptomatic_track_mult: 0.5,
			notice_chance: 0.2,
			asymptomatic_notice_mult: 0.5,
			notice_time_prop: 0.4,
			track_from_notice_chance: 0.5,
			track_attempts: 3,
			track_chance: 0.8,
			hosp_duration: 10,
			default_disease_id: Some(0),
			disease_files: vec![Box::new(PathBuf::from("data/test/disease_parameters.csv"))],
			post_disease_prot: vec![Box::new(PathBuf::from("data/test/post_infection_immunity.csv"))],
			disease_percentile: None,
			vaccine_prot: vec![Box::new(PathBuf::from("data/test/base_vaccine.csv"))],
			vaccine_percentile: None,
			vaccine_schedule: Box::new(PathBuf::from("data/test/vaccine_schedule.csv")),
			population_file: Box::new(PathBuf::from("data/test/pop.csv")),
			parameter_file: Box::new(PathBuf::from("data/test/sim_parameters.csv")),
			param_percentile: None,
			policy_file: Box::new(PathBuf::from("data/test/policy.csv")),
			workplace_matrix_file: Box::new(PathBuf::from("data/test/workplace_matrix.csv")),
			output_file: None,
			output_gif: false,
		}
	}
}

pub struct Simulation {
	world: Rc<RefCell<World>>,
	observer: Observer,
	agents: Vec<Rc<RefCell<Agent>>>,
	rng: StdRng,
	config: SimConfig,
	infection_selector: InfectionSelector,
	policy: Policy,
	out_gif: Option<Gif>,
}

impl Simulation {
	pub fn init_simulation(config: SimConfig) -> Result<Simulation, Box<dyn Error>> {
		let mut master_rng = StdRng::seed_from_u64(config.seed);
		let world_rng = StdRng::seed_from_u64(master_rng.next_u64());
		let infection_rng = StdRng::seed_from_u64(master_rng.next_u64());
		let vaccine_rng = StdRng::seed_from_u64(master_rng.next_u64());
		let policy_rng = StdRng::seed_from_u64(master_rng.next_u64());
		let mut parameter_rng = StdRng::seed_from_u64(master_rng.next_u64());
		//print!("{:?}\n", parameters);

		let parameters = input::read_sim_parameters(&config, &mut parameter_rng)?;
		let world = Rc::new(RefCell::new(World::init_world(&config, world_rng)?));
		print!("World Initialized\n");

		let mut infection_selector = InfectionSelector::new(&config, infection_rng)?;
		let mut vaccine_schedule = VaccineRollout::new(&config, vaccine_rng)?;
		let policy = Policy::new(&config, &parameters, policy_rng)?;
		print!("Policy Initialized\n");

		let (agents, agents_ordered) = Agent::generate_agents(
			&config,
			&mut world.borrow_mut(),
			&mut vaccine_schedule,
			&mut infection_selector,
			match config.family_generator {
				FamilyGenerator::Normal => &Family::get_random_family,
				FamilyGenerator::Huge => &Family::get_huge_family,
			},
			&mut master_rng,
		)?;
		world.borrow_mut().set_agents_ordered(agents_ordered);
		print!("Agents Initialized\n");

		let opt_out_gif = if config.output_gif {
			let mut out_gif = Gif::new(
				String::from("output/output.gif"),
				world.borrow().width as u16,
				world.borrow().height as u16,
			);
			out_gif.add_frame(/*&*world.borrow(),*/ &agents);
			Some(out_gif)
		} else {
			None
		};

		let state = Simulation {
			world: world,
			observer: Observer::new(&agents, &policy),
			agents: agents,
			config: config,
			infection_selector: infection_selector,
			rng: master_rng,
			policy: policy,
			out_gif: opt_out_gif,
		};
		Ok(state)
	}

	fn run_iteration(self: &mut Self, day: u32) -> Result<(), Box<dyn Error>> {
		let mut world = self.world.borrow_mut();
		self.policy.update_stage(&self.observer);

		self.agents.shuffle(&mut self.rng);
		let mut traces_remaining = dist::draw_normal_integer(
			self.config.daily_trace_limit * self.policy.get_trace_mult(),
			self.config.daily_trace_limit_std * self.policy.get_trace_mult(),
			0,
			(self.config.daily_trace_limit * self.policy.get_trace_mult() * 2.0) as i32,
			&mut self.rng,
		)? as u32;

		for agent in &mut self.agents {
			let mut agent_mut = agent.borrow_mut();
			agent_mut.update_move(&mut world, &self.policy, &mut self.rng);
			agent_mut.update_vaccine(&(day as i32));
			agent_mut.progress_infection(
				&mut world,
				&mut self.observer,
				&mut traces_remaining,
				day as i32,
				&mut self.rng,
			);
		}

		for agent in &mut self.agents {
			let mut agent_mut = agent.borrow_mut();
			agent_mut.update_avoid(&mut world, &mut self.policy);
		}

		for agent in &mut self.agents {
			agent.borrow_mut().recieve_infections(
				&mut world,
				&mut self.infection_selector,
				Some(&mut self.observer),
				day as i32,
				&mut self.rng,
			);
		}

		if let Some(gif) = &mut self.out_gif {
			gif.add_frame(/*&*world,*/ &self.agents);
		}
		self.observer.update(day, &self.agents, &self.policy);
		let observer_status = self.observer.get_current_status();
		print!(
			"{}, {}, {}, {}\n",
			observer_status.cur_healthy,
			observer_status.cur_infected,
			observer_status.cur_recovered,
			observer_status.cur_dead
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
	use observer;

	#[test]
	fn not_enough_housing_space() {
		let test_conf = SimConfig {
			world_width: 3,
			world_height: 3,
			agent_count: 2000,
			..SimConfig::default()
		};
		let state = Simulation::init_simulation(test_conf);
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
		let state = Simulation::init_simulation(test_conf);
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
			infectivity_mult: 3.0,
			..SimConfig::default()
		};
		let state = Simulation::init_simulation(test_conf);
		let state = state.unwrap().run_simulation().unwrap();
		let observer_status = state.observer.get_current_status();

		more_asserts::assert_gt!(observer_status.agg_infected, 30);
		more_asserts::assert_lt!(observer_status.cur_healthy, 300);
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
			infectivity_mult: 3.0,
			..SimConfig::default()
		};
		let state = Simulation::init_simulation(test_conf);
		let state = state.unwrap().run_simulation().unwrap();
		let observer_status = state.observer.get_current_status();

		more_asserts::assert_lt!(observer_status.agg_infected, 30);
		more_asserts::assert_gt!(observer_status.cur_healthy, 300);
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
		let state = Simulation::init_simulation(test_conf);
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::get_current_agent_states(&state.agents);
		assert!(agent_states.healthy > 240 && agent_states.healthy < 260);
	}
}
