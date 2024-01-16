use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use std::{cell::Ref, cell::RefCell, convert::AsRef, error::Error, ops::RangeBounds, rc::Rc, slice::Iter};

use agent::Agent;
use dist;
use input;
use input::DiseaseParameters;
use observer::Observer;
use protection::{Protection, ProtectionParameters};
use simulation::SimConfig;
use world::World;

use crate::MAX_AGE;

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
	pub status: InfectStatus,
	pub track_attempts_remaining: u32,
	pub track_chance: f64,
	pub is_symptomatic: bool,
	pub notice_day: Option<u32>,
	pub notice_tracks: bool,
	pub hosp_day: Option<u32>,
	pub icu_day: Option<u32>,
	pub fatal: bool,
	pub source: Option<Rc<RefCell<Agent>>>,
	pub post_immunity: Protection,
	pub escape_factor: f64,
	disease_type_id: u32,
}

pub struct InfectionType {
	non_infectious_period: f64,
	peak_day: f64,
	infection_end_day: f64,
	peak_strength: f64,
	hosp_admit_prop: f64,
	hosp_duration: u32,
	track_attempts: u32,
	track_chance: f64,
	asymptomatic_track_mult: f64,
	notice_chance: f64,
	asymptomatic_notice_mult: f64,
	notice_day: u32,
	track_from_notice_chance: f64,
	asymptomatic_chance: [f64; MAX_AGE as usize],
	hosp_chance: [f64; MAX_AGE as usize],
	fataly_chance: [f64; MAX_AGE as usize],
	icu_given_hosp_chance: f64,
	asymptomatic_infectiousness: f64,
	incursion_day: f64,
	replacement_chance: f64,
	disease_type_id: u32,
	escape_factor: f64,
	post_immunity_params: ProtectionParameters,
}

pub struct InfectionSelector {
	disease_list: Vec<InfectionType>,
	rng: StdRng,
}

impl InfectionSelector {
	pub fn new(config: &SimConfig, mut rng: StdRng) -> Result<InfectionSelector, Box<dyn Error>> {
		let parameters = input::read_disease_files_table(&config, &mut rng)?;
		let protection_parameters =
			input::read_protection_files(&config.post_disease_prot, &config.disease_percentile, &mut rng)?;
		let mut disease_list = Vec::new();
		for (id, parameter) in parameters.iter().enumerate() {
			disease_list.push(InfectionType::new(
				parameter,
				&protection_parameters.get(id).unwrap(),
				config,
				id as u32,
				&mut rng,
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
		opt_obs: Option<&mut Observer>,
		default_disease_id: u32,
		day: i32,
	) -> Infection {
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
				if dist::with_probability(
					self.disease_list[(disease_type_id + 1) as usize].replacement_chance,
					&mut self.rng,
				) {
					disease_type_id += 1;
				}
			}
		}
		self.disease_list[disease_type_id as usize].new_infection(
			source,
			reciever,
			opt_obs,
			day,
			&mut self.rng,
		)
	}
}

impl InfectionType {
	fn generate_outcome_age_cache(base: f64, at_10: f64, at_90: f64) -> [f64; MAX_AGE as usize] {
		let at_10_ln_odds = dist::pr_to_ln_odds(base * at_10);
		let at_90_ln_odds = dist::pr_to_ln_odds(base * at_90);
		let gradient = (at_90_ln_odds - at_10_ln_odds) / 80.0;
		let intercept = at_10_ln_odds - 10.0 * gradient;

		//print!("Lower pin {:?}, upper pin {:?}\n", at_10, at_90);
		let mut chance: [f64; MAX_AGE as usize] = [0.0; MAX_AGE as usize];
		for age in 0..MAX_AGE as usize {
			chance[age] = dist::ln_odds_to_pr(intercept + (age as f64) * gradient);
			//print!("{:?}, {:?}\n", age, chance[age]);
		}
		chance
	}

	pub fn new(
		parameters: &DiseaseParameters,
		protection_params: &ProtectionParameters,
		config: &SimConfig,
		disease_type_id: u32,
		rng: &mut StdRng,
	) -> Result<InfectionType, Box<dyn Error>> {
		let infection_end_day = parameters.incubation_days + parameters.infectious_days;
		let peak_day = parameters.incubation_days;
		let non_infectious_period = parameters.incubation_days * parameters.incubation_infective_time_prop;

		let gen = InfectionType {
			non_infectious_period: non_infectious_period,
			peak_day: peak_day,
			infection_end_day: infection_end_day,
			peak_strength: config.infectivity_mult * parameters.infectivity,
			hosp_admit_prop: 0.6,          // TODO, read these from config or parameters
			track_attempts: 3,             // TODO, read these from config or parameters
			track_chance: 0.8,             // TODO, read these from config or parameters
			asymptomatic_track_mult: 0.5,  // TODO, read these from config or parameters
			notice_chance: 0.2,            // TODO, read these from config or parameters
			asymptomatic_notice_mult: 0.5, // TODO, read these from config or parameters
			notice_day: 9,                 // TODO, read these from config or parameters
			track_from_notice_chance: 0.5, // TODO, read these from config or parameters
			hosp_duration: 10,             // TODO, read these from config or parameters
			post_immunity_params: protection_params.clone(),
			asymptomatic_chance: InfectionType::generate_outcome_age_cache(
				parameters.asymptomatic_prop,
				parameters.asymptomatic_at_10,
				parameters.asymptomatic_at_90,
			),
			hosp_chance: InfectionType::generate_outcome_age_cache(
				1.0,
				parameters.hosp_risk_at_10,
				parameters.hosp_risk_at_90,
			),
			fataly_chance: InfectionType::generate_outcome_age_cache(
				1.0,
				parameters.fatality_risk_at_10,
				parameters.fatality_risk_at_90,
			),
			icu_given_hosp_chance: parameters.icu_hosp_risk,
			asymptomatic_infectiousness: parameters.asymptomatic_infectiousness,
			incursion_day: parameters.incursion_day,
			replacement_chance: parameters.replacement_chance,
			disease_type_id: disease_type_id,
			escape_factor: parameters.escape_factor,
		};
		Ok(gen)
	}

	pub fn new_infection(
		self: &Self,
		source: Option<Rc<RefCell<Agent>>>,
		reciever: &Agent,
		opt_obs: Option<&mut Observer>,
		day: i32,
		rng: &mut StdRng,
	) -> Infection {
		let mut symptomatic_chance = self.asymptomatic_chance[reciever.person_type.age as usize];
		let mut hosp_chance = self.hosp_chance[reciever.person_type.age as usize];
		let mut fatal_chance = self.fataly_chance[reciever.person_type.age as usize];
		let mut infectivity_mult = 1.0;
		let mut track_chance = self.track_chance;
		let mut notice_chance = self.notice_chance;

		if let Some(prev_infection) = &reciever.previous_infection {
			infectivity_mult = infectivity_mult
				* prev_infection
					.post_immunity
					.get_infectivity_reduction(day, self.escape_factor);
			symptomatic_chance = symptomatic_chance
				* prev_infection
					.post_immunity
					.get_symptomatic_resistance(day, self.escape_factor);
			hosp_chance = hosp_chance
				* prev_infection
					.post_immunity
					.get_hosp_resistance(day, self.escape_factor);
			fatal_chance = fatal_chance
				* prev_infection
					.post_immunity
					.get_fatality_resistance(day, self.escape_factor);
		}
		if let Some(vaccine) = &reciever.vaccination {
			infectivity_mult = infectivity_mult * vaccine.get_infectivity_reduction(day, self.escape_factor);
			symptomatic_chance =
				symptomatic_chance * vaccine.get_symptomatic_resistance(day, self.escape_factor);
			hosp_chance = hosp_chance * vaccine.get_hosp_resistance(day, self.escape_factor);
			fatal_chance = fatal_chance * vaccine.get_fatality_resistance(day, self.escape_factor);
		}

		let is_symptomatic = dist::with_probability(symptomatic_chance, rng);
		if let Some(observer) = opt_obs {
			observer.infection_event(is_symptomatic);
		}

		// Infectivity is two triangles in day-infectivity space defined as follows
		// - Zero until non_infectious_period
		// - Riseses to peak at peak_strength at peak_day
		// - Reduces back to zero at  to peak at infection_end_day
		// The area of these triangles are each multiplied by infectivity_mult by reducing the base
		// by sqrt(infectivity_mult) and the height by sqrt(infectivity_mult).
		let duration_or_peak_mult = f64::sqrt(infectivity_mult);
		let mut peak_strength = self.peak_strength * duration_or_peak_mult;
		let peak_day =
			self.non_infectious_period + (self.peak_day - self.non_infectious_period) * duration_or_peak_mult;
		let infection_end_day = self.non_infectious_period
			+ self.peak_day
			+ (self.infection_end_day - self.peak_day - self.non_infectious_period) * duration_or_peak_mult;

		// Asymptomatic infection only reduces peak infectivity, not duration.
		if !is_symptomatic {
			peak_strength *= self.asymptomatic_infectiousness;
			track_chance *= self.asymptomatic_track_mult;
			notice_chance *= self.asymptomatic_notice_mult;
		}

		let notice_tracks = dist::with_probability(self.track_from_notice_chance, rng);
		let notice_day = if dist::with_probability(notice_chance, rng) {
			Some(self.notice_day)
		} else {
			None
		};

		let hosp_day = if dist::with_probability(hosp_chance, rng) {
			Some(f64::floor(self.hosp_admit_prop * infection_end_day) as u32)
		} else {
			None
		};

		let icu_day = if hosp_day.is_some() && dist::with_probability(self.icu_given_hosp_chance, rng) {
			Some(f64::floor(self.hosp_admit_prop * infection_end_day) as u32)
		} else {
			None
		};
		let elapsed_days = 0.max(-day) as u32; // For infections assigned prior to the simulation starting

		let max_days = if let Some(hosp) = hosp_day {
			hosp + self.hosp_duration
		} else {
			f64::ceil(infection_end_day) as u32
		};
		// Do not start the simulation with previous infections that killed people.
		let fatal = (elapsed_days < max_days) && dist::with_probability(fatal_chance, rng);

		Infection {
			non_infectious_period: self.non_infectious_period,
			peak_strength: peak_strength,
			peak_day: peak_day,
			infection_end_day: infection_end_day,
			max_days: max_days,
			days: elapsed_days,
			status: InfectStatus::Unknown,
			track_attempts_remaining: self.track_attempts,
			is_symptomatic: is_symptomatic,
			track_chance: track_chance,
			notice_day: notice_day,
			notice_tracks: notice_tracks,
			hosp_day: hosp_day,
			icu_day: icu_day,
			fatal: fatal,
			source: source,
			post_immunity: Protection::new(&self.post_immunity_params, day),
			disease_type_id: self.disease_type_id,
			escape_factor: self.escape_factor,
		}
	}
}

impl Infection {
	pub fn progress_diease(
		self: &mut Self,
		host_home_id: u32,
		world: &World,
		observer: &mut Observer,
		traces_remaining: &mut u32,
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
					if self.notice_tracks {
						self.status = InfectStatus::Tracked;
					} else {
						self.status = InfectStatus::Noticed;
					}
				}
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
					if dist::with_probability(self.track_chance, rng) && *traces_remaining > 0 {
						self.status = InfectStatus::Tracked;
						*traces_remaining -= 1;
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
			observer.infection_status_change_event(&old_status, &self.status)
		}
		false
	}

	pub fn get_infectivity(self: &Self, agent: &Agent, day: i32) -> f64 {
		let days = f64::from(self.days);
		if days <= self.non_infectious_period || days >= self.infection_end_day {
			return 0.0;
		}
		// TODO, infectivity can be multiplied by isolation behaviour as well.
		if self.status >= InfectStatus::Hospitalised {
			return 0.0;
		}

		let mut strength = self.peak_strength
			* if days < self.peak_day {
				1.0 - (days - self.non_infectious_period) / (self.peak_day - self.non_infectious_period)
			} else {
				(days - self.peak_day) / (self.infection_end_day - self.peak_day)
			};
		f64::max(0.0, strength)
	}
}
