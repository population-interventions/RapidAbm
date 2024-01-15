use family::Person;
use protection::Protection;
use rand::rngs::StdRng;
use simulation::SimConfig;

use dist;

pub fn get_vaccine_schedule(person: &Person, config: &SimConfig, rng: &mut StdRng) -> Vec<Protection> {
	let day = dist::draw_uniform_integer(0.0, config.vaccine_period, rng);
	vec![]
	// TODO, add actual vaccine schedules and different vaccines.
}
