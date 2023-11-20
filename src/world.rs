use std::collections::HashMap;

use agent::Agent;
use simulation::MyError;
use simulation::SimConfig;
use std::cell::RefCell;
use std::rc::Rc;

use rand::{Rng, rngs::StdRng, SeedableRng};

use std::convert::AsRef;

pub struct World {
	width: u32,
	height: u32,
	rng: StdRng,
	agent_cache: Option<HashMap<IntLocation, Vec<Rc<RefCell<Agent>>>>>,
}

#[derive(Debug)]
pub struct Location {
	x: f64,
	y: f64,
}
#[derive(Debug, PartialEq, std::cmp::Eq, Hash, Clone)]
pub struct IntLocation {
	x: i64,
	y: i64,
}

impl From<Location> for IntLocation {
	fn from(loc: Location) -> Self {
		IntLocation {
			x: loc.x.floor() as i64,
			y: loc.y.floor() as i64,
		}
	}
}

impl From<&Location> for IntLocation {
	fn from(loc: &Location) -> Self {
		IntLocation {
			x: loc.x.floor() as i64,
			y: loc.y.floor() as i64,
		}
	}
}

impl World {
	pub fn init_world(config: &SimConfig, rng: StdRng) -> World {
		World {
			width: config.world_width,
			height: config.world_height,
			rng: rng,
			agent_cache: None,
		}
	}

	pub fn sample_location(self: &mut Self) -> Location {
		Location {
			x: self.rng.gen_range(0.0..1.0) * f64::from(self.width),
			y: self.rng.gen_range(0.0..1.0) * f64::from(self.height),
		}
	}

	pub fn move_in_random_direction(
		self: &mut Self,
		loc: &Location,
		max_distance: &f64,
	) -> Location {
		let distance = self.rng.gen::<f64>() * max_distance;
		let angle = self.rng.gen::<f64>() * std::f64::consts::PI;
		Location {
			x: (loc.x + distance * angle.cos()).rem_euclid(f64::from(self.width)),
			y: (loc.y + distance * angle.sin()).rem_euclid(f64::from(self.height)),
		}
	}

	pub fn cache_agent_positions(self: &mut Self, agents: &Vec<Rc<RefCell<Agent>>>) {
		let mut new_cache = HashMap::new();
		for agent in agents {
			let location = IntLocation::from(&agent.borrow().location);
			let agents_at_loc = new_cache.entry(location.clone()).or_insert(Vec::new());
			agents_at_loc.push(agent.clone());
		}
		self.agent_cache = Some(new_cache);
	}

	pub fn get_agents_at_location(
		self: &Self,
		location: &Location,
		agent_id: u32,
	) -> Result<&Vec<Rc<RefCell<Agent>>>, MyError> {
		if let Some(agent_cache) = &self.agent_cache {
			let location = IntLocation::from(location);
			match agent_cache.get(&location) {
				None => Err(MyError),
				Some(v) => {
					Ok(&v)
				}
			}
		} else {
			Err(MyError)
		}
	}

	pub fn get_other_agents_at_location(
		self: &Self,
		location: &Location,
		agent_id: u32,
	) -> Result<Vec<Rc<RefCell<Agent>>>, MyError> {
		if let Some(agent_cache) = &self.agent_cache {
			let location = IntLocation::from(location);
			let mut ret_vector: Vec<Rc<RefCell<Agent>>> = Vec::new();
			match agent_cache.get(&location) {
				None => Ok(ret_vector),
				Some(v) => {
					for agent in v.iter() {
						if let Ok(agent_borrowed) = agent.try_borrow() {
							// An agent asking for the agents in its own 
							// cell may already be borrowed mutably.
							if agent_borrowed.agent_id != agent_id {
								ret_vector.push(agent.clone());
							}
						}
					}
					Ok(ret_vector)
				}
			}
		} else {
			Err(MyError)
		}
	}
}
