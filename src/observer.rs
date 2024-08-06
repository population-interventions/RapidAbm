use csv;
use serde::Serialize;
use std::error::Error;
use std::{cell::RefCell, fs, path, rc::Rc};

use crate::{MAKE_CONTACT_MATRIX, MAX_AGE};
use agent::Agent;
use infection::InfectStatus;
use policy::Policy;
use simulation::Simulation;
use util;
use vaccine::VaccineRollout;
use world::World;

use crate::simulation::SimConfig;

#[derive(Default, Clone, Serialize)]
pub struct DayData {
	pub day: i32,
	pub stage: u32,
	pub cur_healthy: u32,
	pub cur_infected: u32,
	pub cur_initial_infected: u32,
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

#[derive(Clone)]
pub struct AgeAggregates {
	pub agg_infected: [u32; MAX_AGE as usize],
	pub agg_symptomatic: [u32; MAX_AGE as usize],
	pub agg_recovered: [u32; MAX_AGE as usize],
	pub agg_noticed: [u32; MAX_AGE as usize],
	pub agg_tracked: [u32; MAX_AGE as usize],
	pub agg_hosp: [u32; MAX_AGE as usize],
	pub agg_icu: [u32; MAX_AGE as usize],
	pub agg_dead: [u32; MAX_AGE as usize],
}

impl AgeAggregates {
	pub fn new() -> AgeAggregates {
		AgeAggregates {
			agg_infected: [0; MAX_AGE as usize],
			agg_symptomatic: [0; MAX_AGE as usize],
			agg_recovered: [0; MAX_AGE as usize],
			agg_noticed: [0; MAX_AGE as usize],
			agg_tracked: [0; MAX_AGE as usize],
			agg_hosp: [0; MAX_AGE as usize],
			agg_icu: [0; MAX_AGE as usize],
			agg_dead: [0; MAX_AGE as usize],
		}
	}

	pub fn write_age_output(self: &Self, config: &SimConfig, day: u32) -> Result<(), Box<dyn Error>> {
		Ok(())
	}
}

#[derive(Default, Clone)]
pub struct CurData {
	pub healthy: u32,
	pub infected: u32,
	pub initial_infected: u32,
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
			cur_initial_infected: cur.initial_infected,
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
	pub fn new() -> DayData {
		DayData { ..DayData::default() }
	}

	pub fn merge_with_cur_data(mut self: Self, cur: CurData) -> Self {
		self.cur_healthy = cur.healthy;
		self.cur_infected = cur.infected;
		self.cur_initial_infected = cur.initial_infected;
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

#[derive(Default, Clone, Serialize)]
pub struct OutEntry {
	pub source: String,
	pub id: i32,
	pub param: String,
	pub value: f64,
}

impl OutEntry {
	pub fn new(source: &str, id: i32, param: &str, value: f64) -> OutEntry {
		OutEntry {
			source: String::from(source),
			id,
			param: String::from(param),
			value,
		}
	}
}

pub struct Observer {
	daily_data: Vec<DayData>,
	events_today: DayData,
	age_aggregates: Box<AgeAggregates>,
	next_age_out_day: Option<u32>,
	community_contact: Option<Box<[[f64; MAX_AGE as usize]; MAX_AGE as usize]>>,
	house_contact: Option<Box<[[f64; MAX_AGE as usize]; MAX_AGE as usize]>>,
	total_contact: Option<Box<[[f64; MAX_AGE as usize]; MAX_AGE as usize]>>,
}

pub fn get_current_agent_states(agents: &Vec<Rc<RefCell<Agent>>>) -> CurData {
	let mut data = CurData::default();

	for agent in agents.iter() {
		let agent_borrow = agent.borrow();
		if agent_borrow.dead {
			data.dead += 1;
		} else if let Some(infection) = &agent_borrow.infection {
			data.infected += 1;
			if infection.start_day <= 0 {
				data.initial_infected += 1;
			}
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

impl<'a> Observer {
	pub fn new(config: &SimConfig, agents: &Vec<Rc<RefCell<Agent>>>, policy: &Policy) -> Observer {
		let mut daily_data = Vec::new();
		let mut init_data = DayData::from(get_current_agent_states(agents));
		init_data.stage = policy.current_stage_index;
		init_data.day = -1;
		daily_data.push(init_data);
		let next_age_out_day: Option<u32> = if let Some(out_age_days) = &config.output.age_output_days {
			out_age_days.get(0).copied()
		} else {
			None
		};
		Observer {
			daily_data: daily_data,
			events_today: DayData::new(),
			age_aggregates: Box::new(AgeAggregates::new()),
			next_age_out_day: next_age_out_day,
			house_contact: if MAKE_CONTACT_MATRIX {
				Some(Box::new([[0.0; MAX_AGE as usize]; MAX_AGE as usize]))
			} else {
				None
			},
			community_contact: if MAKE_CONTACT_MATRIX {
				Some(Box::new([[0.0; MAX_AGE as usize]; MAX_AGE as usize]))
			} else {
				None
			},
			total_contact: if MAKE_CONTACT_MATRIX {
				Some(Box::new([[0.0; MAX_AGE as usize]; MAX_AGE as usize]))
			} else {
				None
			},
		}
	}

	pub fn new_fake() -> Observer {
		Observer {
			daily_data: Vec::new(),
			events_today: DayData::new(),
			age_aggregates: Box::new(AgeAggregates::new()),
			next_age_out_day: None,
			house_contact: None,
			community_contact: None,
			total_contact: None,
		}
	}

	pub fn infection_event(self: &mut Self, age: u32, is_symptomatic: bool) {
		self.events_today.new_infected += 1;
		self.age_aggregates.agg_infected[age as usize] += 1;
		if is_symptomatic {
			self.events_today.new_symptomatic += 1;
			self.age_aggregates.agg_symptomatic[age as usize] += 1;
		}
	}

	pub fn infection_end_event(self: &mut Self, age: u32, died: bool) {
		if died {
			self.events_today.new_dead += 1;
			self.age_aggregates.agg_dead[age as usize] += 1;
		} else {
			self.events_today.new_recovered += 1;
		}
	}

	pub fn infection_status_change_event(self: &mut Self, age: u32, old_status: &InfectStatus, new_status: &InfectStatus) {
		// There must be a nicer way to do this...
		match new_status {
			InfectStatus::Noticed => {
				self.events_today.new_noticed += 1;
				self.age_aggregates.agg_noticed[age as usize] += 1;
			}
			InfectStatus::Tracked => {
				self.events_today.new_tracked += 1;
				self.age_aggregates.agg_tracked[age as usize] += 1;
				if old_status < &InfectStatus::Noticed {
					self.events_today.new_noticed += 1;
					self.age_aggregates.agg_noticed[age as usize] += 1;
				}
			}
			InfectStatus::Hospitalised => {
				self.events_today.new_hosp += 1;
				self.age_aggregates.agg_hosp[age as usize] += 1;
				if old_status < &InfectStatus::Noticed {
					self.events_today.new_noticed += 1;
					self.age_aggregates.agg_noticed[age as usize] += 1;
				}
				if old_status < &InfectStatus::Tracked {
					self.events_today.new_tracked += 1;
					self.age_aggregates.agg_tracked[age as usize] += 1;
				}
			}
			InfectStatus::Icu => {
				self.events_today.new_icu += 1;
				self.age_aggregates.agg_icu[age as usize] += 1;
				if old_status < &InfectStatus::Noticed {
					self.events_today.new_noticed += 1;
					self.age_aggregates.agg_noticed[age as usize] += 1;
				}
				if old_status < &InfectStatus::Tracked {
					self.events_today.new_tracked += 1;
					self.age_aggregates.agg_tracked[age as usize] += 1;
				}
				if old_status < &InfectStatus::Hospitalised {
					self.events_today.new_hosp += 1;
					self.age_aggregates.agg_hosp[age as usize] += 1;
				}
			}
			InfectStatus::Unknown => panic!(), // Status cannot be updated to unknown.
		}
	}

	pub fn get_current_status(self: &Self) -> &DayData {
		&self.daily_data.last().unwrap()
	}

	fn get_file_writer(file: &Box<path::PathBuf>, config: &SimConfig) -> Result<csv::Writer<fs::File>, Box<dyn Error>> {
		let out_file = config.out_path.join(&**file);
		if let Some(parent) = out_file.parent() {
			std::fs::create_dir_all(parent)?;
		}
		Ok(csv::Writer::from_path(&out_file)?)
	}

	fn get_file_writer_str(file_str: &str, config: &SimConfig) -> Result<csv::Writer<fs::File>, Box<dyn Error>> {
		Self::get_file_writer(&Box::new(path::PathBuf::from(&file_str)), config)
	}

	fn output_init_vaccine(agents: &Vec<Rc<RefCell<Agent>>>, config: &SimConfig) -> Result<(), Box<dyn Error>> {
		let mut counts = [[0.0; 6]; 5];
		let mut min_day = 2000;
		for agent in agents {
			let agent = agent.borrow();
			let day = if let Some(vac) = &agent.vaccination {
				-vac.start_day as u32
			} else {
				1999
			};
			if day < min_day {
				min_day = day;
			}
		}
		for agent in agents {
			let agent = agent.borrow();
			let age = agent.person_type.age;
			let age_cat = if age < 5 {
				0
			} else if age < 15 {
				1
			} else if age < 50 {
				2
			} else if age < 65 {
				3
			} else {
				4
			};
			let day = if let Some(vac) = &agent.vaccination {
				-vac.start_day as u32
			} else {
				1999
			};
			let year = if day < min_day + 150 {
				0
			} else if day < min_day + 150 + 1 * 365 {
				1
			} else if day < min_day + 150 + 2 * 365 {
				2
			} else if day < min_day + 150 + 3 * 365 {
				3
			} else if day < min_day + 150 + 4 * 365 {
				4
			} else {
				5
			};
			counts[age_cat][year] += 1.0;
		}
		let mut writer = Self::get_file_writer_str("init_vaccine.csv", &config)?;
		for line in counts.iter() {
			let sum: f64 = line.iter().sum();
			writer.serialize::<Vec<f64>>(line.iter().map(|x| x / sum).collect())?;
		}
		Ok(())
	}

	pub fn output_vervose_init(state: &Simulation) -> Result<(), Box<dyn Error>> {
		let mut writer = Self::get_file_writer_str("init_state.csv", &state.config)?;

		writer.serialize(OutEntry::new(
			"project",
			0,
			"VE against death",
			util::ln_odds_to_pr(state.vaccine_schedule.vaccine_types[0].fatality),
		))?;
		writer.serialize(OutEntry::new(
			"project",
			0,
			"Waning OR per 100 days",
			f64::exp(state.vaccine_schedule.vaccine_types[0].fatality_wane * 100.0),
		))?;

		let disease_states = state.infection_selector.write_init_state();
		for line in disease_states.iter() {
			writer.serialize(line)?;
		}
		let vaccine_states = state.vaccine_schedule.write_init_state();
		for line in vaccine_states.iter() {
			writer.serialize(line)?;
		}
		Ok(())
	}

	pub fn init_output(self: &Self, state: &Simulation) -> Result<(), Box<dyn Error>> {
		if state.config.output.output_init_vaccine {
			Self::output_init_vaccine(&state.agents, &state.config)?;
		}
		if state.config.output.output_verbose_init {
			Self::output_vervose_init(&state)?;
		}
		Ok(())
	}

	pub fn update_contact_matrix(self: &mut Self, agents: &Vec<Rc<RefCell<Agent>>>, world: &World) {
		let mut total_pop = [0; MAX_AGE as usize];
		let mut community_contact = [[0.0; MAX_AGE as usize]; MAX_AGE as usize];
		if let Some(agent_cache) = &world.agent_cache {
			for (_patch, agent_id_list) in agent_cache.iter() {
				let mut present = [0; MAX_AGE as usize];
				for agent_id in agent_id_list.iter() {
					if let Some(agent) = world.agents_ordered.get(*agent_id as usize) {
						let agent = agent.borrow();
						present[agent.person_type.age as usize] += 1;
						total_pop[agent.person_type.age as usize] += 1;
					}
				}
				for i in 0..MAX_AGE as usize {
					for j in 0..MAX_AGE as usize {
						community_contact[i][j] += (present[i] * present[j]) as f64;
						if i == j {
							community_contact[i][j] -= present[i] as f64;
						}
					}
				}
			}
		}
		let mut house_contact = [[0.0; MAX_AGE as usize]; MAX_AGE as usize];
		if let Some(agent_house_cache) = &world.agent_house_cache {
			for (_house_id, agent_id_list) in agent_house_cache.iter() {
				let mut present = [0; MAX_AGE as usize];
				for agent_id in agent_id_list.iter() {
					if let Some(agent) = world.agents_ordered.get(*agent_id as usize) {
						let agent = agent.borrow();
						present[agent.person_type.age as usize] += 1;
					}
				}
				for i in 0..MAX_AGE as usize {
					for j in 0..MAX_AGE as usize {
						house_contact[i][j] += (present[i] * present[j]) as f64;
						if i == j {
							house_contact[i][j] -= present[i] as f64;
						}
					}
				}
			}
		}
		for i in 0..MAX_AGE as usize {
			for j in 0..MAX_AGE as usize {
				if total_pop[i] > 0 {
					self.community_contact.as_deref_mut().unwrap()[i][j] += community_contact[i][j] / total_pop[i] as f64;
					self.house_contact.as_deref_mut().unwrap()[i][j] += house_contact[i][j] / total_pop[i] as f64;
					self.total_contact.as_deref_mut().unwrap()[i][j] +=
						(house_contact[i][j] + community_contact[i][j]) / total_pop[i] as f64;
				}
			}
		}
	}

	fn check_age_output(self: &mut Self, day: u32, config: &SimConfig) -> Result<(), Box<dyn Error>> {
		if let Some(next_age_out_day) = self.next_age_out_day {
			if next_age_out_day == day + 1 {
				self.age_aggregates.write_age_output(config, day)?;
				// Silly code ahead
				self.next_age_out_day = None;
				for out_day in config.output.age_output_days.as_ref().unwrap().iter() {
					if *out_day > next_age_out_day {
						self.next_age_out_day = Some(*out_day);
						break;
					}
				}
			}
		}
		Ok(())
	}

	pub fn update(
		self: &mut Self,
		day: u32,
		agents: &Vec<Rc<RefCell<Agent>>>,
		policy: &Policy,
		config: &SimConfig,
	) -> Result<(), Box<dyn Error>> {
		let current_data = get_current_agent_states(agents);
		let mut day_data = self.events_today.clone().merge_with_cur_data(current_data);
		day_data.increment_aggregates(self.daily_data.last().unwrap());
		day_data.stage = policy.current_stage_index;
		day_data.day = day as i32;
		self.daily_data.push(day_data);
		self.events_today = DayData::new();
		self.check_age_output(day, config)
	}

	pub fn write_output(self: &Self, config: &SimConfig) -> Result<(), Box<dyn Error>> {
		if let Some(output_file) = &config.output.output_file {
			let mut writer = Self::get_file_writer(&output_file, &config)?;
			for line in self.daily_data.iter() {
				writer.serialize(&line)?;
			}
		}
		if MAKE_CONTACT_MATRIX {
			let mut writer = Self::get_file_writer_str("contact_community.csv", &config)?;
			for line in self.community_contact.as_ref().unwrap().iter() {
				let line: Vec<f64> = line.iter().map(|x| x / config.sim_days as f64).collect();
				writer.serialize(&line)?;
			}
			let mut writer = Self::get_file_writer_str("contact_house.csv", &config)?;
			for line in self.house_contact.as_ref().unwrap().iter() {
				let line: Vec<f64> = line.iter().map(|x| x / config.sim_days as f64).collect();
				writer.serialize(&line)?;
			}
			let mut writer = Self::get_file_writer_str("contact_total.csv", &config)?;
			for line in self.total_contact.as_ref().unwrap().iter() {
				let line: Vec<f64> = line.iter().map(|x| x / config.sim_days as f64).collect();
				writer.serialize(&line)?;
			}
		}
		Ok(())
	}
}
