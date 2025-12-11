use csv;
use serde::Serialize;
use std::error::Error;
use std::{cell::RefCell, fs, path, rc::Rc};

use crate::{input, MAKE_CONTACT_MATRIX, MAX_AGE};
use crate::agent::Agent;
use crate::draw_reader::DrawParams;
use crate::infection::InfectStatus;
use crate::input::Cohort;
use crate::policy::Policy;
use crate::simulation::Simulation;
use crate::util;
use crate::world::World;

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
	pub new_community_contact: u32,
	pub new_community_infected: u32,
	pub new_infected: u32,
	pub new_symptomatic: u32,
	pub new_recovered: u32,
	pub new_noticed: u32,
	pub new_tracked: u32,
	pub new_hosp: u32,
	pub new_icu: u32,
	pub new_dead: u32,
	pub new_first_infected: u32,
	pub new_first_hosp: u32,
	pub new_first_dead: u32,
	pub new_first_recovered: u32,
	pub new_haly_loss: f64,
	pub new_vaccinated: u32,
	pub new_healthy_track: f64,
	pub agg_community_contact: u32,
	pub agg_community_infected: u32,
	pub agg_infected: u32,
	pub agg_symptomatic: u32,
	pub agg_recovered: u32,
	pub agg_noticed: u32,
	pub agg_tracked: u32,
	pub agg_hosp: u32,
	pub agg_icu: u32,
	pub agg_dead: u32,
	pub agg_first_infected: u32,
	pub agg_first_hosp: u32,
	pub agg_first_dead: u32,
	pub agg_first_recovered: u32,
	pub agg_haly_loss: f64,
	pub agg_vaccinated: u32,
	pub agg_healthy_track: f64,
}

#[derive(Clone)]
pub struct AgeAggregates {
	pub day: u32,
	pub infected: [u32; MAX_AGE as usize],
	pub symptomatic: [u32; MAX_AGE as usize],
	pub recovered: [u32; MAX_AGE as usize],
	pub noticed: [u32; MAX_AGE as usize],
	pub tracked: [u32; MAX_AGE as usize],
	pub hosp: [u32; MAX_AGE as usize],
	pub icu: [u32; MAX_AGE as usize],
	pub dead: [u32; MAX_AGE as usize],
	pub first_infected: [u32; MAX_AGE as usize],
	pub first_hosp: [u32; MAX_AGE as usize],
	pub first_dead: [u32; MAX_AGE as usize],
	pub first_recovered: [u32; MAX_AGE as usize],
}

impl AgeAggregates {
	pub fn new() -> AgeAggregates {
		AgeAggregates {
			day: 0,
			infected: [0; MAX_AGE as usize],
			symptomatic: [0; MAX_AGE as usize],
			recovered: [0; MAX_AGE as usize],
			noticed: [0; MAX_AGE as usize],
			tracked: [0; MAX_AGE as usize],
			hosp: [0; MAX_AGE as usize],
			icu: [0; MAX_AGE as usize],
			dead: [0; MAX_AGE as usize],
			first_infected: [0; MAX_AGE as usize],
			first_hosp: [0; MAX_AGE as usize],
			first_dead: [0; MAX_AGE as usize],
			first_recovered: [0; MAX_AGE as usize],
		}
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
			cur_noticed: cur.noticed,
			cur_tracked: cur.tracked,
			cur_hosp: cur.hosp,
			cur_icu: cur.icu,
			cur_dead: cur.dead,
			agg_infected: cur.infected,
			agg_symptomatic: cur.symptomatic,
			agg_recovered: cur.recovered,
			agg_noticed: cur.noticed,
			agg_tracked: cur.tracked,
			agg_hosp: cur.hosp,
			agg_icu: cur.icu,
			agg_dead: cur.dead,
			// Assume that day data is only being converted at the start of
			// the model run, and that intiial infections are the first ones.
			agg_first_infected: cur.infected,
			agg_first_hosp: cur.hosp,
			agg_first_dead: cur.dead,
			agg_first_recovered: cur.recovered,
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
		self.agg_community_contact = previous.agg_community_contact + self.new_community_contact;
		self.agg_community_infected = previous.agg_community_infected + self.new_community_infected;
		self.agg_infected = previous.agg_infected + self.new_infected;
		self.agg_symptomatic = previous.agg_symptomatic + self.new_symptomatic;
		self.agg_recovered = previous.agg_recovered + self.new_recovered;
		self.agg_noticed = previous.agg_noticed + self.new_noticed;
		self.agg_tracked = previous.agg_tracked + self.new_tracked;
		self.agg_hosp = previous.agg_hosp + self.new_hosp;
		self.agg_icu = previous.agg_icu + self.new_icu;
		self.agg_dead = previous.agg_dead + self.new_dead;
		self.agg_first_infected = previous.agg_first_infected + self.new_first_infected;
		self.agg_first_hosp = previous.agg_first_hosp + self.new_first_hosp;
		self.agg_first_dead = previous.agg_first_dead + self.new_first_dead;
		self.agg_first_recovered = previous.agg_first_recovered + self.new_first_recovered;
		self.agg_haly_loss = previous.agg_haly_loss + self.new_haly_loss;
		self.agg_vaccinated = previous.agg_vaccinated + self.new_vaccinated;
		self.agg_healthy_track = previous.agg_healthy_track + self.new_healthy_track;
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
	age_out_days: Vec<u32>,
	next_age_out_day_index: usize,
	age_aggregate_outputs: Vec<AgeAggregates>,
	community_contact: Option<Box<[[f64; MAX_AGE as usize]; MAX_AGE as usize]>>,
	house_contact: Option<Box<[[f64; MAX_AGE as usize]; MAX_AGE as usize]>>,
	total_contact: Option<Box<[[f64; MAX_AGE as usize]; MAX_AGE as usize]>>,
}

pub fn get_current_agent_states_with_age(agents: &Vec<Rc<RefCell<Agent>>>) -> (CurData, AgeAggregates) {
	let mut data = CurData::default();
	let mut age_data = AgeAggregates::new();

	for agent in agents.iter() {
		let agent_borrow = agent.borrow();
		let age = agent_borrow.person_type.age as usize;
		if agent_borrow.dead {
			data.dead += 1;
			age_data.dead[age] += 1;
		} else if let Some(infection) = &agent_borrow.infection {
			data.infected += 1;
			age_data.infected[age] += 1;
			if infection.start_day <= 0 {
				data.initial_infected += 1;
			}
			if infection.is_symptomatic {
				data.symptomatic += 1;
				age_data.symptomatic[age] += 1;
			}
			if infection.status >= InfectStatus::Noticed {
				data.noticed += 1;
				age_data.noticed[age] += 1;
			}
			if infection.status >= InfectStatus::Tracked {
				data.tracked += 1;
				age_data.tracked[age] += 1;
			}
			if infection.status >= InfectStatus::Hospitalised {
				data.hosp += 1;
				age_data.hosp[age] += 1;
			}
			if infection.status >= InfectStatus::Icu {
				data.icu += 1;
				age_data.icu[age] += 1;
			}
		} else if let Some(_) = agent_borrow.previous_infection {
			data.recovered += 1;
			age_data.recovered[age] += 1;
		} else {
			data.healthy += 1;
		}
	}
	(data, age_data)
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
		let (current_states, age_states) = get_current_agent_states_with_age(agents);
		let mut init_data = DayData::from(current_states);
		init_data.stage = policy.current_stage_index;
		init_data.day = -1;
		daily_data.push(init_data);
		let age_out_days = if let Some(out_age_days) = &config.output.age_output_days {
			let mut out_age_days = out_age_days.iter().filter(|x| **x < config.sim_days).copied().collect::<Vec<u32>>();
			out_age_days.push(config.sim_days);
			out_age_days
		} else {
			Vec::new()
		};
		Observer {
			daily_data: daily_data,
			events_today: DayData::new(),
			age_aggregates: Box::new(age_states),
			age_aggregate_outputs: Vec::new(),
			age_out_days: age_out_days,
			next_age_out_day_index: 0,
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
			age_aggregate_outputs: Vec::new(),
			age_out_days: Vec::new(),
			next_age_out_day_index: 0,
			house_contact: None,
			community_contact: None,
			total_contact: None,
		}
	}

	pub fn infection_event(self: &mut Self, age: u32, is_symptomatic: bool, haly_loss: f64, is_first: bool) {
		self.events_today.new_infected += 1;
		self.events_today.new_haly_loss += haly_loss;
		self.age_aggregates.infected[age as usize] += 1;
		if is_symptomatic {
			self.events_today.new_symptomatic += 1;
			self.age_aggregates.symptomatic[age as usize] += 1;
		}
		if is_first {
			self.events_today.new_first_infected += 1;
			self.age_aggregates.first_infected[age as usize] += 1;
		}
	}

	pub fn community_contact_event(self: &mut Self, transmit_infection: bool) {
		self.events_today.new_community_contact += 1;
		if transmit_infection {
			self.events_today.new_community_infected += 1;
		}
	}

	pub fn add_healthy_tracks_for_found_case(self: &mut Self, to_add: f64) {
		self.events_today.new_healthy_track += to_add;
	}

	pub fn vaccine_event(self: &mut Self) {
		self.events_today.new_vaccinated += 1;
	}

	pub fn infection_end_event(self: &mut Self, age: u32, died: bool, is_first: bool) {
		if died {
			self.events_today.new_dead += 1;
			self.age_aggregates.dead[age as usize] += 1;
			if is_first {
				self.events_today.new_first_dead += 1;
				self.age_aggregates.first_dead[age as usize] += 1;
			}
		} else {
			self.events_today.new_recovered += 1;
			self.age_aggregates.recovered[age as usize] += 1;
			if is_first {
				self.events_today.new_first_recovered += 1;
				self.age_aggregates.first_recovered[age as usize] += 1;
			}
		}
	}

	pub fn infection_status_change_event(self: &mut Self, age: u32, old_status: &InfectStatus, new_status: &InfectStatus, is_first: bool) {
		// There must be a nicer way to do this...
		match new_status {
			InfectStatus::Noticed => {
				self.events_today.new_noticed += 1;
				self.age_aggregates.noticed[age as usize] += 1;
			}
			InfectStatus::Tracked => {
				self.events_today.new_tracked += 1;
				self.age_aggregates.tracked[age as usize] += 1;
				if old_status < &InfectStatus::Noticed {
					self.events_today.new_noticed += 1;
					self.age_aggregates.noticed[age as usize] += 1;
				}
			}
			InfectStatus::Hospitalised => {
				self.events_today.new_hosp += 1;
				self.age_aggregates.hosp[age as usize] += 1;
				if is_first {
					self.events_today.new_first_hosp += 1;
					self.age_aggregates.first_hosp[age as usize] += 1;
				}
				if old_status < &InfectStatus::Noticed {
					self.events_today.new_noticed += 1;
					self.age_aggregates.noticed[age as usize] += 1;
				}
				if old_status < &InfectStatus::Tracked {
					self.events_today.new_tracked += 1;
					self.age_aggregates.tracked[age as usize] += 1;
				}
			}
			InfectStatus::Icu => {
				self.events_today.new_icu += 1;
				self.age_aggregates.icu[age as usize] += 1;
				if old_status < &InfectStatus::Noticed {
					self.events_today.new_noticed += 1;
					self.age_aggregates.noticed[age as usize] += 1;
				}
				if old_status < &InfectStatus::Tracked {
					self.events_today.new_tracked += 1;
					self.age_aggregates.tracked[age as usize] += 1;
				}
				if old_status < &InfectStatus::Hospitalised {
					self.events_today.new_hosp += 1;
					self.age_aggregates.hosp[age as usize] += 1;
					if is_first {
						self.events_today.new_first_hosp += 1;
						self.age_aggregates.first_hosp[age as usize] += 1;
					}
				}
			}
			InfectStatus::Unknown => panic!(), // Status cannot be updated to unknown.
		}
	}

	pub fn get_new_tracked_in_recent_past(self: &Self, days: u32) -> u32 {
		self.daily_data.iter().rev().take(days as usize).map(|x| x.new_tracked).sum()
	}

	pub fn get_current_status(self: &Self) -> &DayData {
		&self.daily_data.last().unwrap()
	}

	pub fn get_previous_status(self: &Self, days_ago: usize) -> Option<&DayData> {
		self.daily_data.get(self.daily_data.len().wrapping_sub(days_ago + 1))
	}

	pub fn get_file_writer(file: &Box<path::PathBuf>, config: &SimConfig) -> Result<csv::Writer<fs::File>, Box<dyn Error>> {
		let out_file = config.out_path.join(&**file);
		if let Some(parent) = out_file.parent() {
			std::fs::create_dir_all(parent)?;
		}
		Ok(csv::Writer::from_path(&out_file)?)
	}

	pub fn get_file_writer_str(file_str: &String, config: &SimConfig) -> Result<csv::Writer<fs::File>, Box<dyn Error>> {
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
		let mut writer = Self::get_file_writer_str(&String::from("init_vaccine.csv"), &config)?;
		for line in counts.iter() {
			let sum: f64 = line.iter().sum();
			writer.serialize::<Vec<f64>>(line.iter().map(|x| x / sum).collect())?;
		}
		Ok(())
	}

	fn write_global_init_state(state: &Simulation) -> Vec<OutEntry> {
		let mut output = Vec::<OutEntry>::new();
		output.push(OutEntry::new(
			"global",
			0,
			"param_draw",
			state.config.param_draw as f64,
		));
		output.push(OutEntry::new(
			"global",
			0,
			"sim_draw",
			state.config.param_draw as f64,
		));
		output.push(OutEntry::new(
			"global",
			0,
			"isolation_effect",
			state.draw_params.global.isolation_effect,
		));
		output.push(OutEntry::new(
			"global",
			0,
			"bad_mask_effect",
			state.draw_params.global.bad_mask_effect_or,
		));
		output.push(OutEntry::new(
			"global",
			0,
			"good_mask_effect",
			state.draw_params.global.good_mask_effect_or,
		));
		output.push(OutEntry::new(
			"global",
			0,
			"incursion_probability",
			state.draw_params.global.incursion_probability,
		));
		output.push(OutEntry::new(
			"global",
			0,
			"incursion_post",
			state.draw_params.global.incursion_probability * state.config.global.incursion_mult,
		));
		output
	}

	pub fn output_verbose_init(state: &Simulation) -> Result<(), Box<dyn Error>> {
		let mut writer = Self::get_file_writer_str(&String::from("init_state.csv"), &state.config)?;
		let global_states = Self::write_global_init_state(state);
		for line in global_states.iter() {
			writer.serialize(line)?;
		}
		let disease_states = state.infection_selector.write_init_state();
		for line in disease_states.iter() {
			writer.serialize(line)?;
		}
		let vaccine_states = state.vaccine_schedule.write_init_state();
		for line in vaccine_states.iter() {
			writer.serialize(line)?;
		}
		let track_states = state.contact_trace.write_init_state();
		for line in track_states.iter() {
			writer.serialize(line)?;
		}
		Ok(())
	}

	pub fn init_output(self: &Self, state: &Simulation) -> Result<(), Box<dyn Error>> {
		if state.config.output.output_init_vaccine {
			Self::output_init_vaccine(&state.agents, &state.config)?;
		}
		if state.config.output.output_verbose_init {
			Self::output_verbose_init(&state)?;
		}
		Ok(())
	}

	pub fn update_contact_matrix(
		self: &mut Self,
		agents: &Vec<Rc<RefCell<Agent>>>,
		world: &World,
		config: &SimConfig,
		draw_params: &DrawParams,
	) {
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
				let mut present = [0.0; MAX_AGE as usize];
				let contact_mult = if agent_id_list.len() > draw_params.global.max_house_spread as usize {
					draw_params.global.max_house_spread / agent_id_list.len() as f64
				} else {
					1.0
				};
				for agent_id in agent_id_list.iter() {
					if let Some(agent) = world.agents_ordered.get(*agent_id as usize) {
						let agent = agent.borrow();
						present[agent.person_type.age as usize] += contact_mult;
					}
				}
				for i in 0..MAX_AGE as usize {
					for j in 0..MAX_AGE as usize {
						house_contact[i][j] += (present[i] * present[j]) as f64;
						if i == j {
							house_contact[i][j] -= contact_mult * present[i] as f64;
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

	fn check_age_output(self: &mut Self, day: u32, config: &SimConfig) {
		if let Some(&next_age_out_day) = self.age_out_days.get(self.next_age_out_day_index) {
			if next_age_out_day == day + 1 {
				self.age_aggregates.day = day + 1;
				self.age_aggregate_outputs.push(*self.age_aggregates.clone());
				self.next_age_out_day_index += 1;
			}
		}
	}

	pub fn handle_premature_end(self: &mut Self, day: u32) {
		// Force aggregate age output, if we want it.
		if self.age_out_days.len() > 0 {
			self.age_aggregates.day = day + 1;
			self.age_aggregate_outputs.push(*self.age_aggregates.clone());
		}
	}

	pub fn update(self: &mut Self, day: u32, agents: &Vec<Rc<RefCell<Agent>>>, policy: &Policy, config: &SimConfig) {
		let current_data = get_current_agent_states(agents);
		let mut day_data = self.events_today.clone().merge_with_cur_data(current_data);
		day_data.increment_aggregates(self.daily_data.last().unwrap());
		day_data.stage = policy.current_stage_index;
		day_data.day = day as i32;
		self.daily_data.push(day_data);
		self.events_today = DayData::new();
		self.check_age_output(day, config);
	}

	fn get_agg_line(day: u32, name: &str, start: [u32; MAX_AGE as usize], end: [u32; MAX_AGE as usize]) -> (u32, &str, Vec<u32>) {
		(day, name, end.iter().enumerate().map(|(i, v)| v - start[i]).collect::<Vec<u32>>())
	}

	#[rustfmt::skip]
	fn write_age_aggregate_output(self: &Self, config: &SimConfig) -> Result<(), Box<dyn Error>> {
		let mut writer = Self::get_file_writer_str(&String::from("age_outputs.csv"), &config)?;
		let line = ("start_day", "outcome", (0..MAX_AGE as usize).collect::<Vec<_>>());
		writer.serialize(&line)?;

		let mut start_day = 0;
		let mut prev_agg: &AgeAggregates = &AgeAggregates::new();
		for age_agg in self.age_aggregate_outputs.iter() {
			writer.serialize(&Self::get_agg_line(start_day, "infected", prev_agg.infected, age_agg.infected))?;
			writer.serialize(&Self::get_agg_line(start_day, "symptomatic", prev_agg.symptomatic, age_agg.symptomatic))?;
			writer.serialize(&Self::get_agg_line(start_day, "recovered", prev_agg.recovered, age_agg.recovered))?;
			writer.serialize(&Self::get_agg_line(start_day, "noticed", prev_agg.noticed, age_agg.noticed))?;
			writer.serialize(&Self::get_agg_line(start_day, "tracked", prev_agg.tracked, age_agg.tracked))?;
			writer.serialize(&Self::get_agg_line(start_day, "hosp", prev_agg.hosp, age_agg.hosp))?;
			writer.serialize(&Self::get_agg_line(start_day, "icu", prev_agg.icu, age_agg.icu))?;
			writer.serialize(&Self::get_agg_line(start_day, "dead", prev_agg.dead, age_agg.dead))?;
			writer.serialize(&Self::get_agg_line(start_day, "first_infected", prev_agg.first_infected, age_agg.first_infected))?;
			writer.serialize(&Self::get_agg_line(start_day, "first_hosp", prev_agg.first_hosp, age_agg.first_hosp))?;
			writer.serialize(&Self::get_agg_line(start_day, "first_dead", prev_agg.first_dead, age_agg.first_dead))?;
			writer.serialize(&Self::get_agg_line(start_day, "first_recovered", prev_agg.first_recovered, age_agg.first_recovered))?;
			start_day = age_agg.day;
			prev_agg = &age_agg;
		}
		Ok(())
	}

	pub fn write_output(self: &Self, config: &SimConfig) -> Result<(), Box<dyn Error>> {
		if let Some(output_file) = &config.output.output_file {
			let mut writer = Self::get_file_writer(&output_file, &config)?;
			for line in self.daily_data.iter() {
				writer.serialize(&line)?;
			}
			let mut writer = Self::get_file_writer_str(&String::from("final_agg.csv"), &config)?;
			writer.serialize(&self.daily_data[self.daily_data.len() - 1])?;
		}
		if self.age_aggregate_outputs.len() > 0 {
			self.write_age_aggregate_output(config)?;
		}
		if MAKE_CONTACT_MATRIX {
			let mut writer = Self::get_file_writer_str(&String::from("contact_community.csv"), &config)?;
			for line in self.community_contact.as_ref().unwrap().iter() {
				let line: Vec<f64> = line.iter().map(|x| x / config.sim_days as f64).collect();
				writer.serialize(&line)?;
			}
			let mut writer = Self::get_file_writer_str(&String::from("contact_house.csv"), &config)?;
			for line in self.house_contact.as_ref().unwrap().iter() {
				let line: Vec<f64> = line.iter().map(|x| x / config.sim_days as f64).collect();
				writer.serialize(&line)?;
			}
			let mut writer = Self::get_file_writer_str(&String::from("contact_total.csv"), &config)?;
			for line in self.total_contact.as_ref().unwrap().iter() {
				let line: Vec<f64> = line.iter().map(|x| x / config.sim_days as f64).collect();
				writer.serialize(&line)?;
			}
		}
		Ok(())
	}
}
