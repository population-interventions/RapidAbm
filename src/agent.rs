use world::World;
use world::Location;
use std::rc::Rc;
use std::cell::RefCell;

pub struct Agent {
	world: Rc<RefCell<World>>,
	location: Location,
	speed: f64,
}

impl core::fmt::Debug for Agent {
	fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		print!("{:?}", self.location);
		Ok(())
	}
}

impl Agent {
	pub fn init_agent(world: Rc<RefCell<World>>) -> Agent {
		let loc = world.borrow_mut().sample_location();
		Agent {
			world: world,
			location: loc,
			speed: 4.0,
		}
	}

	pub fn do_move(self: &mut Self) {
		self.location = self.world.borrow_mut().move_in_random_direction(&self.location, &self.speed);
	}
}
