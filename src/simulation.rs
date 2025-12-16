use rand::{RngCore, SeedableRng, rngs::StdRng, seq::SliceRandom};
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, default::Default, error::Error, path::PathBuf, rc::Rc, time::Instant};
use structmap::FromMap;
use structmap_derive::FromMap;

use crate::agent::Agent;
use crate::contact_trace::ContactTrace;
use crate::draw_reader::DrawParams;
use crate::family::Family;
use crate::fancy_output::Gif;
use crate::infection::InfectionSelector;
use crate::input::Cohort;
use crate::observer::Observer;
use crate::policy::Policy;
use crate::profile;
use crate::vaccine::VaccineRollout;
use crate::world::World;

use crate::dist;
use crate::input;

use crate::MAKE_CONTACT_MATRIX;

#[derive(PartialEq, Debug, Clone, Serialize, Deserialize)]
pub enum FamilyGenerator {
	Victoria,
	Huge,
}

#[derive(Debug)]
pub struct SimConfig {
	pub(crate) param_draw: u64,
	pub(crate) sim_draw: u64,
	pub(crate) world: input::WorldConfig,
	pub(crate) init: input::InitConfig,
	pub(crate) track: input::TrackConfig,
	pub(crate) agent: input::AgentConfig,
	pub(crate) vaccine: input::VaccineConfig,
	pub(crate) disease: input::DiseaseConfig,
	pub(crate) policy: input::PolicyConfig,
	pub(crate) calibrate: Option<input::CalibrationConfig>,
	pub(crate) output: input::OutputConfig,
	pub(crate) global: input::GlobalConfig,
	pub(crate) sim_days: u32,
	pub(crate) out_path: Box<PathBuf>,
}

impl Default for SimConfig {
	fn default() -> Self {
		SimConfig {
			param_draw: 0,
			sim_draw: 0,
			global: input::GlobalConfig::default(),
			world: input::WorldConfig::default(),
			init: input::InitConfig::default(),
			track: input::TrackConfig::default(),
			agent: input::AgentConfig::default(),
			vaccine: input::VaccineConfig::default(),
			disease: input::DiseaseConfig::default(),
			policy: input::PolicyConfig::default(),
			output: input::OutputConfig::default(),
			calibrate: None,
			sim_days: 30,
			out_path: Box::new(PathBuf::from("output/default/1/")),
		}
	}
}

pub struct Simulation {
	pub(crate) world: Rc<RefCell<World>>,
	pub(crate) observer: Observer,
	pub(crate) agents: Vec<Rc<RefCell<Agent>>>,
	pub(crate) rng: StdRng,
	pub(crate) config: SimConfig,
	pub(crate) population_structure: Vec<Cohort>,
	pub(crate) contact_trace: ContactTrace,
	pub(crate) draw_params: DrawParams,
	pub(crate) infection_selector: InfectionSelector,
	pub(crate) vaccine_schedule: VaccineRollout,
	pub(crate) policy: Policy,
	pub(crate) out_gif: Option<Gif>,
}

impl Simulation {
	pub fn init_simulation(config: SimConfig, mut parameter_rng: StdRng, mut sim_rng: StdRng) -> Result<Simulation, Box<dyn Error>> {
		let world_rng = StdRng::seed_from_u64(sim_rng.next_u64());
		let infection_rng = StdRng::seed_from_u64(sim_rng.next_u64());
		let vaccine_rng = StdRng::seed_from_u64(sim_rng.next_u64());
		let policy_rng = StdRng::seed_from_u64(sim_rng.next_u64());
		let trace_rng = StdRng::seed_from_u64(sim_rng.next_u64());

		let population_structure = input::get_population_structure(&config.agent.population_file)?;
		let draw_params = DrawParams::new(&config, &mut parameter_rng)?;
		let world = Rc::new(RefCell::new(World::init_world(&config, world_rng)?));
		print!("World Initialized\n");

		let mut infection_selector = InfectionSelector::new(&config, &draw_params, infection_rng)?;
		let mut vaccine_schedule = VaccineRollout::new(&config, &draw_params, vaccine_rng)?;
		let policy = Policy::new(&config, &draw_params, policy_rng)?;
		let mut contact_trace = ContactTrace::new(&config, &draw_params, trace_rng)?;
		print!("Policy Initialized\n");

		let (agents, agents_ordered) = Agent::generate_agents(
			&config,
			&draw_params,
			&mut contact_trace,
			&mut world.borrow_mut(),
			&policy.current_stage,
			&population_structure,
			&mut vaccine_schedule,
			&mut infection_selector,
			match config.agent.family_generator {
				FamilyGenerator::Victoria => &Family::generate_basic_family,
				FamilyGenerator::Huge => &Family::get_huge_family,
			},
			&mut sim_rng,
		)?;
		world.borrow_mut().set_agents_ordered(agents_ordered);
		print!("Agents Initialized\n");

		let opt_out_gif = if config.output.output_gif {
			let mut out_gif = Gif::new(
				String::from("output.gif"),
				&config.out_path,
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
			observer: Observer::new(&config, &agents, &policy),
			agents: agents,
			config: config,
			population_structure: population_structure,
			contact_trace: contact_trace,
			draw_params: draw_params,
			infection_selector: infection_selector,
			vaccine_schedule: vaccine_schedule,
			rng: sim_rng,
			policy: policy,
			out_gif: opt_out_gif,
		};
		state.observer.init_output(&state)?;
		Ok(state)
	}

	fn run_iteration(self: &mut Self, day: u32, profiler: &mut profile::Profiler) -> Result<(), Box<dyn Error>> {
		let mut world = self.world.borrow_mut();
		self.policy.update_stage_and_progression(&self.observer, day);
		let week_day = (day + (self.draw_params.global.start_week_day.floor() as u32)) % 7;

		#[cfg(feature = "profile")]
		{
			profiler.reset_instant(0);
		}

		self.agents.shuffle(&mut self.rng);
		self.contact_trace.reset_daily_traces_remaining(&self.policy, &self.observer)?;
		#[cfg(feature = "profile")]
		{
			profiler.add_record(0, "tracking");
		}

		for agent in &mut self.agents {
			let mut agent_mut = agent.borrow_mut();
			agent_mut.update_avoid(&mut self.policy);
		}
		#[cfg(feature = "profile")]
		{
			profiler.add_record(0, "avoid");
			profiler.reset_instant(1);
		}

		for agent in &mut self.agents {
			let mut agent_mut = agent.borrow_mut();
			agent_mut.update_move(&mut world, &self.policy, week_day, &mut self.rng);
			agent_mut.update_vaccine(&(day as i32), &mut self.observer);
			agent_mut.progress_infection(&mut self.contact_trace, &mut world, &mut self.observer, &mut self.rng);
		}
		#[cfg(feature = "profile")]
		{
			profiler.add_record(0, "agent_updates");
		}

		let mut have_incursion = dist::with_probability(self.policy.get_incursion_probability(), &mut self.rng);
		for agent in &mut self.agents {
			let mut agent = agent.borrow_mut();
			agent.recieve_infections(
				&mut world,
				&self.policy.current_stage,
				&mut self.infection_selector,
				Some(&mut self.observer),
				day as i32,
				&mut self.rng,
			)?;
			if have_incursion
				&& agent.give_incursion_infection(
					&mut world,
					&self.policy.current_stage,
					&mut self.infection_selector,
					&mut self.observer,
					self.config.disease.default_disease_id.unwrap_or(0),
					day,
				)? {
				have_incursion = false;
			}
		}
		#[cfg(feature = "profile")]
		{
			profiler.add_record(0, "recieve_infections");
		}

		if MAKE_CONTACT_MATRIX {
			self.observer
				.update_contact_matrix(&self.agents, &world, &self.config, &self.draw_params);
		}

		if let Some(gif) = &mut self.out_gif {
			gif.add_frame(/*&*world,*/ &self.agents);
		}
		self.observer.update(day, &self.agents, &self.policy, &self.config);
		#[cfg(feature = "profile")]
		{
			profiler.add_record(0, "observer_update");
		}

		let observer_status = self.observer.get_current_status();
		print!(
			"Stage, Track: {}, {}, HIRD: {}, {}, {}, {}, {}, {}, HT: {}\n",
			self.policy.current_stage_index,
			observer_status.cur_tracked,
			observer_status.cur_healthy,
			observer_status.cur_infected,
			observer_status.cur_recovered,
			observer_status.cur_dead,
			observer_status.new_community_contact,
			observer_status.new_community_infected,
			observer_status.agg_healthy_track,
		);
		Ok(())
	}

	pub fn check_end(&mut self) -> bool {
		if let Some(cal) = &self.config.calibrate {
			if cal.end_after_initial_cases.unwrap_or(false) && self.observer.get_current_status().cur_initial_infected == 0 {
				return true;
			}
			if cal.end_on_zero_cases.unwrap_or(false) && self.observer.get_current_status().cur_infected == 0 {
				return true;
			}
		}
		false
	}

	pub fn run_simulation(mut self: Self) -> Result<Self, Box<dyn Error>> {
		let mut profiler = profile::Profiler::new();
		for day in 0..self.config.sim_days {
			let timing = self.run_iteration(day, &mut profiler)?;
			if self.check_end() {
				self.observer.handle_premature_end(day);
				break;
			}
		}
		self.observer.write_output(&self.config)?;
		profiler.print_output();
		Ok(self)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::observer;
	use more_asserts;
	use std::env;

	#[test]
	fn not_enough_housing_space() {
		let test_conf = SimConfig {
			world: input::WorldConfig {
				world_width: 3,
				world_height: 3,
				..input::WorldConfig::default()
			},
			agent: input::AgentConfig {
				agent_count: 2000,
				..input::AgentConfig::default()
			},
			..SimConfig::default()
		};
		let state = Simulation::init_simulation(test_conf, StdRng::seed_from_u64(0), StdRng::seed_from_u64(0));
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
			world: input::WorldConfig {
				world_width: 20,
				world_height: 20,
				..input::WorldConfig::default()
			},
			agent: input::AgentConfig {
				agent_count: 500,
				population_file: Box::new(PathBuf::from("data/test/pop_stay_home.csv")),
				..input::AgentConfig::default()
			},
			sim_days: 150,
			..SimConfig::default()
		};
		let state = Simulation::init_simulation(test_conf, StdRng::seed_from_u64(0), StdRng::seed_from_u64(0));
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::get_current_agent_states(&state.agents);
		more_asserts::assert_gt!(agent_states.healthy, 420);
	}

	#[test]
	fn infect_everyone() {
		let test_conf = SimConfig {
			world: input::WorldConfig {
				world_width: 18,
				world_height: 18,
				gather_location_count: 10,
				work_location_count: 10,
				essential_location_count: 10,
				school_location_count: 10,
				..input::WorldConfig::default()
			},
			init: input::InitConfig {
				infections: 10,
				..input::InitConfig::default()
			},
			agent: input::AgentConfig {
				agent_count: 500,
				work_radius: 100.0,
				..input::AgentConfig::default()
			},
			disease: input::DiseaseConfig {
				infectivity_mult: 3.0,
				..input::DiseaseConfig::default()
			},
			sim_days: 150,
			..SimConfig::default()
		};
		let state = Simulation::init_simulation(test_conf, StdRng::seed_from_u64(0), StdRng::seed_from_u64(0));
		let state = state.unwrap().run_simulation().unwrap();
		let observer_status = state.observer.get_current_status();

		more_asserts::assert_gt!(observer_status.agg_infected, 30);
		more_asserts::assert_lt!(observer_status.cur_healthy, 300);
	}

	#[test]
	fn vaccinate_everyone() {
		let test_conf = SimConfig {
			world: input::WorldConfig {
				world_width: 18,
				world_height: 18,
				gather_location_count: 10,
				work_location_count: 10,
				essential_location_count: 10,
				school_location_count: 10,
				..input::WorldConfig::default()
			},
			init: input::InitConfig {
				infections: 10,
				..input::InitConfig::default()
			},
			agent: input::AgentConfig {
				agent_count: 500,
				work_radius: 100.0,
				..input::AgentConfig::default()
			},
			disease: input::DiseaseConfig {
				infectivity_mult: 3.0,
				..input::DiseaseConfig::default()
			},
			sim_days: 150,
			..SimConfig::default()
		};
		let state = Simulation::init_simulation(test_conf, StdRng::seed_from_u64(0), StdRng::seed_from_u64(0));
		let state = state.unwrap().run_simulation().unwrap();
		let observer_status = state.observer.get_current_status();

		more_asserts::assert_lt!(observer_status.agg_infected, 30);
		more_asserts::assert_gt!(observer_status.cur_healthy, 250);
	}

	#[test]
	fn infect_half_huge_house() {
		let test_conf = SimConfig {
			world: input::WorldConfig {
				world_width: 200,
				world_height: 200,
				..input::WorldConfig::default()
			},
			agent: input::AgentConfig {
				agent_count: 500,
				family_generator: FamilyGenerator::Huge,
				agent_speed: 0.0,
				population_file: Box::new(PathBuf::from("data/test/pop_stay_home.csv")),
				..input::AgentConfig::default()
			},
			sim_days: 150,
			..SimConfig::default()
		};
		let state = Simulation::init_simulation(test_conf, StdRng::seed_from_u64(0), StdRng::seed_from_u64(0));
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::get_current_agent_states(&state.agents);
		assert!(agent_states.healthy > 240 && agent_states.healthy < 260);
	}
}
