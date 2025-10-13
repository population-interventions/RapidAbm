use rand::rngs::StdRng;
use std::{cell::RefCell, error::Error, rc::Rc};

use crate::MAX_AGE;
use crate::agent::Agent;
use crate::contact_trace::ContactTrace;
use crate::dist;
use crate::draw_reader::DrawParams;
use crate::input;
use crate::observer::{self, Observer, OutEntry};
use crate::param_readers::disease_params::DiseaseParameters;
use crate::param_readers::protection_params::ProtectionParameters;
use crate::policy::PolicyStage;
use crate::protection::Protection;
use crate::simulation::SimConfig;
use crate::util;
use crate::world::World;

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum InfectStatus {
	Unknown,
	Noticed,
	Tracked,
	Hospitalised,
	Icu,
}

pub struct Infection {
	pub non_infectious_period: f64,
	pub peak_strength: f64,
	pub peak_day: f64,
	// If someone is hospitalised or dies then they can be "infected" for longer than they are infectious
	pub max_days: u32,
	pub infection_end_day: f64,
	pub days: u32,
	pub start_day: i32,
	pub status: InfectStatus,
	pub track_attempts_remaining: u32,
	pub track_chance: f64,
	pub is_symptomatic: bool,
	pub notice_day: Option<u32>,
	pub track_day: Option<u32>,
	pub hosp_day: Option<u32>,
	pub icu_day: Option<u32>,
	pub fatal: bool,
	pub source: Option<Rc<RefCell<Agent>>>,
	pub post_immunity: Protection,
	pub escape_factor: f64,
	disease_type_id: u32,
}

pub struct InfectionType {
	pub non_infectious_period: f64,
	pub infectious_period: f64,
	pub infectious_peak_prop: f64,
	pub notice_time: f64,
	pub notice_time_het_std: f64,
	pub peak_strength: f64,
	pub infectivity_het_dist: dist::DistType,
	pub hosp_admit_time_prop: f64,
	pub hosp_duration: f64,
	pub icu_duration: f64,
	pub sympt_haly_cost_per_day: f64,
	pub hosp_haly_cost_per_day: f64,
	pub icu_haly_cost_per_day: f64,
	pub hosp_haly_cost_base: f64,
	pub icu_haly_cost_base: f64,
	pub track_attempts: u32,
	pub track_chance: f64,
	pub asymptomatic_track_mult: f64,
	pub notice_chance: f64,
	pub asymptomatic_notice_mult: f64,
	pub track_from_notice_chance: f64,
	pub track_from_notice_delay: u32,
	pub asymptomatic_chance: [f64; MAX_AGE as usize],
	pub hosp_chance: [f64; MAX_AGE as usize],
	pub fataly_chance: [f64; MAX_AGE as usize],
	pub icu_given_hosp_chance: f64,
	pub asymptomatic_infectiousness: f64,
	pub only_initial_cases_infect: bool,
	pub incursion_day: f64,
	pub replacement_chance: f64,
	pub disease_type_id: u32,
	pub escape_factor: f64,
	pub post_immunity_params: ProtectionParameters,
}

pub struct InfectionSelector {
	disease_list: Vec<InfectionType>,
	rng: StdRng,
}

impl InfectionSelector {
	pub fn new(config: &SimConfig, draw_params: &DrawParams, mut rng: StdRng) -> Result<InfectionSelector, Box<dyn Error>> {
		let mut disease_list = Vec::new();
		for (id, parameter) in draw_params.diseases.iter().enumerate() {
			disease_list.push(InfectionType::new(
				parameter,
				&draw_params.disease_protection.get(id).unwrap(),
				&config,
				&draw_params,
				id as u32,
			)?);
		}
		let infection_selector = InfectionSelector {
			disease_list: disease_list,
			rng: rng,
		};
		Ok(infection_selector)
	}

	pub fn new_infection(
		self: &mut Self,
		source: Option<Rc<RefCell<Agent>>>,
		reciever: &Agent,
		opt_obs: &mut Option<&mut Observer>,
		default_disease_id: u32,
		day: i32,
		stage: &PolicyStage,
	) -> Result<Infection, Box<dyn Error>> {
		let mut disease_type_id = if let Some(source_agent) = &source {
			if let Some(source_infection) = &source_agent.borrow().infection {
				source_infection.disease_type_id
			} else {
				default_disease_id
			}
		} else {
			default_disease_id
		};
		if disease_type_id + 1 < self.disease_list.len() as u32 {
			if f64::from(day) >= self.disease_list[(disease_type_id + 1) as usize].incursion_day {
				if dist::with_probability(self.disease_list[(disease_type_id + 1) as usize].replacement_chance, &mut self.rng) {
					disease_type_id += 1;
				}
			}
		}
		self.disease_list[disease_type_id as usize].new_infection(source, reciever, opt_obs, day, stage, &mut self.rng)
	}

	#[cfg_attr(rustfmt, rustfmt_skip)]
	pub fn write_init_state(self: &Self) -> Vec<OutEntry> {
		let mut output = Vec::<OutEntry>::new();
		for disease in self.disease_list.iter() {
			let id = disease.disease_type_id as i32;
			output.push(OutEntry::new("disease", id, "peak_strength", disease.peak_strength));
			output.push(OutEntry::new("disease", id, "start_day", disease.non_infectious_period));
			output.push(OutEntry::new("disease", id, "symptomatic_day", disease.notice_time));
			output.push(OutEntry::new("disease", id, "symptomatic_day_het", disease.notice_time_het_std));
			output.push(OutEntry::new("disease", id, "sympt_to_end",
				disease.non_infectious_period + disease.infectious_period - disease.notice_time
			));
			output.push(OutEntry::new("disease", id, "peak_day",
				disease.non_infectious_period + disease.infectious_peak_prop * disease.infectious_period
			));
			output.push(OutEntry::new("disease", id, "end_day",
				disease.non_infectious_period + disease.infectious_period
			));
			output.push(OutEntry::new("disease", id, "infectious_period", disease.infectious_period));
			output.push(OutEntry::new("disease", id, "infectious_peak_prop", disease.infectious_peak_prop));
			output.push(OutEntry::new("disease", id, "pre_symptomatic_prop",
				(disease.notice_time - disease.non_infectious_period) / disease.non_infectious_period
			));
			output.push(OutEntry::new("disease", id, "asymptomatic_risk_10", disease.asymptomatic_chance[10]));
			output.push(OutEntry::new("disease", id, "asymptomatic_risk_90", disease.asymptomatic_chance[90]));
			output.push(OutEntry::new("disease", id, "hosp_risk_10", disease.hosp_chance[10]));
			output.push(OutEntry::new("disease", id, "hosp_risk_90", disease.hosp_chance[90]));
			output.push(OutEntry::new("disease", id, "icu_risk_given_hosp", disease.icu_given_hosp_chance));
			output.push(OutEntry::new("disease", id, "hosp_days", disease.hosp_duration as f64));
			output.push(OutEntry::new("disease", id, "icu_days", disease.icu_duration as f64));
			output.push(OutEntry::new("disease", id, "fatality_risk_10", disease.fataly_chance[10]));
			output.push(OutEntry::new("disease", id, "fatality_risk_90", disease.fataly_chance[90]));
			output.append(&mut disease.post_immunity_params.write_init_state("disease_prot", id));
		}
		output
	}
}

impl InfectionType {
	pub fn new(
		parameters: &DiseaseParameters,
		protection_params: &ProtectionParameters,
		config: &SimConfig,
		draw_params: &DrawParams,
		disease_type_id: u32,
	) -> Result<InfectionType, Box<dyn Error>> {
		let non_infectious_period = (1.0 - parameters.infectious_start_prop) * parameters.symptomatic_time;
		let infectious_end = parameters.symptomatic_time + parameters.infectious_post_sympt;
		let generator = InfectionType {
			non_infectious_period: non_infectious_period,
			infectious_period: (infectious_end - non_infectious_period),
			infectious_peak_prop: parameters.infectious_peak_prop,
			notice_time: parameters.symptomatic_time,
			notice_time_het_std: parameters.symptomatic_time_het_std,
			peak_strength: config.disease.infectivity_mult * draw_params.global.infectivity_draw * parameters.peak_infectivity,
			infectivity_het_dist: dist::DistType::get_distribution(
				dist::InputDistType::LogNormal,
				1.0,
				parameters.infectivity_het_std,
				0.0,
				20.0,
			)?,
			only_initial_cases_infect: if let Some(cal) = &config.calibrate {
				cal.only_initial_cases_infect.unwrap_or(false)
			} else {
				false
			},
			hosp_admit_time_prop: config.disease.hosp_admit_time_prop,
			asymptomatic_track_mult: draw_params.track.asymptomatic_track_mult,
			notice_chance: draw_params.track.notice_chance * config.track.notice_chance_mult,
			asymptomatic_notice_mult: draw_params.track.asymptomatic_notice_mult,
			track_from_notice_chance: draw_params.track.track_from_notice_chance,
			track_from_notice_delay: config.track.track_from_notice_delay,
			track_attempts: config.track.track_attempts,
			track_chance: draw_params.track.track_chance,
			hosp_duration: parameters.hosp_days,
			icu_duration: parameters.icu_days,
			sympt_haly_cost_per_day: parameters.sympt_haly_cost_per_day,
			hosp_haly_cost_per_day: parameters.hosp_haly_cost_per_day,
			icu_haly_cost_per_day: parameters.icu_haly_cost_per_day,
			hosp_haly_cost_base: parameters.hosp_haly_cost_base,
			icu_haly_cost_base: parameters.icu_haly_cost_base,
			post_immunity_params: protection_params.clone(),
			asymptomatic_chance: util::generate_outcome_age_cache(
				parameters.asymptomatic_prop,
				parameters.asymptomatic_at_10,
				parameters.asymptomatic_at_90,
			),
			hosp_chance: util::generate_outcome_age_cache(1.0, parameters.hosp_risk_at_10, parameters.hosp_risk_at_90),
			fataly_chance: util::generate_outcome_age_cache(1.0, parameters.fatality_risk_at_10, parameters.fatality_risk_at_90),
			icu_given_hosp_chance: parameters.icu_hosp_risk,
			asymptomatic_infectiousness: parameters.asymptomatic_infectiousness,
			incursion_day: parameters.incursion_day,
			replacement_chance: parameters.replacement_chance,
			disease_type_id: disease_type_id,
			escape_factor: parameters.escape_factor,
		};
		Ok(generator)
	}

	pub fn new_infection(
		self: &Self,
		source: Option<Rc<RefCell<Agent>>>,
		reciever: &Agent,
		opt_obs: &mut Option<&mut Observer>,
		day: i32,
		stage: &PolicyStage,
		rng: &mut StdRng,
	) -> Result<Infection, Box<dyn Error>> {
		let mut symptomatic_chance = 1.0 - self.asymptomatic_chance[reciever.person_type.age as usize];
		let mut hosp_chance = self.hosp_chance[reciever.person_type.age as usize];
		let mut fatal_chance = self.fataly_chance[reciever.person_type.age as usize];
		let mut infectivity_mult = self.infectivity_het_dist.draw(rng);
		let mut track_chance = self.track_chance;
		let mut notice_chance = self.notice_chance;

		if let Some(prev_infection) = &reciever.previous_infection {
			infectivity_mult = infectivity_mult * (1.0 - prev_infection.post_immunity.get_infectivity_reduction(day, self.escape_factor));
			symptomatic_chance =
				symptomatic_chance * (1.0 - prev_infection.post_immunity.get_symptomatic_resistance(day, self.escape_factor));
			hosp_chance = hosp_chance * (1.0 - prev_infection.post_immunity.get_hosp_resistance(day, self.escape_factor));
			fatal_chance = fatal_chance * (1.0 - prev_infection.post_immunity.get_fatality_resistance(day, self.escape_factor));
		}
		if let Some(vaccine) = &reciever.vaccination {
			infectivity_mult = infectivity_mult * (1.0 - vaccine.get_infectivity_reduction(day, self.escape_factor));
			symptomatic_chance = symptomatic_chance * (1.0 - vaccine.get_symptomatic_resistance(day, self.escape_factor));
			hosp_chance = hosp_chance * (1.0 - vaccine.get_hosp_resistance(day, self.escape_factor));
			fatal_chance = fatal_chance * (1.0 - vaccine.get_fatality_resistance(day, self.escape_factor));
		}

		let is_symptomatic = dist::with_probability(symptomatic_chance, rng);

		// Infectivity is two triangles in day-infectivity space defined as follows
		// - Zero until non_infectious_period
		// - Riseses to peak at peak_strength at peak_day
		// - Reduces back to zero at  to peak at infection_end_day
		// The area of these triangles are each multiplied by infectivity_mult by reducing the base
		// by sqrt(infectivity_mult) and the height by sqrt(infectivity_mult).
		let duration_and_peak_mult = f64::sqrt(infectivity_mult);
		let mut peak_strength = self.peak_strength * duration_and_peak_mult;
		let peak_day = self.non_infectious_period + self.infectious_period * self.infectious_peak_prop * duration_and_peak_mult;
		let infection_end_day = self.non_infectious_period + self.infectious_period * duration_and_peak_mult;

		// Asymptomatic infection only reduces peak infectivity, not duration.
		if !is_symptomatic {
			peak_strength *= self.asymptomatic_infectiousness;
			track_chance *= self.asymptomatic_track_mult;
			notice_chance *= self.asymptomatic_notice_mult;
		}

		if self.only_initial_cases_infect && day > 0 {
			peak_strength = 0.0;
		}
		let sympt_day = dist::draw_log_normal(
			self.notice_time,
			self.notice_time_het_std,
			self.notice_time * 0.01,
			self.notice_time * 100.0,
			rng,
		)?;
		let notice_day = if dist::with_probability(notice_chance, rng) {
			Some(dist::random_round(sympt_day, rng) as u32)
		} else {
			None
		};
		let track_day = if let Some(some_notice_day) = notice_day {
			let track_chance = util::odds_to_pr(util::pr_to_odds(self.track_from_notice_chance) * stage.self_track_odds_mult);
			if dist::with_probability(track_chance, rng) {
				Some(some_notice_day + self.track_from_notice_delay)
			} else {
				None
			}
		} else {
			None
		};

		let hosp_day = if dist::with_probability(hosp_chance, rng) {
			Some(dist::random_round(
				self.hosp_admit_time_prop * (infection_end_day - self.non_infectious_period) + self.non_infectious_period,
				rng,
			) as u32)
		} else {
			None
		};

		let icu_day = if let Some(hosp) = hosp_day {
			if dist::with_probability(self.icu_given_hosp_chance, rng) {
				Some(hosp + dist::random_round(self.hosp_duration, rng) as u32)
			} else {
				None
			}
		} else {
			None
		};

		let max_days = if let Some(icu) = icu_day {
			icu + dist::random_round(self.hosp_duration + self.icu_duration, rng) as u32
		} else if let Some(hosp) = hosp_day {
			hosp + dist::random_round(self.hosp_duration, rng) as u32
		} else {
			f64::ceil(infection_end_day) as u32
		};

		// For infections assigned prior to the simulation starting
		let elapsed_days = 0.max(-day) as u32;
		// Do not start the simulation with previous infections that killed people.
		let fatal = (elapsed_days < max_days) && dist::with_probability(fatal_chance, rng);

		let prev_prot = if let Some(prev_infect) = &reciever.previous_infection {
			Some(&prev_infect.post_immunity)
		} else {
			None
		};

		let haly_loss = if icu_day.is_some() {
			(self.icu_haly_cost_base + self.icu_duration * self.icu_haly_cost_per_day) + (self.hosp_duration * self.hosp_haly_cost_per_day)
		} else if hosp_day.is_some() {
			self.hosp_haly_cost_base + self.hosp_duration * self.hosp_haly_cost_per_day
		} else if is_symptomatic {
			(infection_end_day - sympt_day) * self.sympt_haly_cost_per_day
		} else {
			0.0
		};

		// Inform the simulation observer
		if let Some(observer) = opt_obs {
			observer.infection_event(
				reciever.person_type.age,
				is_symptomatic,
				haly_loss,
				reciever.previous_infection.is_none(),
			);
		}

		Ok(Infection {
			non_infectious_period: self.non_infectious_period,
			peak_strength: peak_strength,
			peak_day: peak_day,
			start_day: day,
			infection_end_day: infection_end_day,
			max_days: max_days,
			days: elapsed_days,
			status: InfectStatus::Unknown,
			track_attempts_remaining: self.track_attempts,
			is_symptomatic: is_symptomatic,
			track_chance: track_chance,
			notice_day: notice_day,
			track_day: track_day,
			hosp_day: hosp_day,
			icu_day: icu_day,
			fatal: fatal,
			source: source,
			post_immunity: Protection::new(&self.post_immunity_params, day, prev_prot, Some(max_days), rng),
			disease_type_id: self.disease_type_id,
			escape_factor: self.escape_factor,
		})
	}
}

impl Infection {
	pub fn progress_diease(
		self: &mut Self,
		host_home_id: u32,
		host_age: u32,
		host_first_infection: bool,
		contact_trace: &mut ContactTrace,
		world: &World,
		observer: &mut Observer,
		rng: &mut StdRng,
	) -> bool {
		self.days += 1;
		if self.days > self.max_days {
			return true;
		}
		let old_status = self.status.clone();
		if self.status < InfectStatus::Icu {
			if let Some(icu_day) = self.icu_day {
				if icu_day <= self.days {
					self.status = InfectStatus::Icu;
				}
			}
		}
		if self.status < InfectStatus::Hospitalised {
			if let Some(hosp_day) = self.hosp_day {
				if hosp_day <= self.days {
					self.status = InfectStatus::Hospitalised;
				}
			}
		}
		if self.status < InfectStatus::Noticed {
			if let Some(notice_day) = self.notice_day {
				if notice_day <= self.days {
					self.status = InfectStatus::Noticed;
				}
			}
		}
		if self.status < InfectStatus::Tracked {
			if let Some(track_day) = self.track_day {
				if track_day <= self.days {
					self.status = InfectStatus::Tracked;
				}
			}
		}
		if self.status < InfectStatus::Tracked {
			if contact_trace.pervasive_track() {
				self.status = InfectStatus::Tracked;
			}
		}
		if self.status < InfectStatus::Tracked && self.track_attempts_remaining > 0 {
			if let Some(source) = &self.source {
				let make_track_attempt = {
					let source_borrow: &Agent = &source.borrow();
					if let Some(source_infection) = &source_borrow.infection {
						if source_infection.status >= InfectStatus::Tracked {
							true
						} else {
							false
						}
					} else if let Some(source_infection) = &source_borrow.previous_infection {
						if source_infection.status >= InfectStatus::Tracked {
							true
						} else {
							false
						}
					} else {
						false
					}
				};
				if make_track_attempt {
					self.track_attempts_remaining -= 1;
					// Use up a trace attempt even if there are no global traces remaining, so that
					// cases that are not tracked promptly are lost.
					if contact_trace.daily_traces_remaining() && dist::with_probability(self.track_chance, rng) {
						self.status = InfectStatus::Tracked;
						contact_trace.use_daily_trace(observer);
					}
				}
			}
		}
		if self.status < InfectStatus::Tracked {
			let others_in_house = world.get_infected_agent_ids_in_house(host_home_id);
			if let Some(others_iter) = others_in_house {
				for other_id in others_iter {
					if let Some(other) = world.agents_ordered.get(*other_id as usize) {
						if let Ok(other_borrow) = other.try_borrow() {
							// The current agent has its own home_id
							if let Some(infection) = &other_borrow.infection {
								if infection.status >= InfectStatus::Tracked {
									self.status = InfectStatus::Tracked;
								}
							}
						}
					}
				}
			}
		}
		if old_status != self.status {
			observer.infection_status_change_event(host_age, &old_status, &self.status, host_first_infection)
		}
		false
	}

	pub fn has_any_chance_of_infection(self: &Self) -> bool {
		let days = f64::from(self.days);
		if days <= self.non_infectious_period || days >= self.infection_end_day {
			return false;
		}
		if self.status >= InfectStatus::Hospitalised {
			return false;
		}
		if self.peak_strength == 0.0 {
			return false;
		}
		true
	}

	pub fn get_infectivity(self: &Self, agent: &Agent, day: i32) -> f64 {
		if !self.has_any_chance_of_infection() {
			return 0.0;
		}
		let days = f64::from(self.days);
		let mut strength = self.peak_strength
			* if days < self.peak_day {
				1.0 - (days - self.non_infectious_period) / (self.peak_day - self.non_infectious_period)
			} else {
				(days - self.peak_day) / (self.infection_end_day - self.peak_day)
			};
		f64::max(0.0, strength)
	}
}
