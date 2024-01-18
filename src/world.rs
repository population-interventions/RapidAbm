use std::collections::{HashMap, HashSet};
use std::{cell::Ref, cell::RefCell, convert::AsRef, error::Error, rc::Rc, slice::Iter};

use agent::{Agent, WorkType};
use error;
use simulation::SimConfig;

use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};

#[derive(Debug, PartialEq, Clone)]
pub struct Location {
	pub x: f64,
	pub y: f64,
}
#[derive(Debug, PartialEq, std::cmp::Eq, Hash, Clone)]
pub struct Patch {
	x: u32,
	y: u32,
}

pub struct DistSearchable {
	items: HashMap<Patch, HashSet<Patch>>,
	resolution: u32,
	leeway: f64,
}

impl DistSearchable {
	pub fn new(resolution: u32) -> Self {
		DistSearchable {
			items: HashMap::<Patch, HashSet::<Patch>>::new(),
			resolution: resolution,
			leeway: (resolution as f64) * 0.77,
		}
	}

	pub fn insert(self: &mut Self, patch: Patch) {
		let mut quad = patch.clone();
		quad.x = quad.x - (quad.x % self.resolution) + self.resolution / 2;
		quad.y = quad.y - (quad.y % self.resolution) + self.resolution / 2;
		
		let items_in_quad = self
			.items
			.entry(quad)
			.or_insert(HashSet::new());
		items_in_quad.insert(patch);
	}

	pub fn get_nearby(self: &Self, world: &World, origin: &Patch, radius: f64) -> Vec<Patch> {
		let mut nearby: Vec<Patch> = Vec::new();
		for (quad, set) in self.items.iter() {
			if world.distance(origin, &quad) <= radius + self.leeway {
				for patch in set.iter() {
					if world.distance(origin, &patch) <= radius {
						nearby.push(patch.clone());
					}
				}
			}
		}
		nearby
	}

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

impl From<&Patch> for Location {
	fn from(patch: &Patch) -> Self {
		Location {
			x: patch.x as f64 + 0.5,
			y: patch.y as f64 + 0.5,
		}
	}
}

pub struct World {
	pub width: u32,
	pub height: u32,
	pub rng: StdRng,
	infected_cache: HashMap<Patch, HashSet<u32>>,
	infected_house_cache: HashMap<u32, HashSet<u32>>,
	//infected_cache_array: [HashSet<u32>; (MAX_DIMENSION * MAX_DIMENSION) as usize],
	//infected_house_cache_array: [HashSet<u32>; MAX_HOUSEHOLDS as usize],
	pub agents_ordered: Vec<Rc<RefCell<Agent>>>,
	gather_location_vector: Vec<Patch>,
	gather_locations: DistSearchable,
	workplaces: DistSearchable,
	essential_workplaces: DistSearchable,
	schools: DistSearchable,
	previously_used_patches: HashSet<Patch>,
}

impl World {
	pub fn init_world(config: &SimConfig, rng: StdRng) -> Result<World, Box<dyn Error>> {
		let mut world = World {
			width: config.world_width,
			height: config.world_height,
			rng: rng,
			infected_cache: HashMap::new(),
			infected_house_cache: HashMap::new(),
			//infected_cache_array: [(); (MAX_DIMENSION * MAX_DIMENSION) as usize].map(|_| HashSet::new()),
			//infected_house_cache_array: [(); MAX_HOUSEHOLDS as usize].map(|_| HashSet::new()),
			agents_ordered: Vec::new(),
			gather_location_vector: Vec::<Patch>::new(),
			gather_locations: DistSearchable::new(16),
			workplaces: DistSearchable::new(16),
			essential_workplaces: DistSearchable::new(16),
			schools: DistSearchable::new(16),
			previously_used_patches: HashSet::<Patch>::new(),
		};
		for _i in 0..config.gather_location_count {
			let free_patch = world.sample_and_use_unused_patch()?;
			world.gather_locations.insert(free_patch.clone());
			world.gather_location_vector.push(free_patch);
		}
		for _i in 0..config.work_location_count {
			let free_patch = world.sample_and_use_unused_patch()?;
			world.workplaces.insert(free_patch);
		}
		for _i in 0..config.essential_location_count {
			let free_patch = world.sample_and_use_unused_patch()?;
			world.essential_workplaces.insert(free_patch);
		}
		for _i in 0..config.school_location_count {
			let free_patch = world.sample_and_use_unused_patch()?;
			world.schools.insert(free_patch);
		}
		Ok(world)
	}

	pub fn set_agents_ordered(self: &mut Self, agents_ordered: Vec<Rc<RefCell<Agent>>>) {
		self.agents_ordered = agents_ordered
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

	pub fn update_infection_caches(self: &mut Self, agent: &mut Agent, day: i32) {
		let mut add_infection = false;
		let mut remove_infection = false;
		if let Some(infection) = &mut agent.infection {
			if agent.in_infect_cache {
				if !infection.has_any_chance_of_infection(day) {
					remove_infection = true;
				}
			} else {
				if infection.has_any_chance_of_infection(day) {
					add_infection = true;
				}
			}
		} else if agent.in_infect_cache {
			remove_infection = true;
		}

		if add_infection || remove_infection {
			let patch = Patch::from(&agent.location);
			let agents_at_loc = self.infected_cache.entry(patch.clone()).or_insert(HashSet::new());
			let agents_in_house = self
				.infected_house_cache
				.entry(agent.home_id)
				.or_insert(HashSet::new());

			if add_infection {
				agents_at_loc.insert(agent.agent_id);
				agents_in_house.insert(agent.agent_id);
				agent.in_infect_cache = true;
			} else if remove_infection {
				agents_at_loc.remove(&agent.agent_id);
				agents_in_house.remove(&agent.agent_id);
				if agents_at_loc.is_empty() {
					self.infected_cache.remove(&patch);
				}
				if agents_in_house.is_empty() {
					self.infected_house_cache.remove(&agent.home_id);
				}
				agent.in_infect_cache = false;
			}
		}
		//print!("{:?}, {:?}, {:?}\n", agent.infection.is_some(), add_infection, remove_infection);
	}

	pub fn update_agent_location(self: &mut Self, agent: &mut Agent, location: Location) {
		if agent.infection.is_none() {
			agent.location = location;
			return;
		}
		let old_patch = Patch::from(&agent.location);
		let new_patch = Patch::from(&location);
		agent.location = location;
		if old_patch == new_patch {
			return;
		}
		if agent.in_infect_cache {
			let agents_at_loc = self.infected_cache.entry(old_patch.clone()).or_insert(HashSet::new());
			agents_at_loc.remove(&agent.agent_id);
			if agents_at_loc.is_empty() {
				self.infected_cache.remove(&old_patch);
			}
			let agents_at_loc = self.infected_cache.entry(new_patch).or_insert(HashSet::new());
			agents_at_loc.insert(agent.agent_id);
		}
	}

	pub fn distance(self: &Self, p1: &Patch, p2: &Patch) -> f64 {
		let mut x = if p1.x > p2.x { p1.x - p2.x } else { p2.x - p1.x };
		let mut y = if p1.y > p2.y { p1.y - p2.y } else { p2.y - p1.y };
		if x > self.width / 2 {
			x = self.width - x;
		}
		if y > self.height / 2 {
			y = self.height - y;
		}
		let x = f64::from(x);
		let y = f64::from(y);
		(x * x + y * y).sqrt()
	}

	pub fn get_nearby_gather_location(self: &mut Self, origin: &Patch, radius: f64) -> Option<Patch> {
		let nearby = self.gather_locations.get_nearby(self, &origin, radius);
		nearby.choose(&mut self.rng).to_owned().cloned()
	}


	pub fn get_any_gather_location(self: &mut Self) -> Option<Patch> {
		self.gather_location_vector
			.choose(&mut self.rng)
			.to_owned()
			.cloned()
	}

	pub fn get_workplace(
		self: &mut Self,
		work_type: &WorkType,
		origin: &Patch,
		radius: f64,
	) -> Option<Patch> {
		// TODO put a quadtree in this or something because it is very slow.
		let locations = match work_type {
			WorkType::Essential => &self.essential_workplaces,
			WorkType::Gather => &self.gather_locations,
			WorkType::Student => &self.schools,
			WorkType::Worker => &self.workplaces,
			WorkType::None => &self.gather_locations, // Not strictly correct
		};
		let nearby = locations.get_nearby(self, &origin, radius);
		//print!("{:?}\n", nearby.len());
		nearby.choose(&mut self.rng).to_owned().cloned()
	}

	pub fn get_infected_agent_ids_at_location<'a>(
		self: &'a Self,
		location: &Location,
	) -> Option<impl Iterator<Item = &u32>> {
		let patch = Patch::from(location);
		match self.infected_cache.get(&patch) {
			Some(set) => Some(set.iter()),
			None => None,
		}
	}

	pub fn get_infected_agent_ids_in_house<'a>(
		self: &'a Self,
		house_id: u32,
	) -> Option<impl Iterator<Item = &u32>> {
		match self.infected_house_cache.get(&house_id) {
			Some(set) => Some(set.iter()),
			None => None,
		}
	}

	// This function wants a gurantee that self.agents_ordered lives longer than the
	// closure, but I don't know how to tell it that.
	//pub fn get_infected_agents_at_location<'a>(
	//	self: &'a Self,
	//	location: &Location,
	//) -> Option<impl Iterator<Item = Ref<'a, Agent>> + 'a> {
	//	let patch = Patch::from(location);
	//	match self.infected_cache.get(&patch) {
	//		Some(set) => Some(set.iter().map(|agent_id| -> Ref<'a, Agent> {
	//			self.agents_ordered.get(*agent_id as usize).unwrap().borrow()
	//		})),
	//		None => None,
	//	}
	//}
}
