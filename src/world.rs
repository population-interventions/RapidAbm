use std::collections::{HashMap, HashSet};
use std::{cell::RefCell, convert::AsRef, error::Error, rc::Rc};

use agent::Agent;
use error;
use simulation::SimConfig;

use rand::{rngs::StdRng, Rng, SeedableRng, seq::SliceRandom};

#[derive(Debug, PartialEq, Clone)]
pub struct Location {
	x: f64,
	y: f64,
}
#[derive(Debug, PartialEq, std::cmp::Eq, Hash, Clone)]
pub struct Patch {
	x: u32,
	y: u32,
}

impl Default for Patch {
	fn default() -> Self {
		Patch { x: 0, y: 0 }
	}
}

impl From<Location> for Patch {
	fn from(loc: Location) -> Self {
		Patch {
			x: loc.x.floor() as u32,
			y: loc.y.floor() as u32,
		}
	}
}

impl From<&Location> for Patch {
	fn from(loc: &Location) -> Self {
		Patch {
			x: loc.x.floor() as u32,
			y: loc.y.floor() as u32,
		}
	}
}

pub struct World {
	width: u32,
	height: u32,
	rng: StdRng,
	agent_cache: Option<HashMap<Patch, Vec<Rc<RefCell<Agent>>>>>,
	gather_locations: HashSet<Patch>,
	previously_used_patches: HashSet<Patch>,
}

impl World {
	pub fn init_world(config: &SimConfig, rng: StdRng) -> Result<World, Box<dyn Error>> {
		let mut world = World {
			width: config.world_width,
			height: config.world_height,
			rng: rng,
			agent_cache: None,
			gather_locations: HashSet::<Patch>::new(),
			previously_used_patches: HashSet::<Patch>::new(),
		};
		for _i in 0..config.gather_location_count {
			let gather_patch = world.sample_and_use_unused_patch()?;
			world.gather_locations.insert(gather_patch);
		}
		Ok(world)
	}

	pub fn random_spot_on_patch(self: &mut Self, patch: &Patch) -> Location {
		Location {
			x: self.rng.gen_range(0.0..1.0) + f64::from(patch.x),
			y: self.rng.gen_range(0.0..1.0) + f64::from(patch.y),
		}
	}

	pub fn sample_location(self: &mut Self) -> Location {
		Location {
			x: self.rng.gen_range(0.0..1.0) * f64::from(self.width),
			y: self.rng.gen_range(0.0..1.0) * f64::from(self.height),
		}
	}

	pub fn sample_and_use_unused_patch(self: &mut Self) -> Result<Patch, Box<error::ModelSpecError>> {
		for _i in 0..80 {
			let new_patch = Patch {
				x: self.rng.gen_range(0..self.width),
				y: self.rng.gen_range(0..self.height),
			};
			if !self.previously_used_patches.contains(&new_patch) {
				self.previously_used_patches.insert(new_patch.clone());
				return Ok(new_patch);
			}
		}
		Err(Box::new(error::ModelSpecError {
			source: String::from("could not find space for houses"),
		}))
	}

	pub fn move_in_random_direction(self: &mut Self, loc: &Location, max_distance: &f64) -> Location {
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
			let location = Patch::from(&agent.borrow().location);
			let agents_at_loc = new_cache.entry(location.clone()).or_insert(Vec::new());
			agents_at_loc.push(agent.clone());
		}
		self.agent_cache = Some(new_cache);
	}

	pub fn distance(self: &Self, p1: &Patch, p2: &Patch) -> f64 {
		let mut x = if p1.x > p2.x {p1.x - p2.x} else {p2.x - p1.x};
		let mut y = if p1.y > p2.y {p1.y - p2.y} else {p2.y - p1.y};
		if x > self.width / 2 {
			x = self.width - x;
		}
		if y > self.height / 2 {
			y = self.height - y;
		}
		let x = f64::from(x);
		let y = f64::from(y);
		(x*x + y*y).sqrt()
	}

	pub fn get_nearby_gather_location(self: &mut Self, origin: &Patch, radius: f64) -> Option<Patch> {
		let mut nearby: Vec<Patch> = Vec::new();
		for patch in self.gather_locations.iter() {
			if self.distance(origin, patch) <= radius {
				nearby.push(patch.clone())
			}
		}
		nearby.choose(&mut self.rng).to_owned().cloned()
	}

	pub fn get_agents_at_location(
		self: &Self,
		location: &Location,
		agent_id: u32,
	) -> Result<&Vec<Rc<RefCell<Agent>>>, error::MyError> {
		if let Some(agent_cache) = &self.agent_cache {
			let location = Patch::from(location);
			match agent_cache.get(&location) {
				None => Err(error::MyError),
				Some(v) => Ok(&v),
			}
		} else {
			Err(error::MyError)
		}
	}

	pub fn get_other_agents_at_location(
		self: &Self,
		location: &Location,
		agent_id: u32,
	) -> Result<Vec<Rc<RefCell<Agent>>>, error::MyError> {
		if let Some(agent_cache) = &self.agent_cache {
			let location = Patch::from(location);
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
			Err(error::MyError)
		}
	}
}
