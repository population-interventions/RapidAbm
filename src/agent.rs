use infection::Infection;
use rand::{rngs::StdRng, Rng, SeedableRng};
use simulation::SimConfig;
use world::Location;
use world::World;

pub struct Agent {
	pub agent_id: u32,
	pub location: Location,
	pub speed: f64,
	pub infection: Option<Infection>,
	pub immunity: f64,
}

impl core::fmt::Debug for Agent {
	fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		print!("{:?}\n", self.location);
		Ok(())
	}
}

impl Agent {
	pub fn init_agent(world: &mut World, config: &SimConfig, agent_id: u32) -> Agent {
		let loc = world.sample_location();
		Agent {
			agent_id: agent_id,
			location: loc,
			speed: config.agent_speed,
			infection: None,
			immunity: 0.0,
		}
	}

	pub fn set_new_infection(self: &mut Self) {
		self.infection = Some(Infection::init_infection());
	}

	pub fn progress_infection(self: &mut Self) {
		// There should be a way to make progress_disease return the option
		// in a nice way, rather than this hack.
		if let Some(infection) = &mut self.infection {
			if !infection.progress_diease(1) {
				self.infection = None;
				self.immunity = 0.85;
			}
		}
	}

	pub fn do_move(self: &mut Self, world: &mut World) {
		self.location = world.move_in_random_direction(&self.location, &self.speed);
	}

	pub fn recieve_infections(self: &mut Self, world: &World, rng: &mut StdRng) {
		if let Some(_) = self.infection {
			return;
		}
		//let others_here = world.get_other_agents_at_location(&self.location, self.agent_id).unwrap();
		let others_here = world
			.get_agents_at_location(&self.location, self.agent_id)
			.unwrap();
		for other in others_here.iter() {
			// This agent is already mutably borrowing itself.
			if let Ok(agent_borrowed) = other.try_borrow() {
				if let Some(infection) = &agent_borrowed.infection {
					if self.agent_id != other.borrow().agent_id {
						if rng.gen_range(0.0..1.0) < infection.get_infectivity() * (1.0 - self.immunity) {
							self.set_new_infection();
						}
					}
				}
			}
		}
	}
}
