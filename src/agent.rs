use rand::{rngs::StdRng, seq::SliceRandom};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::{cell::RefCell, error::Error, hash::Hash, hash::Hasher, rc::Rc};

use crate::contact_trace::ContactTrace;
use crate::draw_reader::DrawParams;
use crate::infection::{Infection, InfectionSelector};
use crate::input::Cohort;
use crate::observer::Observer;
use crate::policy::{Policy, PolicyStage};
use crate::profile::Profiler;
use crate::protection::Protection;
use crate::simulation::SimConfig;
use crate::world::{Patch, World};

use crate::dist;
use crate::error;
use crate::family;
use crate::input;
use crate::util;
use crate::vaccine::VaccineRollout;

use crate::MAKE_CONTACT_MATRIX;
use crate::MAX_AGE;

#[derive(PartialEq, Debug, Clone)]
pub enum HomeType {
	Single,
	Couple,
	SingleFamily,
	CoupleFamily,
	Group,
	AgedCare,
}

#[derive(PartialEq, Deserialize, Debug, std::cmp::Eq, Hash, Clone, Ord, PartialOrd)]
pub enum WorkType {
	Essential,
	Student,
	Worker,
	Gather,
	None,
}

pub struct Agent {
	pub agent_id: u32,
	pub person_type: family::Person,
	pub patch: Patch,
	pub speed: f64,
	pub susceptibility: f64,
	pub avoid_modifier: f64,
	pub infection: Option<Infection>,
	pub previous_infection: Option<Infection>,
	pub vaccination: Option<Protection>,
	pub future_vaccines: Vec<Protection>,
	pub dead: bool,
	pub home_patch: Patch,
	pub work_type: WorkType,
	pub work_place_type: WorkType,
	pub work_patch: Patch,
	pub home_id: u32,
	pub move_chance: f64,
	pub isolate_prop: f64,
	pub mask_prop: f64,
	pub avoid_prop: f64,
	pub family_contact_mult: f64,
	pub public_contact_mult: f64,
	pub mask_or: f64,
	pub is_isolating: bool,
	pub in_infect_cache: bool,
}

impl PartialEq for Agent {
	fn eq(&self, other: &Self) -> bool {
		self.agent_id == other.agent_id
	}
}

impl Eq for Agent {}

impl Hash for Agent {
	fn hash<H: Hasher>(&self, state: &mut H) {
		self.agent_id.hash(state);
	}
}

impl core::fmt::Debug for Agent {
	fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		print!("{:?}, {:?}", self.agent_id, self.patch);
		Ok(())
	}
}

impl Agent {
	pub fn init_agent(
		world: &mut World,
		stage: &PolicyStage,
		config: &SimConfig,
		draw_params: &DrawParams,
		contact_trace: &mut ContactTrace,
		vaccine_schedule: &mut VaccineRollout,
		home_patch: Patch,
		home_size: f64,
		person_type: &family::Person,
		age_cohort: &input::Cohort,
		worker_type_options: &Vec<dist::RandomItem<WorkType>>,
		workplace_options: &BTreeMap<WorkType, Vec<dist::RandomItem<WorkType>>>,
		infection_selector: &mut InfectionSelector,
		fake_observer: &mut Observer,
		agent_id: u32,
		home_id: u32,
		rng: &mut StdRng,
	) -> Result<Agent, Box<dyn Error>> {
		let patch = world.sample_patch();
		let worker_type = dist::pick_random_option(&worker_type_options, rng)?;
		let work_radius = age_cohort.work_radius_mult * config.agent.work_radius;
		let (work_patch, work_place_type) = match &worker_type {
			WorkType::None => Ok((Patch::default(), WorkType::None)),
			WorkType::Gather => Err(error::ModelSpecError {
				source: String::from("Worker tried to take work type Gather"),
			}),
			other => {
				let workplace_type = dist::pick_random_option(workplace_options.get(other).unwrap(), rng)?;
				let work_patch = world.get_workplace(&workplace_type, &home_patch, work_radius);
				if let Some(patch) = work_patch {
					Ok((patch, workplace_type))
				} else {
					Ok((Patch::from(world.get_patch_in_square(&home_patch, &work_radius)), workplace_type))
				}
			}
		}?;

		let (prev_infection_id, prev_infection_day, previous_vaccine, future_vaccines) =
			vaccine_schedule.get_previous_immunity_and_future_vaccines(&person_type)?;
		let mut agent = Agent {
			agent_id: agent_id,
			person_type: person_type.clone(),
			patch: patch,
			speed: config.agent.agent_speed * age_cohort.speed_mult,
			susceptibility: age_cohort.susceptibility,
			avoid_modifier: age_cohort.avoid_modifier,
			infection: None,
			previous_infection: None,
			vaccination: previous_vaccine,
			future_vaccines: future_vaccines,
			dead: false,
			home_patch: home_patch,
			home_id: home_id,
			work_type: worker_type,
			work_place_type: work_place_type,
			work_patch: work_patch,
			move_chance: dist::beta(age_cohort.move_mean, age_cohort.move_std, 0.0, 1.0, rng)?,
			isolate_prop: dist::draw_uniform(0.0, 1.0, rng),
			mask_prop: dist::draw_uniform(0.0, 1.0, rng),
			avoid_prop: dist::draw_uniform(0.0, 1.0, rng),
			family_contact_mult: if home_size > draw_params.global.max_house_spread {
				draw_params.global.max_house_spread / home_size
			} else {
				1.0
			},
			public_contact_mult: 1.0,
			mask_or: 1.0,
			is_isolating: false,
			in_infect_cache: false,
		};
		world.add_agent_to_cache(&agent);
		if let Some(disease_id) = prev_infection_id {
			if let Some(disease_day) = prev_infection_day {
				agent.init_with_prev_infection(
					contact_trace,
					world,
					stage,
					fake_observer,
					infection_selector,
					disease_id,
					disease_day,
					rng,
				)?;
			}
		}
		Ok(agent)
	}

	fn generate_worker_type_options(population_structure: &Vec<input::Cohort>) -> Vec<Vec<dist::RandomItem<WorkType>>> {
		let mut options: Vec<Vec<dist::RandomItem<WorkType>>> = Vec::with_capacity(MAX_AGE as usize);
		for cohort in population_structure.iter() {
			//print!(
			//	"Age: {:?}, sum: {:?}\n",
			//	cohort.age,
			//	cohort.essential_prop + cohort.worker_prop + cohort.student_prop + cohort.none_prop,
			//);
			options.push(vec![
				dist::RandomItem::new(cohort.essential_prop, WorkType::Essential),
				dist::RandomItem::new(cohort.worker_prop, WorkType::Worker),
				dist::RandomItem::new(cohort.student_prop, WorkType::Student),
				dist::RandomItem::new(cohort.none_prop, WorkType::None),
			]);
		}
		options
	}

	fn generate_workerplace_options(
		workplace_matrix: &BTreeMap<WorkType, input::WorkerDistribution>,
	) -> BTreeMap<WorkType, Vec<dist::RandomItem<WorkType>>> {
		let mut options: BTreeMap<WorkType, Vec<dist::RandomItem<WorkType>>> = BTreeMap::new();
		for (worker_type, workplace) in workplace_matrix.iter() {
			options.insert(
				worker_type.clone(),
				vec![
					dist::RandomItem::new(workplace.place_essential, WorkType::Essential),
					dist::RandomItem::new(workplace.place_work, WorkType::Worker),
					dist::RandomItem::new(workplace.place_school, WorkType::Student),
					dist::RandomItem::new(workplace.place_gather, WorkType::Gather),
				],
			);
		}
		options
	}

	pub fn generate_agents(
		config: &SimConfig,
		draw_params: &DrawParams,
		contact_trace: &mut ContactTrace,
		world: &mut World,
		stage: &PolicyStage,
		population_structure: &Vec<Cohort>,
		vaccine_schedule: &mut VaccineRollout,
		infection_selector: &mut InfectionSelector,
		get_random_family: &dyn Fn(&mut StdRng) -> Result<family::Family, Box<dyn Error>>,
		rng: &mut StdRng,
	) -> Result<(Vec<Rc<RefCell<Agent>>>, Vec<Rc<RefCell<Agent>>>), Box<dyn Error>> {
		let worker_type_options = Self::generate_worker_type_options(&population_structure);

		let workplace_matrix = input::get_workplace_matrix(&config.agent.workplace_matrix_file)?;
		let workplace_options = Self::generate_workerplace_options(&workplace_matrix);
		let mut fake_observer = Observer::new_fake();

		let mut agents: Vec<Rc<RefCell<Agent>>> = Vec::with_capacity(config.agent.agent_count as usize);
		let mut agent_index: u32 = 0;
		let mut home_index: u32 = 0;
		while agent_index < config.agent.agent_count {
			let family = get_random_family(rng)?;
			let home_patch: Patch = world.sample_and_use_unused_patch()?;
			let size = family.members.len() as f64;
			for person in family.members.iter() {
				if agent_index < config.agent.agent_count {
					let agent = Rc::new(RefCell::new(Agent::init_agent(
						world,
						stage,
						config,
						draw_params,
						contact_trace,
						vaccine_schedule,
						home_patch.clone(),
						size,
						&person,
						&population_structure[person.age as usize],
						&worker_type_options[person.age as usize],
						&workplace_options,
						infection_selector,
						&mut fake_observer,
						agent_index,
						home_index,
						rng,
					)?));
					agents.push(agent);
					agent_index += 1;
					if agent_index % 100_000 == 0 {
						print!("{:?}\n", agent_index);
					}
				}
			}
			home_index += 1;
		}
		print!("{:?} households\n", home_index);

		let agents_ordered: Vec<Rc<RefCell<Agent>>> = agents.clone();
		agents.shuffle(rng);
		let mut infections_remaining = config.init.infections;
		if infections_remaining > 0 {
			for agent in agents.iter() {
				let mut agent_borrow = agent.borrow_mut();
				if agent_borrow.infection.is_none() {
					agent_borrow.set_new_infection(
						world,
						stage,
						infection_selector,
						None,
						None,
						config.disease.default_disease_id.or(Some(0)).unwrap(),
						0,
					)?;
				}
				infections_remaining -= 1;
				if infections_remaining <= 0 {
					break;
				}
			}
		}

		Ok((agents, agents_ordered))
	}

	pub fn set_new_infection(
		self: &mut Self,
		world: &mut World,
		stage: &PolicyStage,
		infection_selector: &mut InfectionSelector,
		source: Option<Rc<RefCell<Agent>>>,
		mut opt_obs: Option<&mut Observer>,
		default_disease_id: u32,
		day: i32,
	) -> Result<(), Box<dyn Error>> {
		self.infection = Some(infection_selector.new_infection(source, &self, &mut opt_obs, default_disease_id, day, stage)?);
		world.update_infection_caches(self);
		Ok(())
	}

	pub fn progress_infection(
		self: &mut Self,
		contact_trace: &mut ContactTrace,
		world: &mut World,
		observer: &mut Observer,
		rng: &mut StdRng,
	) {
		let mut had_infection = false;
		// It would be nice to have progress_disease return Option(Infection)
		// in a nice way, rather than this hack.
		let end_infection = if let Some(infection) = &mut self.infection {
			had_infection = true;
			infection.progress_diease(
				self.home_id,
				self.person_type.age,
				self.previous_infection.is_none(),
				contact_trace,
				world,
				observer,
				rng,
			)
		} else {
			false
		};

		if end_infection {
			if let Some(infection) = &self.infection {
				if infection.fatal {
					self.dead = true;
				}
			}
			observer.infection_end_event(self.person_type.age, self.dead, self.previous_infection.is_none());
			self.previous_infection = None;
			std::mem::swap(&mut self.infection, &mut self.previous_infection);
		}
		if had_infection {
			world.update_infection_caches(self);
		}
	}

	pub fn init_with_prev_infection(
		self: &mut Self,
		contact_trace: &mut ContactTrace,
		world: &mut World,
		stage: &PolicyStage,
		fake_observer: &mut Observer,
		infection_selector: &mut InfectionSelector,
		disease_id: u32,
		disease_day: i32,
		rng: &mut StdRng,
	) -> Result<(), Box<dyn Error>> {
		self.set_new_infection(world, stage, infection_selector, None, None, disease_id, disease_day - 1)?;
		self.progress_infection(contact_trace, world, fake_observer, rng);
		Ok(())
	}

	pub fn give_incursion_infection(
		self: &mut Self,
		world: &mut World,
		stage: &PolicyStage,
		infection_selector: &mut InfectionSelector,
		obs: &mut Observer,
		disease_id: u32,
		day: u32,
	) -> Result<bool, Box<dyn Error>> {
		if self.infection.is_some() || self.dead {
			return Ok(false);
		}
		self.set_new_infection(world, stage, infection_selector, None, Some(obs), disease_id, day as i32)?;
		Ok(true)
	}

	pub fn update_move(self: &mut Self, world: &mut World, policy: &Policy, week_day: u32, rng: &mut StdRng) {
		if self.dead {
			return;
		}
		let new_location: Patch = if self.is_isolating {
			self.home_patch.clone()
		} else if dist::with_probability(policy.work_chance(&self.work_type, &self.work_place_type, week_day), rng) {
			self.work_patch.clone()
		} else if dist::with_probability(self.move_chance, rng) {
			if let Some(patch) = (if dist::with_probability(policy.super_spread_chance(week_day), rng) {
				world.get_any_gather_location()
			} else if dist::with_probability(policy.gather_chance(week_day), rng) {
				world.get_nearby_gather_location(&self.home_patch, policy.gather_radius())
			} else {
				None
			}) {
				patch
			} else {
				world.get_patch_in_square(&self.home_patch, &policy.get_move_radius(&self))
			}
		} else {
			self.home_patch.clone()
		};
		world.update_agent_location(self, new_location);
	}

	pub fn update_avoid(self: &mut Self, policy: &mut Policy) {
		let mask_effect_or = policy.get_mask_effect_or(&self);
		let (isolate_effect, is_isolating) = policy.get_isolate_effect(&self);
		let avoid_effect = policy.get_avoid_effect(&self);
		self.is_isolating = is_isolating;

		self.family_contact_mult = 1.0 - isolate_effect;
		self.public_contact_mult = (1.0 - isolate_effect) * (1.0 - avoid_effect);
		self.mask_or = mask_effect_or
		//print!("{:?}, {:?}\n", self.family_contact_mult, self.public_contact_mult, self.mask_or);
	}

	fn get_disease_succeptiblity(self: &Self, day: i32, disease_escape: f64) -> f64 {
		let mut susceptibility = self.susceptibility;
		if let Some(prev_infection) = &self.previous_infection {
			susceptibility = susceptibility * (1.0 - prev_infection.post_immunity.get_disease_resistance(day, disease_escape));
		}
		if let Some(vaccine) = &self.vaccination {
			susceptibility = susceptibility * (1.0 - vaccine.get_disease_resistance(day, disease_escape));
		}
		susceptibility
	}

	pub fn update_vaccine(self: &mut Self, day: &i32, observer: &mut Observer) {
		if self.future_vaccines.is_empty() {
			return;
		}
		if day < &self.future_vaccines[0].start_day {
			return;
		}
		//print!("{:?}, {:?}\n", &self, day);
		self.vaccination = self.future_vaccines.pop();
		observer.vaccine_event();
	}

	fn do_i_get_infected(
		self: &mut Self,
		world: &mut World,
		opt_obs: &mut Option<&mut Observer>,
		day: i32,
		rng: &mut StdRng,
	) -> Option<u32> {
		if self.public_contact_mult > 0.0 {
			let others_here = world.get_infected_agent_ids_at_location(&self.patch);
			if let Some(others_iter) = others_here {
				for other_id in others_iter {
					if let Some(other) = world.agents_ordered.get(*other_id as usize) {
						let other_borrowed = other.borrow();
						if let Some(infection) = &other_borrowed.infection {
							// We could add (self.home_id != other_borrowed.home_id) && here, to avoid
							// double counting. The current setup gives people of the same household
							// two chances to infect each other if they spend the day with each other.
							let mut infect_chance =
								infection.get_infectivity(&self, day) * self.get_disease_succeptiblity(day, infection.escape_factor);

							if self.home_id == other_borrowed.home_id {
								infect_chance = infect_chance * self.family_contact_mult * other_borrowed.family_contact_mult;
							} else {
								infect_chance = infect_chance * self.public_contact_mult * other_borrowed.public_contact_mult;
								infect_chance = util::apply_odds_to_pr(infect_chance, self.mask_or * other_borrowed.mask_or);
							};

							let transmission = dist::with_probability(infect_chance, rng);
							if (self.home_id != other_borrowed.home_id) {
								if let Some(observer) = opt_obs {
									observer.community_contact_event(transmission);
								}
							}
							if transmission {
								return Some(*other_id);
							}
						} else {
							panic!();
						}
					}
				}
			}
		}
		if self.family_contact_mult > 0.0 {
			let others_in_house = world.get_infected_agent_ids_in_house(self.home_id);
			if let Some(others_iter) = others_in_house {
				for other_id in others_iter {
					if let Some(other) = world.agents_ordered.get(*other_id as usize) {
						let other_borrowed = other.borrow();
						if let Some(infection) = &other_borrowed.infection {
							if dist::with_probability(
								infection.get_infectivity(&self, day)
									* self.family_contact_mult * other_borrowed.family_contact_mult
									* self.get_disease_succeptiblity(day, infection.escape_factor),
								rng,
							) {
								return Some(*other_id);
							}
						}
					}
				}
			}
		}
		None
	}

	pub fn recieve_infections(
		self: &mut Self,
		world: &mut World,
		stage: &PolicyStage,
		infection_selector: &mut InfectionSelector,
		mut opt_obs: Option<&mut Observer>,
		day: i32,
		rng: &mut StdRng,
	) -> Result<(), Box<dyn Error>> {
		if self.infection.is_some() || self.dead {
			return Ok(());
		}
		//let others_here = world.get_other_agents_at_location(&self.location, self.agent_id).unwrap();
		let infector_id_opt = self.do_i_get_infected(world, &mut opt_obs, day, rng);
		if let Some(infector_id) = infector_id_opt {
			let infector = world.agents_ordered.get(infector_id as usize);
			self.set_new_infection(world, stage, infection_selector, infector.cloned(), opt_obs, 0, day)?;
		}
		Ok(())
	}
}
