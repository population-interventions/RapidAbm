use serde::Deserialize;
use std::{cell::Ref, cell::RefCell, convert::AsRef, error::Error, ops::RangeBounds, rc::Rc, slice::Iter};

use family::Person;
use protection::{Protection, ProtectionParameters};
use rand::rngs::StdRng;
use simulation::SimConfig;

use dist;
use input;

#[derive(Debug, Deserialize)]
pub struct VaccineWave {
	pub start_day: i32,
	pub end_day: i32,
	pub min_age: u32,
	pub max_age: u32,
	pub uptake: f64,
	pub vaccine_id: u32,
	pub require_previous: Option<u32>,
}

pub struct VaccineRollout {
	pub waves: Vec<VaccineWave>,
	pub vaccine_types: Vec<ProtectionParameters>,
	rng: StdRng,
}

impl VaccineRollout {
	pub fn new(config: &SimConfig, mut rng: StdRng) -> Result<VaccineRollout, Box<dyn Error>> {
		let vaccine_types =
			input::read_protection_files(&config.vaccine_prot, &config.vaccine_percentile, &mut rng)?;
		let waves = input::read_vaccine_waves(&config, &mut rng)?;
		Ok(VaccineRollout {
			waves: waves,
			vaccine_types: vaccine_types,
			rng: rng,
		})
	}

	pub fn get_future_vaccines_for_person(
		self: &mut Self,
		person: &Person,
		config: &SimConfig,
	) -> Vec<Protection> {
		let day = dist::draw_uniform_integer(0.0, config.vaccine_period, &mut self.rng);
		vec![]
		// TODO, add actual vaccine schedules and different vaccines.
	}
}
