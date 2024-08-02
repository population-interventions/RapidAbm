use ahash::{AHasher, RandomState};
use std::collections::{HashMap, HashSet};
use std::{cell::RefCell, error::Error, rc::Rc};

use agent::{Agent, WorkType};
use error;
use simulation::SimConfig;

use rand::{rngs::StdRng, Rng};

use MAKE_CONTACT_MATRIX;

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

pub struct UsageTracker {
	width: u32,
	height: u32,
	used_patches: HashSet<Patch, RandomState>,
	location_grids: Vec<LocationGrid>,
}

impl UsageTracker {
	pub fn new(width: u32, height: u32) -> Self {
		UsageTracker {
			width: width,
			height: height,
			used_patches: HashSet::default(),
			location_grids: Vec::new(),
		}
	}

	pub fn occupied(self: &Self, patch: &Patch) -> bool {
		for grid in self.location_grids.iter() {
			if grid.at_location(patch) {
				return true;
			}
		}
		self.used_patches.contains(&patch)
	}

	pub fn add_grid(self: &mut Self, grid: &LocationGrid) {
		self.location_grids.push(grid.clone());
	}

	pub fn add_patch(self: &mut Self, patch: &Patch) {
		self.used_patches.insert(patch.clone());
	}

	pub fn get_and_use_free_patch(
		self: &mut Self,
		rng: &mut StdRng,
	) -> Result<Patch, Box<error::ModelSpecError>> {
		let mut new_patch = Patch { x: 0, y: 0 };
		for _i in 0..20_000 {
			new_patch.x = rng.gen_range(0..self.width);
			new_patch.y = rng.gen_range(0..self.height);

			if !self.occupied(&new_patch) {
				self.add_patch(&new_patch);
				return Ok(new_patch);
			}
		}
		Err(Box::new(error::ModelSpecError {
			source: String::from("could not find space for houses"),
		}))
	}
}

#[derive(Default, Debug, PartialEq, Clone)]
pub struct LocationGrid {
	world_width: u32,
	world_height: u32,
	period_x: u32,
	period_y: u32,
	size_x: u32,
	size_y: u32,
	offset_x: u32,
	offset_y: u32,
}

impl LocationGrid {
	pub fn new(
		count: u32,
		world_width: u32,
		world_height: u32,
		used_patches: &mut UsageTracker,
		rng: &mut StdRng,
	) -> Result<Self, Box<error::ModelSpecError>> {
		let grid_size = f64::floor(f64::sqrt(count as f64) + 0.5) as u32;
		let period_x = world_width / grid_size;
		let period_y = world_height / grid_size;
		let (offset_x, offset_y) = {
			let mut new_patch = Patch { x: 0, y: 0 };
			let mut found = false;
			for _i in 0..100 {
				new_patch.x = rng.gen_range(0..period_x);
				new_patch.y = rng.gen_range(0..period_y);
				if !used_patches.occupied(&new_patch) {
					found = true;
					break;
				}
			}
			if !found {
				return Err(Box::new(error::ModelSpecError {
					source: String::from("could not find space for houses"),
				}));
			}
			(new_patch.x, new_patch.y)
		};

		let grid = LocationGrid {
			world_width: world_width,
			world_height: world_height,
			period_x: period_x,
			period_y: period_y,
			size_x: grid_size,
			size_y: grid_size,
			offset_x: offset_x,
			offset_y: offset_y,
		};
		used_patches.add_grid(&grid);
		Ok(grid)
	}

	pub fn at_location(self: &Self, patch: &Patch) -> bool {
		let norm_x = patch.x % self.period_x;
		let norm_y = patch.y % self.period_y;
		norm_x == self.offset_x && norm_y == self.offset_y
	}

	pub fn get_random_nearby(self: &Self, origin: &Patch, radius: f64, rng: &mut StdRng) -> Option<Patch> {
		let cx = ((origin.x + self.period_x / 2) / self.period_x) as i32;
		let cy = ((origin.y + self.period_y / 2) / self.period_y) as i32;
		let ex = ((radius as u32) / self.period_x) as i32;
		let ey = ((radius as u32) / self.period_y) as i32;
		let rx = rng
			.gen_range((cx - ex)..(cx - ex + 1))
			.rem_euclid(self.size_x as i32) as u32;
		let ry = rng
			.gen_range((cy - ey)..(cy - ey + 1))
			.rem_euclid(self.size_y as i32) as u32;
		//print!("{:?}, {:?}\n", rx, ry);
		Some(Patch {
			x: rx * self.period_x + self.offset_x,
			y: ry * self.period_y + self.offset_y,
		})
	}

	pub fn get_random_global(self: &Self, rng: &mut StdRng) -> Option<Patch> {
		Some(Patch {
			x: rng.gen_range(0..self.size_x) * self.period_x + self.offset_x,
			y: rng.gen_range(0..self.size_y) * self.period_y + self.offset_y,
		})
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
	infected_cache: HashMap<Patch, HashSet<u32, RandomState>, RandomState>,
	infected_house_cache: HashMap<u32, HashSet<u32, RandomState>, RandomState>,
	pub agent_cache: Option<HashMap<Patch, HashSet<u32, RandomState>, RandomState>>,
	pub agent_house_cache: Option<HashMap<u32, HashSet<u32, RandomState>, RandomState>>,
	pub agents_ordered: Vec<Rc<RefCell<Agent>>>,
	gather_locations: LocationGrid,
	workplaces: LocationGrid,
	essential_workplaces: LocationGrid,
	schools: LocationGrid,
	usage_tracker: UsageTracker,
}

impl World {
	pub fn init_world(config: &SimConfig, mut rng: StdRng) -> Result<World, Box<dyn Error>> {
		let mut usage_tracker = UsageTracker::new(config.world.world_width, config.world.world_height);
		let gather_locations = LocationGrid::new(
			config.world.gather_location_count,
			config.world.world_width,
			config.world.world_height,
			&mut usage_tracker,
			&mut rng,
		)?;
		let workplaces = LocationGrid::new(
			config.world.work_location_count,
			config.world.world_width,
			config.world.world_height,
			&mut usage_tracker,
			&mut rng,
		)?;
		let essential_workplaces = LocationGrid::new(
			config.world.essential_location_count,
			config.world.world_width,
			config.world.world_height,
			&mut usage_tracker,
			&mut rng,
		)?;
		let schools = LocationGrid::new(
			config.world.school_location_count,
			config.world.world_width,
			config.world.world_height,
			&mut usage_tracker,
			&mut rng,
		)?;
		let world = World {
			width: config.world.world_width,
			height: config.world.world_height,
			rng: rng,
			infected_cache: HashMap::default(),
			infected_house_cache: HashMap::default(),
			agent_cache: if MAKE_CONTACT_MATRIX {
				Some(HashMap::default())
			} else {
				None
			},
			agent_house_cache: if MAKE_CONTACT_MATRIX {
				Some(HashMap::default())
			} else {
				None
			},
			agents_ordered: Vec::new(),
			gather_locations: gather_locations,
			workplaces: workplaces,
			essential_workplaces: essential_workplaces,
			schools: schools,
			usage_tracker: usage_tracker,
		};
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
		self.usage_tracker.get_and_use_free_patch(&mut self.rng)
	}

	pub fn move_in_random_direction(self: &mut Self, loc: &Location, max_distance: &f64) -> Location {
		let distance = self.rng.gen::<f64>() * max_distance;
		let angle = self.rng.gen::<f64>() * std::f64::consts::PI;
		Location {
			x: (loc.x + distance * angle.cos()).rem_euclid(f64::from(self.width)),
			y: (loc.y + distance * angle.sin()).rem_euclid(f64::from(self.height)),
		}
	}

	pub fn get_random_point_in_radius(self: &mut Self, loc: &Location, max_distance: &f64) -> Location {
		let draw = self.rng.gen::<f64>();
		let distance = draw * draw * max_distance;
		let angle = self.rng.gen::<f64>() * std::f64::consts::PI;
		Location {
			x: (loc.x + distance * angle.cos()).rem_euclid(f64::from(self.width)),
			y: (loc.y + distance * angle.sin()).rem_euclid(f64::from(self.height)),
		}
	}

	pub fn update_infection_caches(self: &mut Self, agent: &mut Agent) {
		let mut add_infection = false;
		let mut remove_infection = false;
		if let Some(infection) = &mut agent.infection {
			if agent.in_infect_cache {
				if !infection.has_any_chance_of_infection() {
					remove_infection = true;
				}
			} else {
				if infection.has_any_chance_of_infection() {
					add_infection = true;
				}
			}
		} else if agent.in_infect_cache {
			remove_infection = true;
		}

		if add_infection || remove_infection {
			let patch = Patch::from(&agent.location);
			let agents_at_loc = self
				.infected_cache
				.entry(patch.clone())
				.or_insert(HashSet::default());
			let agents_in_house = self
				.infected_house_cache
				.entry(agent.home_id)
				.or_insert(HashSet::default());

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

	pub fn add_agent_to_cache(self: &mut Self, agent: &Agent) {
		if !MAKE_CONTACT_MATRIX {
			return;
		}
		let agents_at_loc = self
			.agent_cache
			.as_mut()
			.unwrap()
			.entry(Patch::from(&agent.location))
			.or_insert(HashSet::default());
		agents_at_loc.insert(agent.agent_id);
		let agents_in_house = self
			.agent_house_cache
			.as_mut()
			.unwrap()
			.entry(agent.home_id)
			.or_insert(HashSet::default());
		agents_in_house.insert(agent.agent_id);
	}

	pub fn update_agent_location(self: &mut Self, agent: &mut Agent, location: Location) {
		if agent.infection.is_none() && !MAKE_CONTACT_MATRIX {
			agent.location = location;
			return;
		}
		let old_patch = Patch::from(&agent.location);
		let new_patch = Patch::from(&location);
		agent.location = location;
		if old_patch == new_patch {
			return;
		}
		if MAKE_CONTACT_MATRIX {
			let agents_at_loc = self
				.agent_cache
				.as_mut()
				.unwrap()
				.entry(old_patch.clone())
				.or_insert(HashSet::default());
			agents_at_loc.remove(&agent.agent_id);
			if agents_at_loc.is_empty() {
				self.infected_cache.remove(&old_patch);
			}
			let agents_at_loc = self
				.agent_cache
				.as_mut()
				.unwrap()
				.entry(new_patch.clone())
				.or_insert(HashSet::default());
			agents_at_loc.insert(agent.agent_id);
		}
		if agent.in_infect_cache {
			let agents_at_loc = self
				.infected_cache
				.entry(old_patch.clone())
				.or_insert(HashSet::default());
			agents_at_loc.remove(&agent.agent_id);
			if agents_at_loc.is_empty() {
				self.infected_cache.remove(&old_patch);
			}
			let agents_at_loc = self.infected_cache.entry(new_patch).or_insert(HashSet::default());
			agents_at_loc.insert(agent.agent_id);
		}
	}

	//pub fn distance(self: &Self, p1: &Patch, p2: &Patch) -> f64 {
	//	let mut x = if p1.x > p2.x { p1.x - p2.x } else { p2.x - p1.x };
	//	let mut y = if p1.y > p2.y { p1.y - p2.y } else { p2.y - p1.y };
	//	if x > self.width / 2 {
	//		x = self.width - x;
	//	}
	//	if y > self.height / 2 {
	//		y = self.height - y;
	//	}
	//	let x = f64::from(x);
	//	let y = f64::from(y);
	//	(x * x + y * y).sqrt()
	//}

	pub fn get_nearby_gather_location(self: &mut Self, origin: &Patch, radius: f64) -> Option<Patch> {
		self.gather_locations
			.get_random_nearby(&origin, radius, &mut self.rng)
	}

	pub fn get_any_gather_location(self: &mut Self) -> Option<Patch> {
		self.gather_locations.get_random_global(&mut self.rng)
	}

	pub fn get_workplace(
		self: &mut Self,
		work_type: &WorkType,
		origin: &Patch,
		radius: f64,
	) -> Option<Patch> {
		let locations = match work_type {
			WorkType::Essential => &self.essential_workplaces,
			WorkType::Gather => &self.gather_locations,
			WorkType::Student => &self.schools,
			WorkType::Worker => &self.workplaces,
			WorkType::None => &self.gather_locations, // Not strictly correct
		};
		locations.get_random_nearby(&origin, radius, &mut self.rng)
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
