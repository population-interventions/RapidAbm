use agent::Agent;
use std::cell::RefCell;
use std::rc::Rc;

pub fn count_agent_states(agents: &Vec<Rc<RefCell<Agent>>>) {
	let mut healthy: u32 = 0;
	let mut infected: u32 = 0;
	let mut recovered: u32 = 0;

	for agent in agents.iter() {
		if let Some(_) = agent.borrow().infection {
			infected += 1;
		} else if agent.borrow().immunity > 0.0 {
			recovered += 1;
		} else {
			healthy += 1;
		}
	}

	print!("{}, {}, {}\n", healthy, infected, recovered);
}
