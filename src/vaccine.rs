use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};

use family::Person;
use protection::Protection;
use simulation::{self, SimConfig};

use dist;

pub fn get_vaccine_schedule(person: &Person, config: &SimConfig, rng: &mut StdRng) -> Vec<Protection> {
	let day = dist::draw_uniform_integer(0.0, config.vaccine_period, rng);
	vec![Protection::new(day)]
	// TODO, add actual vaccine schedules and different vaccines.
}
