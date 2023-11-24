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
use input;

pub struct Agent {
	pub agent_id: u32,
	pub location: Location,
	pub speed: f64,
	pub infection: Option<Infection>,
	pub house: Patch,
	pub immunity: f64,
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
		cohort: &input::Cohort,
		agent_id: u32,
		rng: &mut StdRng,
	) -> Result<Agent, Box<dyn Error>> {
		let loc = world.sample_location();
		Ok(Agent {
			agent_id: agent_id,
			location: loc,
			speed: config.agent_speed,
			infection: None,
			// Patch::default() is pretty horrific, what I really want is a proto-Agent that can be built up declaratively
			house: Patch::default(),
			immunity: 0.0,
			move_chance: dist::beta(cohort.move_mean, cohort.move_std, rng)?,
		})
	}

	pub fn generate_agents(
		config: &SimConfig,
		world: &mut World,
		rng: &mut StdRng,
	) -> Result<(Vec<Rc<RefCell<Agent>>>, Vec<Rc<RefCell<Agent>>>), Box<dyn Error>> {
		let mut created_prop: f64 = 0.0;
		let prop_per_agent = 1.0 / f64::from(config.agent_count);
		let population_structure = input::get_population_structure(&config.population_file)?;
		let mut cohorts = population_structure.iter();
		let mut current_cohort = cohorts.next().ok_or(error::ModelSpecError {
			source: String::from("population file"),
		})?;

		let mut agents: Vec<Rc<RefCell<Agent>>> = (0..config.agent_count)
			.map(|i| -> Result<Rc<RefCell<Agent>>, Box<dyn Error>> {
				if created_prop > current_cohort.agent_prop {
					created_prop -= current_cohort.agent_prop;
					current_cohort = cohorts.next().ok_or(error::ModelSpecError {
						source: format!("population file {} {}", created_prop, current_cohort.agent_prop),
					})?;
				}
				let agent = Rc::new(RefCell::new(Agent::init_agent(
					world,
					config,
					current_cohort,
					i,
					rng,
				)?));
				if i < config.init_infections {
					agent.borrow_mut().set_new_infection(world);
				}
				created_prop += prop_per_agent;
				Ok(agent)
			})
			.into_iter()
			.collect::<Result<Vec<Rc<RefCell<Agent>>>, Box<dyn Error>>>()?;

		let agents_ordered: Vec<Rc<RefCell<Agent>>> = agents.clone();

		let mut cur_house: Patch = world.sample_and_use_unused_patch()?;
		let mut remaining_room_in_house =
			dist::rounded_offset_beta(config.house_size_mean, config.house_size_max_deviation, 2.2, rng)?;
		agents.shuffle(rng);
		for agent in agents.iter() {
			if remaining_room_in_house > 0 {
				remaining_room_in_house -= 1;
			} else {
				cur_house = world.sample_and_use_unused_patch()?;
				remaining_room_in_house = dist::rounded_offset_beta(
					config.house_size_mean,
					config.house_size_max_deviation,
					2.2,
					rng,
				)?;
			}
			agent.borrow_mut().house = cur_house.clone();
		}

		Ok((agents, agents_ordered))
	}

	pub fn set_new_infection(self: &mut Self, world: &mut World) {
		self.infection = Some(Infection::init_infection());
		world.update_location_infection_cache(self);
	}

	pub fn progress_infection(self: &mut Self, world: &mut World) {
		// It would be nice to have progress_disease return Option(Infection)
		// in a nice way, rather than this hack.
		if let Some(infection) = &mut self.infection {
			if !infection.progress_diease(1) {
				self.infection = None;
				self.immunity = 0.85;
				world.update_location_infection_cache(self);
			}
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
			world.random_spot_on_patch(&self.house)
		};
		world.update_agent_location(self, new_location);
	}

	fn do_i_get_infected(self: &mut Self, world: &mut World, rng: &mut StdRng) -> bool {
		let others_here = world.get_infected_agent_ids_at_location(&self.location);
		if let Some(others_iter) = others_here {
			for other_id in others_iter {
				if let Some(other) = world.agents_ordered.get(*other_id as usize) {
					if let Some(infection) = &other.borrow().infection {
						if dist::with_probability(infection.get_infectivity() * (1.0 - self.immunity), rng) {
							return true;
						}
					}
				}
			}
		}
		false
	}

	pub fn recieve_infections(self: &mut Self, world: &mut World, rng: &mut StdRng) {
		if let Some(_) = self.infection {
			return;
		}
		//let others_here = world.get_other_agents_at_location(&self.location, self.agent_id).unwrap();
		if self.do_i_get_infected(world, rng) {
			self.set_new_infection(world);
		}
	}
}
