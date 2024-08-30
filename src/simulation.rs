use rand::{rngs::StdRng, seq::SliceRandom, RngCore, SeedableRng};
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, default::Default, error::Error, path::PathBuf, rc::Rc, time::Instant};
use structmap::FromMap;
use structmap_derive::FromMap;

use agent::Agent;
use draw_reader::DrawParams;
use family::Family;
use fancy_output::Gif;
use infection::InfectionSelector;
use observer::Observer;
use policy::Policy;
use profile;
use vaccine::VaccineRollout;
use world::World;

use dist;
use input;

use MAKE_CONTACT_MATRIX;

#[derive(FromMap, Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct GlobalParameters {
	pub(crate) isolation_effect: f64,
	pub(crate) bad_mask_effect: f64,
	pub(crate) good_mask_effect: f64,
	pub(crate) infectivity_draw: f64,
	pub(crate) max_house_spread: f64,
	pub(crate) incursion_probability: f64,
	pub(crate) start_week_day: f64,
}

impl GlobalParameters {
	pub fn has_default(self: &Self) -> bool {
		self.isolation_effect == -100.0
			|| self.bad_mask_effect == -100.0
			|| self.good_mask_effect == -100.0
			|| self.infectivity_draw == -100.0
			|| self.max_house_spread == -100.0
			|| self.incursion_probability == -100.0
			|| self.start_week_day == -100.0
	}
}

impl Default for GlobalParameters {
	fn default() -> Self {
		GlobalParameters {
			isolation_effect: -100.0,
			bad_mask_effect: -100.0,
			good_mask_effect: -100.0,
			infectivity_draw: -100.0,
			max_house_spread: -100.0,
			incursion_probability: -100.0,
			start_week_day: -100.0,
		}
	}
}

#[derive(PartialEq, Debug, Clone, Serialize, Deserialize)]
pub enum FamilyGenerator {
	Victoria,
	Huge,
}

#[derive(Debug)]
pub struct SimConfig {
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
	pub(crate) draw_params: DrawParams,
	pub(crate) infection_selector: InfectionSelector,
	pub(crate) vaccine_schedule: VaccineRollout,
	pub(crate) policy: Policy,
	pub(crate) out_gif: Option<Gif>,
}

impl Simulation {
	pub fn init_simulation(config: SimConfig, mut master_rng: StdRng) -> Result<Simulation, Box<dyn Error>> {
		let world_rng = StdRng::seed_from_u64(master_rng.next_u64());
		let infection_rng = StdRng::seed_from_u64(master_rng.next_u64());
		let vaccine_rng = StdRng::seed_from_u64(master_rng.next_u64());
		let policy_rng = StdRng::seed_from_u64(master_rng.next_u64());

		let draw_params = DrawParams::new(&config, &mut master_rng)?;
		let world = Rc::new(RefCell::new(World::init_world(&config, world_rng)?));
		print!("World Initialized\n");

		let mut infection_selector = InfectionSelector::new(&config, &draw_params, infection_rng)?;
		let mut vaccine_schedule = VaccineRollout::new(&config, &draw_params, vaccine_rng)?;
		let policy = Policy::new(&config, &draw_params, policy_rng)?;
		print!("Policy Initialized\n");

		let (agents, agents_ordered) = Agent::generate_agents(
			&config,
			&draw_params,
			&mut world.borrow_mut(),
			&mut vaccine_schedule,
			&mut infection_selector,
			match config.agent.family_generator {
				FamilyGenerator::Victoria => &Family::generate_basic_family,
				FamilyGenerator::Huge => &Family::get_huge_family,
			},
			&mut master_rng,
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
			draw_params: draw_params,
			infection_selector: infection_selector,
			vaccine_schedule: vaccine_schedule,
			rng: master_rng,
			policy: policy,
			out_gif: opt_out_gif,
		};
		state.observer.init_output(&state)?;
		Ok(state)
	}

	fn run_iteration(self: &mut Self, day: u32, profiler: &mut profile::Profiler) -> Result<(), Box<dyn Error>> {
		let mut world = self.world.borrow_mut();
		self.policy.update_stage(&self.observer);
		let week_day = (day + (self.draw_params.global.start_week_day.floor() as u32)) % 7;
		
		let mut instants = Vec::<Instant>::new();
		#[cfg(feature = "profile")]
		{
			profiler.reset_instant(0);
		}

		self.agents.shuffle(&mut self.rng);
		let mut traces_remaining = dist::draw_normal_integer(
			self.config.track.daily_trace_limit * self.policy.get_trace_mult(),
			self.config.track.daily_trace_limit_std * self.policy.get_trace_mult(),
			0.0,
			(self.config.track.daily_trace_limit * self.policy.get_trace_mult() * 2.0),
			&mut self.rng,
		)? as u32;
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
			#[cfg(feature = "profile")]
			{
				profiler.add_record(1, "agent_updates::borrow_mut");
			}
			agent_mut.update_move(&mut world, &self.policy, week_day, profiler, &mut self.rng);
			#[cfg(feature = "profile")]
			{
				profiler.add_record(1, "agent_updates::update_move");
			}
			agent_mut.update_vaccine(&(day as i32));
			#[cfg(feature = "profile")]
			{
				profiler.add_record(1, "agent_updates::progress_vaccine");
			}
			agent_mut.progress_infection(&mut world, &mut self.observer, &mut traces_remaining, &mut self.rng);
			#[cfg(feature = "profile")]
			{
				profiler.add_record(1, "agent_updates::progress_infect");
			}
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
				&mut self.infection_selector,
				Some(&mut self.observer),
				day as i32,
				&mut self.rng,
			);
			if have_incursion
				&& agent.give_incursion_infection(
					&mut world,
					&mut self.infection_selector,
					&mut self.observer,
					self.config.disease.default_disease_id.unwrap_or(0),
					day,
				) {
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
			"Stage, Track: {}, {}, HIRD: {}, {}, {}, {}\n",
			self.policy.current_stage_index,
			observer_status.cur_tracked,
			observer_status.cur_healthy,
			observer_status.cur_infected,
			observer_status.cur_recovered,
			observer_status.cur_dead
		);
		Ok(())
	}

	pub fn check_end(&mut self) -> bool {
		if if let Some(cal) = &self.config.calibrate {
			cal.end_after_initial_cases.unwrap_or(false)
		} else {
			false
		} {
			self.observer.get_current_status().cur_initial_infected == 0
		} else {
			false
		}
	}

	pub fn run_simulation(mut self: Self) -> Result<Self, Box<dyn Error>> {
		let mut profiler = profile::Profiler::new();
		for day in 0..self.config.sim_days {
			let timing = self.run_iteration(day, &mut profiler)?;
			if self.check_end() {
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
	use more_asserts;
	use observer;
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
		let state = Simulation::init_simulation(test_conf, StdRng::seed_from_u64(0));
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
		let state = Simulation::init_simulation(test_conf, StdRng::seed_from_u64(0));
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
		let state = Simulation::init_simulation(test_conf, StdRng::seed_from_u64(0));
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
		let state = Simulation::init_simulation(test_conf, StdRng::seed_from_u64(0));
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
		let state = Simulation::init_simulation(test_conf, StdRng::seed_from_u64(0));
		let state = state.unwrap().run_simulation().unwrap();

		let agent_states = observer::get_current_agent_states(&state.agents);
		assert!(agent_states.healthy > 240 && agent_states.healthy < 260);
	}
}
