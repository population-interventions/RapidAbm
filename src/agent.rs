use world;
pub struct Agent {
	loc: world::Location,
}

impl Agent {
	pub fn init_agent(loc: world::Location) -> Agent {
		Agent {
			loc: loc,
		}
	}


}
