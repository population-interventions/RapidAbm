use std::cell::RefCell;
use std::rc::Rc;
use world::Location;
use world::World;

pub struct Agent {
	pub agent_id: u32,
	world: Rc<RefCell<World>>,
	pub location: Location,
	speed: f64,
}

impl core::fmt::Debug for Agent {
	fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		print!("{:?}\n", self.location);
		Ok(())
	}
}

impl Agent {
	pub fn init_agent(world: Rc<RefCell<World>>, agent_id: u32) -> Agent {
		let loc = world.borrow_mut().sample_location();
		Agent {
			agent_id: agent_id,
			world: world,
			location: loc,
			speed: 4.0,
		}
	}

	pub fn do_move(self: &mut Self) {
		self.location = self
			.world
			.borrow_mut()
			.move_in_random_direction(&self.location, &self.speed);
	}
}
