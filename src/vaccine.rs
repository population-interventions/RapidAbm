use rand::rngs::StdRng;
use serde::Deserialize;
use std::error::Error;

use crate::draw_reader::DrawParams;
use crate::family::Person;
use crate::observer::OutEntry;
use crate::param_readers::protection_params::ProtectionParameters;
use crate::protection::Protection;
use crate::simulation::SimConfig;

use crate::dist;
use crate::error;
use crate::input;

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct VaccineWave {
	pub start_day: i32,
	pub end_day: i32,
	pub min_age: u32,
	pub max_age: u32,
	pub uptake: f64,
	pub vaccine_id: Option<u32>,
	pub need_prev_vac: Option<u32>,
	pub need_prev_wave: Option<i32>,
	pub disease_id: Option<u32>,
	pub offset_id: Option<u32>,
}

pub struct VaccineRollout {
	pub waves: Vec<VaccineWave>,
	pub offsets: Vec<i32>,
	pub vaccine_types: Vec<ProtectionParameters>,
	rng: StdRng,
}

impl VaccineRollout {
	pub fn new(config: &SimConfig, draw_params: &DrawParams, mut rng: StdRng) -> Result<VaccineRollout, Box<dyn Error>> {
		if config.vaccine.disable_component {
			return Ok(VaccineRollout {
				waves: Vec::new(),
				offsets: Vec::new(),
				vaccine_types: Vec::new(),
				rng: rng,
			});
		}
		let mut waves = draw_params.vaccine_waves.clone();
		if let Some(disable) = &config.vaccine.disable_per_vaccine {
			for (id, disable) in disable.iter().enumerate() {
				if *disable {
					waves.retain(|x| {
						if let Some(vac_id) = &x.vaccine_id {
							*vac_id != id as u32
						} else {
							true
						}
					})
				}
			}
		}
		Ok(VaccineRollout {
			waves: waves,
			offsets: draw_params.vaccine_schedule_offsets.clone(),
			vaccine_types: draw_params.vaccine_protection.clone(),
			rng: rng,
		})
	}

	pub fn write_init_state(self: &Self) -> Vec<OutEntry> {
		let mut output = Vec::<OutEntry>::new();
		for (id, vaccine) in self.vaccine_types.iter().enumerate() {
			output.append(&mut vaccine.write_init_state("vaccine", id as i32));
		}
		for (id, offset) in self.offsets.iter().enumerate() {
			output.push(OutEntry::new("vac_schedule", id as i32, "offset", *offset as f64));
		}
		output
	}

	pub fn get_previous_immunity_and_future_vaccines(
		self: &mut Self,
		person: &Person,
	) -> Result<(Option<u32>, Option<i32>, Option<Protection>, Vec<Protection>), Box<dyn Error>> {
		let mut previous_vaccine = None;
		let mut previous_infection_id = None;
		let mut previous_infection_day = None;

		let mut running_wave_id = -1;
		let mut running_vac_id: Option<u32> = None;
		let mut running_vac_day: Option<i32> = None;
		let mut past_vac_id: Option<u32> = None;
		let mut past_vac_day: Option<i32> = None;
		let mut future_vaccines = Vec::new();
		let mut wave_id = 0;
		for wave in self.waves.iter() {
			if person.age >= wave.min_age && person.age < wave.max_age {
				let mut day = dist::draw_uniform_integer(wave.start_day as f64, wave.end_day as f64, &mut self.rng);
				if let Some(offset_id) = wave.offset_id {
					let offset = self.offsets.get(offset_id as usize);
					if let Some(offset) = offset {
						day += offset;
					} else {
						return error::error(
							"An offset_id was supplied in vaccine_schedule that exceeds the draws, perhaps schedule_offsets is missing.",
						);
					}
				};
				if let Some(disease_id) = wave.disease_id {
					if wave.vaccine_id.is_some() {
						return error::error("Vaccine schedule row cannot contain both vaccine_id and disease_id.");
					}
					if wave.need_prev_vac.is_some() {
						return error::error("Disease rows of vaccine schedule cannot require_previous.");
					}
					if day > 0 {
						return error::error("Disease rows of vaccine schedule cannot schedule disease incidence for the future.");
					}
					let can_infect = (if let Some(req_schedule) = wave.need_prev_wave {
						running_wave_id == req_schedule
					} else {
						true
					}) && dist::with_probability(wave.uptake, &mut self.rng);
					if can_infect {
						previous_infection_id = Some(disease_id);
						previous_infection_day = Some(day);
					}
				} else if let Some(vaccine_id) = wave.vaccine_id {
					if let Some(vac_day) = running_vac_day {
						if vac_day >= day {
							return error::error("Vaccine rows of vaccine schedule must be in chronological order.");
						}
					}
					let can_vaccinate = (if let Some(req_vac) = wave.need_prev_vac {
						if let Some(prev_id) = &running_vac_id {
							prev_id >= &req_vac
						} else {
							false
						}
					} else {
						true
					}) && (if let Some(req_schedule) = wave.need_prev_wave {
						running_wave_id == req_schedule
					} else {
						true
					}) && dist::with_probability(wave.uptake, &mut self.rng);
					if day < 0 {
						if can_vaccinate {
							running_vac_id = Some(vaccine_id);
							running_vac_day = Some(day);
							running_wave_id = wave_id;
							past_vac_id = Some(vaccine_id);
							past_vac_day = Some(day);
						}
					} else {
						if can_vaccinate {
							running_vac_id = Some(vaccine_id);
							running_vac_day = Some(day);
							running_wave_id = wave_id;
							if vaccine_id as usize >= self.vaccine_types.len() {
								return error::error("Vaccine ID found in schedule exceeds the number of vaccines.");
							}
							future_vaccines.push(Protection::from_vaccine(
								&self.vaccine_types.get(vaccine_id as usize).unwrap(),
								day,
								&mut self.rng,
							));
						}
					}
				} else {
					return error::error("Every row of vaccine schedule needs a vaccine_id or disease_id.");
				}
			}
			wave_id += 1;
		}

		if let Some(vaccine_id) = past_vac_id {
			if let Some(day) = past_vac_day {
				if vaccine_id as usize >= self.vaccine_types.len() {
					return error::error("Previous vaccine ID found in schedule exceeds the number of vaccines.");
				}
				previous_vaccine = Some(Protection::from_vaccine(
					&self.vaccine_types.get(vaccine_id as usize).unwrap(),
					day,
					&mut self.rng,
				));
			}
		}
		Ok((previous_infection_id, previous_infection_day, previous_vaccine, future_vaccines))
	}
}
