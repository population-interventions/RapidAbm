use std::{cell::RefCell, rc::Rc};

use agent::Agent;

pub fn count_agent_states(agents: &Vec<Rc<RefCell<Agent>>>) -> (u32, u32, u32) {
	let mut healthy: u32 = 0;
	let mut infected: u32 = 0;
	let mut recovered: u32 = 0;

	for agent in agents.iter() {
		if let Some(_) = agent.borrow().infection {
			infected += 1;
		} else if let Some(_) = agent.borrow().previous_infection {
			recovered += 1;
		} else {
			healthy += 1;
		}
	}
	(healthy, infected, recovered)
}
