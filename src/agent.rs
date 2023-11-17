use world;
pub struct Agent {
	location: world::Location,
}

impl core::fmt::Debug for Agent {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		print!("{:?}", self.location);
		Ok(())
	}
}

impl Agent {
	pub fn init_agent(loc: world::Location) -> Agent {
		Agent {
			location: loc,
		}
	}


}
