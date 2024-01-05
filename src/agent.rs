use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use std::collections::HashSet;
use std::{cell::RefCell, error::Error, rc::Rc};

use infection::Infection;
use policy::Policy;
use simulation::{self, SimConfig};
use std::hash::{Hash, Hasher};
use world::{Location, Patch, World};

use dist;
use error;
use family;
use input;

use crate::family::Person;

#[derive(PartialEq, Debug, Clone)]
pub enum HomeType {
	Basic,
}

pub struct Agent {
	pub agent_id: u32,
	pub location: Location,
	pub speed: f64,
	pub infection: Option<Infection>,
	pub previous_infection: Option<Infection>,
	pub home_patch: Patch,
	pub home_id: u32,
	pub move_chance: f64,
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
		print!("{:?}, {:?}", self.agent_id, self.location);
		Ok(())
	}
}

impl Agent {
	pub fn init_agent(
		world: &mut World,
		config: &SimConfig,
		home_patch: Patch,
		person_type: &family::Person,
		age_cohort: &input::Cohort,
		agent_id: u32,
		home_id: u32,
		rng: &mut StdRng,
	) -> Result<Agent, Box<dyn Error>> {
		let loc = world.sample_location();
		Ok(Agent {
			agent_id: agent_id,
			location: loc,
			speed: config.agent_speed * age_cohort.speed_mult,
			infection: None,
			previous_infection: None,
			home_patch: home_patch,
			home_id: home_id,
			move_chance: dist::beta(age_cohort.move_mean, age_cohort.move_std, rng)?,
		})
	}

	pub fn generate_agents(
		config: &SimConfig,
		world: &mut World,
		get_random_family: &Fn(&HomeType, &mut StdRng) -> Result<family::Family, Box<dyn Error>>,
		rng: &mut StdRng,
	) -> Result<(Vec<Rc<RefCell<Agent>>>, Vec<Rc<RefCell<Agent>>>), Box<dyn Error>> {
		let population_structure = input::get_population_structure(&config.population_file)?;
		let mut agents: Vec<Rc<RefCell<Agent>>> = Vec::with_capacity(config.agent_count as usize);
		let mut agent_index: u32 = 0;
		let mut home_index: u32 = 0;
		while agent_index < config.agent_count {
			let family = get_random_family(&HomeType::Basic, rng)?;
			let home_patch: Patch = world.sample_and_use_unused_patch()?;
			for person in family.members.iter() {
				if agent_index < config.agent_count {
					let agent = Rc::new(RefCell::new(Agent::init_agent(
						world,
						config,
						home_patch.clone(),
						&person,
						&population_structure[person.age as usize],
						agent_index,
						home_index,
						rng,
					)?));
					agents.push(agent);
					agent_index += 1;
				}
			}
			home_index += 1;
		}

		let agents_ordered: Vec<Rc<RefCell<Agent>>> = agents.clone();
		agents.shuffle(rng);
		for agent in agents.iter().take(config.init_infections as usize) {
			agent.borrow_mut().set_new_infection(world, None, 0);
		}

		Ok((agents, agents_ordered))
	}

	pub fn set_new_infection(
		self: &mut Self,
		world: &mut World,
		source: Option<Rc<RefCell<Agent>>>,
		day: u32,
	) {
		self.infection = Some(Infection::new(source, day));
		world.update_location_infection_cache(self);
	}

	pub fn progress_infection(self: &mut Self, world: &mut World) {
		// It would be nice to have progress_disease return Option(Infection)
		// in a nice way, rather than this hack.
		let end_infection = if let Some(infection) = &mut self.infection {
			!infection.progress_diease(1)
		} else {
			false
		};

		if end_infection {
			self.previous_infection = None;
			std::mem::swap(&mut self.infection, &mut self.previous_infection);
			world.update_location_infection_cache(self);
		}
	}

	pub fn update_move(self: &mut Self, world: &mut World, policy: &Policy, rng: &mut StdRng) {
		let new_location = if dist::with_probability(self.move_chance, rng) {
			let move_to_gather = {
				if dist::with_probability(policy.gather_chance(), rng) {
					world.get_nearby_gather_location(&Patch::from(&self.location), policy.gather_radius())
				} else {
					None
				}
			};
			match move_to_gather {
				Some(gather_patch) => world.random_spot_on_patch(&gather_patch),
				None => world.move_in_random_direction(&self.location, &self.speed),
			}
		} else {
			world.random_spot_on_patch(&self.home_patch)
		};
		world.update_agent_location(self, new_location);
	}

	pub fn move_home(self: &mut Self, world: &mut World, policy: &Policy, rng: &mut StdRng) {
		let new_location = world.random_spot_on_patch(&self.home_patch);
		world.update_agent_location(self, new_location);
	}

	fn do_i_get_infected(
		self: &mut Self,
		world: &mut World,
		day: u32,
		rng: &mut StdRng,
	) -> Vec<Rc<RefCell<Agent>>> {
		let others_here = world.get_infected_agent_ids_at_location(&self.location);
		let mut infectors: Vec<Rc<RefCell<Agent>>> = Vec::new();
		if let Some(others_iter) = others_here {
			for other_id in others_iter {
				if let Some(other) = world.agents_ordered.get(*other_id as usize) {
					if let Some(infection) = &other.borrow().infection {
						if dist::with_probability(infection.get_infectivity(&self, day), rng) {
							infectors.push(other.clone());
						}
					}
				}
			}
		}
		infectors
	}

	pub fn recieve_infections(self: &mut Self, world: &mut World, day: u32, rng: &mut StdRng) {
		if self.infection.is_some() {
			return;
		}
		//let others_here = world.get_other_agents_at_location(&self.location, self.agent_id).unwrap();
		let infectors = self.do_i_get_infected(world, day, rng);
		if !infectors.is_empty() {
			let infector = infectors.choose(rng);
			self.set_new_infection(world, infector.cloned(), day);
		}
	}
}
