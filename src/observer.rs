use std::{cell::RefCell, rc::Rc};
use std::{error::Error, path::Path};

use agent::Agent;
use infection::InfectStatus;

use csv;
use serde::{Deserialize, Serialize};

use crate::simulation::SimConfig;
use crate::MAX_AGE;

#[derive(Default, Clone, Serialize)]
pub struct DayData {
	pub day: u32,
	pub cur_healthy: u32,
	pub cur_infected: u32,
	pub cur_symptomatic: u32,
	pub cur_recovered: u32,
	pub cur_dead: u32,
	pub cur_noticed: u32,
	pub cur_tracked: u32,
	pub cur_hosp: u32,
	pub cur_icu: u32,
	pub new_infected: u32,
	pub new_symptomatic: u32,
	pub new_recovered: u32,
	pub new_noticed: u32,
	pub new_tracked: u32,
	pub new_hosp: u32,
	pub new_icu: u32,
	pub new_dead: u32,
	pub agg_infected: u32,
	pub agg_symptomatic: u32,
	pub agg_recovered: u32,
	pub agg_noticed: u32,
	pub agg_tracked: u32,
	pub agg_hosp: u32,
	pub agg_icu: u32,
	pub agg_dead: u32,
}

#[derive(Default, Clone)]
pub struct CurData {
	pub healthy: u32,
	pub infected: u32,
	pub symptomatic: u32,
	pub recovered: u32,
	pub dead: u32,
	pub noticed: u32,
	pub tracked: u32,
	pub hosp: u32,
	pub icu: u32,
}

impl From<CurData> for DayData {
	fn from(cur: CurData) -> Self {
		DayData {
			cur_healthy: cur.healthy,
			cur_infected: cur.infected,
			cur_symptomatic: cur.symptomatic,
			cur_recovered: cur.recovered,
			cur_dead: cur.dead,
			cur_tracked: cur.tracked,
			cur_hosp: cur.hosp,
			cur_icu: cur.icu,
			..DayData::default()
		}
	}
}

impl DayData {
	pub fn new(day: u32) -> DayData {
		DayData {
			day: day + 1, // Data in day n+1 is for events that happened in day n.
			..DayData::default()
		}
	}

	pub fn merge_with_cur_data(mut self: Self, cur: CurData) -> Self {
		self.cur_healthy = cur.healthy;
		self.cur_infected = cur.infected;
		self.cur_symptomatic = cur.symptomatic;
		self.cur_recovered = cur.recovered;
		self.cur_dead = cur.dead;
		self.cur_noticed = cur.noticed;
		self.cur_tracked = cur.tracked;
		self.cur_hosp = cur.hosp;
		self.cur_icu = cur.icu;
		self
	}

	pub fn increment_aggregates(self: &mut Self, previous: &Self) {
		self.agg_infected = previous.agg_infected + self.new_infected;
		self.agg_symptomatic = previous.agg_symptomatic + self.new_symptomatic;
		self.agg_recovered = previous.agg_recovered + self.new_recovered;
		self.agg_dead = previous.agg_dead + self.new_dead;
		self.agg_noticed = previous.agg_noticed + self.new_noticed;
		self.agg_tracked = previous.agg_tracked + self.new_tracked;
		self.agg_hosp = previous.agg_hosp + self.new_hosp;
		self.agg_icu = previous.agg_icu + self.new_icu;
	}
}

// daily_data holds the data as follows:
// - The simulation starts on day 0. Day 0 is the first day.
// - A cur_* field is the value at the _start_ of the day
// - A new_* field is the number of events since the start of the _previous_ day.
// - An agg_* field is the sum of the corresponding new_* field for all days.
// Technically daily_data is updated at the _end_ of each day by adding the day index of the
// next day. This means that its length is one more than the number of days in the simulation.
pub struct Observer {
	daily_data: Vec<DayData>,
	events_today: DayData,
}

pub fn get_current_agent_states(agents: &Vec<Rc<RefCell<Agent>>>) -> CurData {
	let mut data = CurData::default();

	for agent in agents.iter() {
		let agent_borrow = agent.borrow();
		if agent_borrow.dead {
			data.dead += 1;
		} else if let Some(infection) = &agent_borrow.infection {
			data.infected += 1;
			if infection.is_symptomatic {
				data.symptomatic += 1;
			}
			if infection.status >= InfectStatus::Noticed {
				data.noticed += 1;
			}
			if infection.status >= InfectStatus::Tracked {
				data.tracked += 1;
			}
			if infection.status >= InfectStatus::Hospitalised {
				data.hosp += 1;
			}
			if infection.status >= InfectStatus::Icu {
				data.icu += 1;
			}
		} else if let Some(_) = agent_borrow.previous_infection {
			data.recovered += 1;
		} else {
			data.healthy += 1;
		}
	}
	data
}

impl Observer {
	pub fn new(agents: &Vec<Rc<RefCell<Agent>>>) -> Observer {
		let day = 0;
		let mut daily_data = Vec::new();
		daily_data.push(DayData::from(get_current_agent_states(agents)));
		Observer {
			daily_data: daily_data,
			events_today: DayData::new(day),
		}
	}

	pub fn infection_event(self: &mut Self, is_symptomatic: bool) {
		self.events_today.new_infected += 1;
		if is_symptomatic {
			self.events_today.new_symptomatic += 1;
		}
	}

	pub fn infection_end_event(self: &mut Self, died: bool) {
		if died {
			self.events_today.new_dead += 1;
		} else {
			self.events_today.new_recovered += 1;
		}
	}

	pub fn infection_status_change_event(
		self: &mut Self,
		old_status: &InfectStatus,
		new_status: &InfectStatus,
	) {
		// There must be a nicer way to do this...
		match new_status {
			InfectStatus::Noticed => self.events_today.new_noticed += 1,
			InfectStatus::Tracked => {
				self.events_today.new_tracked += 1;
				if old_status < &InfectStatus::Noticed {
					self.events_today.new_noticed += 1;
				}
			}
			InfectStatus::Hospitalised => {
				self.events_today.new_hosp += 1;
				if old_status < &InfectStatus::Noticed {
					self.events_today.new_noticed += 1;
				}
				if old_status < &InfectStatus::Tracked {
					self.events_today.new_tracked += 1;
				}
			}
			InfectStatus::Icu => {
				self.events_today.new_icu += 1;
				if old_status < &InfectStatus::Noticed {
					self.events_today.new_noticed += 1;
				}
				if old_status < &InfectStatus::Tracked {
					self.events_today.new_tracked += 1;
				}
				if old_status < &InfectStatus::Hospitalised {
					self.events_today.new_hosp += 1;
				}
			}
			InfectStatus::Unknown => panic!(), // Status cannot be updated to unknown.
		}
	}

	pub fn get_current_status(self: &Self) -> &DayData {
		&self.daily_data.last().unwrap()
	}

	pub fn update(self: &mut Self, day: u32, agents: &Vec<Rc<RefCell<Agent>>>) {
		let mut day_data = self
			.events_today
			.clone()
			.merge_with_cur_data(get_current_agent_states(agents));
		day_data.increment_aggregates(self.daily_data.last().unwrap());
		self.daily_data.push(day_data);
		self.events_today = DayData::new(day);
	}

	pub fn write_output(self: &Self, config: &SimConfig) -> Result<(), Box<dyn Error>> {
		if let Some(output_file) = &config.output_file {
			let mut writer = csv::Writer::from_path(&**output_file)?;
			for line in self.daily_data.iter() {
				writer.serialize(&line);
			}
		}
		Ok(())
	}
}
