use rand::rngs::StdRng;
use std::error::Error;

use crate::MAX_AGE;
use crate::dist::{self, RandomItem};

use crate::agent;

#[derive(PartialEq, Debug, Clone)]
pub enum Sex {
	Female,
	Male,
}

#[derive(PartialEq, Debug, Clone)]
pub struct Person {
	pub age: u32,
	pub sex: Sex,
	pub home: agent::HomeType,
}

impl Person {
	pub fn new(sex: Sex, age: u32, home: &agent::HomeType) -> Person {
		Person {
			age: age,
			sex: sex,
			home: home.clone(),
		}
	}

	pub fn to_index(self: &Self) -> usize {
		(self.age + if self.sex == Sex::Female { 0 } else { MAX_AGE as u32 }) as usize
	}

	pub const fn cohort_count() -> usize {
		((MAX_AGE as u32) * 2) as usize
	}
}

pub struct Family {
	pub members: Vec<Person>,
}

macro_rules! pick_via_function {
	($type:tt, $rng:expr, $($option:expr), +) => {
		dist::pick_random_option::<
			Box<fn(&mut StdRng) -> Result<$type, Box<dyn Error>>>,
		>(
			&vec![$(RandomItem::new(
				$option.0,
				Box::new($option.1),
			)),+],
			$rng,
		)?($rng)?
	};
}

impl Family {
	fn generate_generic_group_family(
		size_dist: &Vec<RandomItem<i32>>,
		family_age_mean: f64,
		family_age_std: f64,
		family_age_lower: i32,
		family_age_upper: i32,
		male_chance: f64,
		age_std: f64,
		home: &agent::HomeType,
		rng: &mut StdRng,
	) -> Result<Self, Box<dyn Error>> {
		let person_count: i32 = dist::pick_random_option(size_dist, rng)?;
		let family_age: f64 = dist::draw_normal(
			family_age_mean,
			family_age_std,
			family_age_lower as f64,
			family_age_upper as f64,
			rng,
		)?;
		let mut family = Family { members: Vec::new() };
		for _ in 0..person_count {
			family.members.push(Person::new(
				dist::draw_sex(male_chance, rng),
				dist::draw_normal_integer(family_age, age_std, 0.0, MAX_AGE, rng)? as u32,
				home,
			));
		}
		Ok(family)
	}

	fn generate_two_parent_family(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let child_count: i32 = dist::pick_random_option(
			&vec![
				RandomItem::new(0.34, 1),
				RandomItem::new(0.435, 2),
				RandomItem::new(0.17, 3),
				RandomItem::new(0.04, 4),
				RandomItem::new(0.01, 5),
				RandomItem::new(0.005, 6),
			],
			rng,
		)?;
		let family_age: f64 = f64::max(
			dist::draw_normal(
				((child_count - 1) * 2 - 1) as f64,
				34.0,
				((child_count - 1) * 2 - 4) as f64,
				28.0,
				rng,
			)?,
			(child_count - 1) as f64,
		);
		let mut family = Family { members: Vec::new() };
		let parent_age_draw = dist::draw_uniform(0.0, 1.0, rng);
		family.members.push(Person::new(
			Sex::Female,
			if parent_age_draw < 0.785 {
				dist::draw_normal_integer(32.2 + family_age * 0.75, 3.3, 16.8 + family_age * 1.1, MAX_AGE, rng)
			} else if parent_age_draw < 0.895 {
				dist::draw_normal_integer(57.0, 4.0, 25.0 + family_age, MAX_AGE, rng)
			} else {
				dist::draw_normal_integer(65.5, 9.0, 30.0 + family_age, MAX_AGE, rng)
			}? as u32,
			&agent::HomeType::CoupleFamily,
		));
		family.members.push(Person::new(
			Sex::Male,
			if parent_age_draw < 0.76 {
				dist::draw_normal_integer(34.0 + family_age * 0.75, 3.5, 19.0 + family_age * 0.85, MAX_AGE, rng)
			} else if parent_age_draw < 0.93 {
				dist::draw_normal_integer(59.5, 5.2, 30.0 + family_age * 0.5, MAX_AGE, rng)
			} else {
				dist::draw_normal_integer(72.0, 8.0, 30.0 + family_age * 0.5, MAX_AGE, rng)
			}? as u32,
			&agent::HomeType::CoupleFamily,
		));

		for i in 0..child_count {
			family.members.push(if dist::with_probability(0.48, rng) {
				Person::new(
					Sex::Female,
					dist::draw_normal_integer(
						family_age - 3.3 - (i * 2) as f64,
						15.0,
						0.0,
						f64::min(28.5 + 0.2 * family_age, 16.5 + family_age),
						rng,
					)? as u32,
					&agent::HomeType::CoupleFamily,
				)
			} else {
				Person::new(
					Sex::Male,
					dist::draw_normal_integer(
						family_age - 3.0 - (i * 2) as f64,
						15.0,
						0.0,
						f64::min(28.0 + 0.3 * family_age, 17.0 + family_age),
						rng,
					)? as u32,
					&agent::HomeType::CoupleFamily,
				)
			});
		}
		Ok(family)
	}

	fn generate_single_parent_family(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let child_count: i32 = dist::pick_random_option(
			&vec![
				RandomItem::new(0.483, 1),
				RandomItem::new(0.332, 2),
				RandomItem::new(0.128, 3),
				RandomItem::new(0.039, 4),
				RandomItem::new(0.012, 5),
				RandomItem::new(0.004, 6),
				RandomItem::new(0.002, 7),
			],
			rng,
		)?;

		let family_age: f64 = f64::max(
			dist::draw_normal(
				((child_count - 1) * 2 + 13) as f64,
				6.0,
				((child_count - 1) * 2 + 2) as f64,
				40.0,
				rng,
			)?,
			(child_count - 1) as f64,
		);

		let mut family = Family { members: Vec::new() };
		family.members.push(if dist::with_probability(0.21, rng) {
			Person::new(
				Sex::Male,
				dist::draw_normal_integer(32.5 + family_age * 1.3, 6.0, 20.0 + family_age, 100.0, rng)? as u32,
				&agent::HomeType::SingleFamily,
			)
		} else {
			Person::new(
				Sex::Female,
				if dist::with_probability(0.84, rng) {
					dist::draw_normal_integer(31.0 + family_age * 1.2, 8.0, 16.0 + family_age, 100.0, rng)? as u32
				} else {
					dist::draw_normal_integer(62.0 + family_age, 8.0, 20.0 + family_age, 100.0, rng)? as u32
				},
				&agent::HomeType::SingleFamily,
			)
		});

		for i in 0..child_count {
			family.members.push(if dist::with_probability(0.54, rng) {
				Person::new(
					Sex::Male,
					if dist::with_probability(0.25, rng) {
						dist::draw_normal_integer(family_age + 25.0, 20.0, 15.0, 100.0, rng)? as u32
					} else {
						dist::draw_normal_integer(family_age - (i * 2) as f64, 8.0, 0.0, 40.0, rng)? as u32
					},
					&agent::HomeType::SingleFamily,
				)
			} else {
				Person::new(
					Sex::Female,
					if dist::with_probability(0.17, rng) {
						dist::draw_normal_integer(family_age + 25.0, 16.0, 15.0, 80.0, rng)? as u32
					} else {
						dist::draw_normal_integer(family_age - (i * 2) as f64, 8.0, 0.0, 40.0, rng)? as u32
					},
					&agent::HomeType::SingleFamily,
				)
			});
		}
		Ok(family)
	}

	fn generate_group(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let person_count: i32 = dist::pick_random_option(
			&vec![
				RandomItem::new(0.666, 2),
				RandomItem::new(0.203, 3),
				RandomItem::new(0.087, 4),
				RandomItem::new(0.029, 5),
				RandomItem::new(0.010, 6),
				RandomItem::new(0.003, 7),
				RandomItem::new(0.002, 8),
			],
			rng,
		)?;

		let (group_age, old_group): (f64, bool) = if dist::with_probability(0.62, rng) {
			(dist::draw_normal(25.0, 4.0, 10.0, 100.0, rng)?, false)
		} else {
			(dist::draw_normal(45.0, 15.0, 10.0, 100.0, rng)?, true)
		};

		let mut family = Family { members: Vec::new() };
		for _ in 0..person_count {
			if dist::with_probability(0.57, rng) {
				family.members.push(Person::new(
					Sex::Male,
					if old_group {
						dist::draw_normal_integer(group_age + 2.0, 10.0, 18.0, MAX_AGE, rng)? as u32
					} else {
						dist::draw_normal_integer(group_age + 1.5, 3.0, 18.0, MAX_AGE, rng)? as u32
					},
					&agent::HomeType::Group,
				));
			} else {
				family.members.push(Person::new(
					Sex::Female,
					if old_group {
						if dist::with_probability(0.85, rng) {
							dist::draw_normal_integer(group_age + 12.0, 8.0, 18.0, MAX_AGE, rng)? as u32
						} else {
							dist::draw_normal_integer(f64::max(25.0, group_age - 16.0), 5.0, 19.0, MAX_AGE, rng)? as u32
						}
					} else {
						dist::draw_normal_integer(
							group_age + 1.0,
							4.0,
							if dist::with_probability(0.6, rng) { 18.0 } else { 19.0 },
							MAX_AGE,
							rng,
						)? as u32
					},
					&agent::HomeType::Group,
				));
			}
		}
		Ok(family)
	}

	fn generate_aged_care_from_size(person_count: i32, rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let mut family = Family { members: Vec::new() };
		for _ in 0..person_count {
			if dist::with_probability(0.38, rng) {
				family.members.push(Person::new(
					Sex::Male,
					if dist::with_probability(0.23, rng) {
						dist::draw_normal_integer(90.0, 4.5, 90.0, MAX_AGE, rng)? as u32
					} else {
						dist::draw_normal_integer(85.0, 16.0, 65.0, 90.0, rng)? as u32
					},
					&agent::HomeType::AgedCare,
				));
			} else {
				family.members.push(Person::new(
					Sex::Female,
					if dist::with_probability(0.38, rng) {
						dist::draw_normal_integer(90.0, 6.0, 90.0, MAX_AGE, rng)? as u32
					} else {
						dist::draw_normal_integer(90.0, 12.0, 65.0, 90.0, rng)? as u32
					},
					&agent::HomeType::AgedCare,
				));
			}
		}
		Ok(family)
	}

	fn generate_aged_care_five_times_smaller(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let person_count: i32 = dist::draw_normal_integer(15.8, 8.6, 2.0, 275.0, rng)?;
		Self::generate_aged_care_from_size(person_count, rng)
	}

	fn generate_aged_care(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let person_count: i32 = dist::draw_normal_integer(79.0, 43.0, 2.0, 275.0, rng)?;
		Self::generate_aged_care_from_size(person_count, rng)
	}

	fn generate_alone_single(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let mut family = Family { members: Vec::new() };
		family.members.push(if dist::with_probability(0.56, rng) {
			Person::new(
				Sex::Female,
				if dist::with_probability(0.21, rng) {
					dist::draw_normal_integer(30.0, 7.0, 15.0, 80.0, rng)? as u32
				} else if dist::with_probability(0.20, rng) {
					dist::draw_normal_integer(51.0, 10.0, 20.0, 100.0, rng)? as u32
				} else {
					dist::draw_normal_integer(72.0, 13.0, 20.0, 100.0, rng)? as u32
				},
				&agent::HomeType::Single,
			)
		} else {
			Person::new(
				Sex::Male,
				if dist::with_probability(0.25, rng) {
					dist::draw_normal_integer(30.0, 7.0, 15.0, 80.0, rng)? as u32
				} else if dist::with_probability(0.10, rng) {
					dist::draw_normal_integer(45.0, 7.0, 20.0, 80.0, rng)? as u32
				} else {
					dist::draw_normal_integer(63.0, 15.0, 20.0, 100.0, rng)? as u32
				},
				&agent::HomeType::Single,
			)
		});
		Ok(family)
	}

	fn generate_couple(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let mut family = Family { members: Vec::new() };
		let (couple_age, couple_std, male_offset) = if dist::with_probability(0.03, rng) {
			(dist::draw_normal(43.5, 5.0, 10.0, MAX_AGE, rng)?, 3.0, -3.5)
		} else if dist::with_probability(0.32, rng) {
			(
				dist::draw_normal(29.0, 4.7, 10.0, MAX_AGE, rng)?,
				3.0,
				if dist::with_probability(0.1, rng) { 12.0 } else { 0.7 },
			)
		} else {
			(dist::draw_normal(66.1, 10.0, 10.0, MAX_AGE, rng)?, 4.7, 2.0)
		};

		family.members.push(Person::new(
			Sex::Female,
			dist::draw_normal_integer(couple_age, couple_std, 15.0, MAX_AGE, rng)? as u32,
			&agent::HomeType::Couple,
		));
		family.members.push(Person::new(
			Sex::Male,
			dist::draw_normal_integer(couple_age + male_offset, couple_std, 15.0, MAX_AGE, rng)? as u32,
			&agent::HomeType::Couple,
		));
		Ok(family)
	}

	pub fn generate_basic_family(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		Ok(pick_via_function!(
			Family,
			rng,
			(0.31604, Self::generate_two_parent_family),
			(0.09738, Self::generate_single_parent_family),
			(0.27266, Self::generate_alone_single),
			(0.27266, Self::generate_couple),
			(0.03966, Self::generate_group),
			(0.00160, Self::generate_aged_care_five_times_smaller) //(0.31645, Self::generate_two_parent_family),
			                                                       //(0.09750, Self::generate_single_parent_family),
			                                                       //(0.27301, Self::generate_alone_single),
			                                                       //(0.27301, Self::generate_couple),
			                                                       //(0.03971, Self::generate_group),
			                                                       //(0.00032, Self::generate_aged_care)
		))
	}

	fn generate_huge_family(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let size_dist = &vec![RandomItem::new(1.0, 250)];
		Self::generate_generic_group_family(size_dist, 62.0, 14.0, 45, 100, 0.52, 2.0, &agent::HomeType::Group, rng)
	}

	pub fn get_huge_family(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		Self::generate_huge_family(rng)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::observer;
	use more_asserts;
	use rand::{SeedableRng, rngs::StdRng};
	use std::env;

	pub fn generate_family_distribution(
		iterations: usize,
		family_generator: &dyn Fn(&mut StdRng) -> Result<Family, Box<dyn Error>>,
		rng: &mut StdRng,
	) -> Result<[u32; Person::cohort_count()], Box<dyn Error>> {
		let mut people: [u32; Person::cohort_count()] = [0; Person::cohort_count()];
		for _i in 0..iterations {
			let family = family_generator(rng)?;
			for person in family.members.iter() {
				people[person.to_index()] += 1;
			}
		}
		Ok(people)
	}

	#[rustfmt::skip]
	#[test]
	#[ignore]
	fn population_breakdown() {
		let mut rng = StdRng::seed_from_u64(12);
		let population = generate_family_distribution(3_000_000, &Family::generate_basic_family, &mut rng).unwrap();
		let total_pop = population.iter().sum::<u32>() as f64;
		print!("total_pop: {:?}\n", total_pop);
		// (.*)\r\n(.*)\r\n(.*)\r\n(.*)\r\n(.*)\r\n(.*)\r\n(.*)\r\n
		// \1, \2, \3, \4, \5, \6, \7,\n
		let target: [f64; Person::cohort_count()] = [
			0.005605368, 0.005605368, 0.005605368, 0.00569416, 0.005782952, 0.005871744, 0.005960537,
			0.006049329, 0.006033717, 0.006018106, 0.006002494, 0.005986883, 0.005971271, 0.005816171,
			0.005661071, 0.005744705, 0.005589605, 0.005434505, 0.005518702, 0.005602898, 0.005687095,
			0.005771291, 0.005855488, 0.006084242, 0.006312996, 0.00654175, 0.006770505, 0.006999259,
			0.007168475, 0.007337691, 0.007506908, 0.007676124, 0.00784534, 0.007826114, 0.007806888,
			0.007787661, 0.007768435, 0.007749209, 0.007559861, 0.007370513, 0.007181165, 0.006991816,
			0.006802468, 0.006789587, 0.006776705, 0.006763824, 0.006750942, 0.006738061, 0.006718025,
			0.006697989, 0.006677953, 0.006657918, 0.006637882, 0.006531887, 0.006425892, 0.006319897,
			0.006213902, 0.006107906, 0.006032689, 0.005957471, 0.005882253, 0.005807035, 0.005731817,
			0.005593851, 0.005455885, 0.005391759, 0.005253793, 0.005115827, 0.005019373, 0.004922919,
			0.004826465, 0.004730011, 0.004633557, 0.004384781, 0.004136005, 0.003887229, 0.003638453,
			0.003389676, 0.003207922, 0.003026167, 0.002844412, 0.002662657, 0.002480902, 0.002312179,
			0.002143457, 0.001974735, 0.001806012, 0.00163729, 0.001490132, 0.001342975, 0.001195818,
			0.001048661, 0.000901504, 0.000776132, 0.000650759, 0.000525387, 0.000400014, 0.000274642,
			0.000223435, 0.000172228,
			0.005892802, 0.005892802, 0.005892802, 0.005995567, 0.006098331, 0.006201095, 0.00630386,
			0.006406624, 0.006388255, 0.006369886, 0.006351518, 0.006333149, 0.00631478, 0.006164412,
			0.006014045, 0.006069008, 0.005918641, 0.005768273, 0.005844561, 0.005920849, 0.005997137,
			0.006073425, 0.006149713, 0.006325206, 0.006500698, 0.006676191, 0.006851683, 0.007027176,
			0.007090705, 0.007154235, 0.007217765, 0.007281295, 0.007344825, 0.007350449, 0.007356074,
			0.007361699, 0.007367323, 0.007372948, 0.007216304, 0.007059661, 0.006903017, 0.006746374,
			0.006589731, 0.006543794, 0.006497858, 0.006451922, 0.006405986, 0.00636005, 0.006327531,
			0.006295012, 0.006262492, 0.006229973, 0.006197453, 0.006106054, 0.006014656, 0.005923257,
			0.005831858, 0.005740459, 0.005650316, 0.005560172, 0.005470029, 0.005379885, 0.005289742,
			0.005142866, 0.00499599, 0.004947441, 0.004800565, 0.004653689, 0.004550094, 0.0044465,
			0.004342906, 0.004239311, 0.004135717, 0.003902703, 0.003669689, 0.003436676, 0.003203662,
			0.002970648, 0.002780518, 0.002590388, 0.002400258, 0.002210128, 0.002019998, 0.001842729,
			0.00166546, 0.001488191, 0.001310922, 0.001133653, 0.001008466, 0.000883279, 0.000758092,
			0.000632905, 0.000507718, 0.00042931, 0.000350903, 0.000272495, 0.000194088, 0.00011568,
			9.36966E-05, 7.17129E-05,
		];
		
		for i in 0..Person::cohort_count() {
			print!("{:?}\n", population[i] as f64 / total_pop);
		}
		for i in 0..Person::cohort_count() {
			let pop_target = target[i] * total_pop;
			if (pop_target - population[i] as f64).abs() > 4000.0 {
				print!(
					"{:?} Population too different: {:?}, target: {:?}. Index: {:?}\n",
					(pop_target - population[i] as f64).abs(), population[i], pop_target, i
				);
				assert!(false);
			}
		}
	}

	#[rustfmt::skip]
	#[test]
	#[ignore]
	fn generate_couple_family() {
		let mut rng = StdRng::seed_from_u64(12);
		let population = generate_family_distribution(1_500_000, &Family::generate_two_parent_family, &mut rng).unwrap();
		let total_pop = population.iter().sum::<u32>() as f64;
		print!("total_pop: {:?}\n", total_pop);

		let pop_prop = 0.51;
		let target: [f64; Person::cohort_count()] = [
			0.005072717, 0.005072717, 0.005072717, 0.005085242, 0.005097767, 0.005110292, 0.005122816,
			0.005135341, 0.005071908, 0.005008474, 0.00494504, 0.004881606, 0.004818172, 0.004646548,
			0.004474924, 0.004303301, 0.004131677, 0.003960053, 0.003704843, 0.003449633, 0.003194423,
			0.002939213, 0.002684003, 0.002573844, 0.002463685, 0.002353527, 0.002243368, 0.002133209,
			0.002460256, 0.002787302, 0.003114348, 0.003441395, 0.003768441, 0.004023205, 0.00427797,
			0.004532734, 0.004787498, 0.005042262, 0.00494373, 0.004845197, 0.004746665, 0.004648133,
			0.0045496, 0.00447072, 0.004391839, 0.004312958, 0.004234078, 0.004155197, 0.004021957,
			0.003888717, 0.003755477, 0.003622237, 0.003488998, 0.003240249, 0.0029915, 0.002742752,
			0.002494003, 0.002245254, 0.002042675, 0.001840095, 0.001637516, 0.001434937, 0.001232357,
			0.001119921, 0.001007485, 0.000895049, 0.000782613, 0.000670178, 0.000623796, 0.000577414,
			0.000531032, 0.00048465, 0.000438268, 0.000403142, 0.000368016, 0.00033289, 0.000297764,
			0.000262639, 0.000243206, 0.000223774, 0.000204342, 0.00018491, 0.000165478, 0.000148529,
			0.00013158, 1.15E-04, 9.77E-05, 8.07E-05, 7.04E-05, 6.00E-05, 4.97E-05,
			3.93E-05, 2.90E-05, 2.45E-05, 1.99E-05, 1.54E-05, 1.09E-05, 6.38E-06,
			5.16E-06, 3.94E-06,
			0.00532781, 0.00532781, 0.00532781, 0.005351516, 0.005375221, 0.005398926, 0.005422632,
			0.005446337, 0.005372292, 0.005298247, 0.005224202, 0.005150157, 0.005076112, 0.004910991,
			0.004745869, 0.004580748, 0.004415627, 0.004250505, 0.004000625, 0.003750744, 0.003500864,
			0.003250984, 0.003001103, 0.002814108, 0.002627112, 0.002440117, 0.002253122, 0.002066126,
			0.002260351, 0.002454576, 0.002648801, 0.002843026, 0.003037251, 0.003345195, 0.003653138,
			0.003961082, 0.004269025, 0.004576969, 0.004570514, 0.00456406, 0.004557605, 0.004551151,
			0.004544696, 0.00448758, 0.004430463, 0.004373347, 0.00431623, 0.004259114, 0.00415008,
			0.004041046, 0.003932012, 0.003822979, 0.003713945, 0.003512209, 0.003310473, 0.003108738,
			0.002907002, 0.002705266, 0.002494044, 0.002282822, 0.0020716, 0.001860378, 0.001649156,
			0.001493432, 0.001337707, 0.001181983, 0.001026259, 0.000870535, 0.000800317, 0.000730099,
			0.000659882, 0.000589664, 0.000519447, 0.000472989, 0.000426532, 0.000380075, 0.000333617,
			0.00028716, 0.000263853, 0.000240545, 0.000217238, 0.00019393, 0.000170622, 0.00015342,
			0.000136217, 1.19E-04, 1.02E-04, 8.46E-05, 7.38E-05, 6.29E-05, 5.21E-05,
			4.12E-05, 3.04E-05, 2.53E-05, 2.02E-05, 1.51E-05, 1.00E-05, 4.94E-06,
			4.01E-06, 3.09E-06,
		];
		
		for i in 0..Person::cohort_count() {
			print!("{:?}\n", pop_prop * population[i] as f64 / total_pop);
		}
		for i in 0..Person::cohort_count() {
			let pop_target = target[i] * total_pop;
			if (pop_target - pop_prop * population[i] as f64).abs() > 2000.0 {
				print!(
					"Population too different: {:?}, target: {:?}. Index: {:?}\n",
					pop_prop * population[i] as f64, pop_target, i
				);
				assert!(false);
			}
		}
	}

	#[rustfmt::skip]
	#[test]
	#[ignore]
	fn generate_single_family() {
		let mut rng = StdRng::seed_from_u64(12);
		let population = generate_family_distribution(1_500_000, &Family::generate_single_parent_family, &mut rng).unwrap();
		let total_pop = population.iter().sum::<u32>() as f64;
		print!("total_pop: {:?}\n", total_pop);

		let pop_prop = 0.11;
		let target: [f64; Person::cohort_count()] = [
			0.000532651, 0.000532651, 0.000532651, 0.000608918, 0.000685185, 0.000761453, 0.00083772,
			0.000913988, 0.00096181, 0.001009632, 0.001057454, 0.001105277, 0.001153099, 0.001169623,
			0.001186147, 0.00120267, 0.001219194, 0.001235718, 0.001178492, 0.001121266, 0.001064039,
			0.001006813, 0.000949587, 0.000897868, 0.00084615, 0.000794432, 0.000742714, 0.000690995,
			0.000686125, 0.000681255, 0.000676385, 0.000671515, 0.000666645, 0.000694802, 0.000722959,
			0.000751116, 0.000779273, 0.00080743, 0.00084163, 0.00087583, 0.00091003, 0.00094423,
			0.00097843, 0.00102097, 0.001063511, 0.001106052, 0.001148593, 0.001191133, 0.001186572,
			0.001182011, 0.001177449, 0.001172888, 0.001168327, 0.00110992, 0.001051514, 0.000993108,
			0.000934702, 0.000876296, 0.000821505, 0.000766714, 0.000711923, 0.000657131, 0.00060234,
			0.000560938, 0.000519536, 0.000478134, 0.000436732, 0.00039533, 0.000378717, 0.000362104,
			0.000345491, 0.000328878, 0.000312265, 0.00030046, 0.000288655, 0.000276851, 0.000265046,
			0.000253241, 0.000248817, 0.000244393, 0.000239969, 0.000235545, 0.000231121, 0.000220125,
			0.00020913, 0.000198135, 0.000187139, 0.000176144, 0.000159332, 0.00014252, 1.26E-04,
			1.09E-04, 9.21E-05, 7.92E-05, 6.64E-05, 5.36E-05, 4.07E-05, 2.79E-05,
			2.27E-05, 1.74E-05,
			0.000564992, 0.000564992, 0.000564992, 0.000644051, 0.00072311, 0.000802169, 0.000881228,
			0.000960287, 0.001015963, 0.001071639, 0.001127315, 0.001182991, 0.001238668, 0.001253422,
			0.001268176, 0.00128293, 0.001297684, 0.001312438, 0.001262654, 0.00121287, 0.001163086,
			0.001113302, 0.001063518, 0.00098902, 0.000914523, 0.000840025, 0.000765527, 0.000691029,
			0.000645622, 0.000600214, 0.000554806, 0.000509398, 0.00046399, 0.000452213, 0.000440436,
			0.000428658, 0.000416881, 0.000405104, 0.000411716, 0.000418329, 0.000424941, 0.000431553,
			0.000438165, 0.000455519, 0.000472873, 0.000490227, 0.00050758, 0.000524934, 0.000530133,
			0.000535333, 0.000540532, 0.000545731, 0.00055093, 0.000530044, 0.000509158, 0.000488272,
			0.000467385, 0.000446499, 0.00041957, 0.000392641, 0.000365712, 0.000338782, 0.000311853,
			0.000287016, 0.000262179, 0.000237342, 0.000212505, 0.000187668, 0.00017373, 0.000159792,
			0.000145854, 0.000131916, 0.000117978, 0.00010963, 0.000101283, 9.29E-05, 8.46E-05,
			7.62E-05, 7.33E-05, 7.03E-05, 6.73E-05, 6.44E-05, 6.14E-05, 5.80E-05,
			5.47E-05, 5.13E-05, 4.80E-05, 4.46E-05, 4.13E-05, 3.80E-05, 3.46E-05,
			3.13E-05, 2.80E-05, 2.39E-05, 1.99E-05, 1.58E-05, 1.18E-05, 7.75E-06,
			6.28E-06, 4.81E-06,
		];
		
		for i in 0..Person::cohort_count() {
			print!("{:?}\n", pop_prop * population[i] as f64 / total_pop);
		}
		for i in 0..Person::cohort_count() {
			let pop_target = target[i] * total_pop;
			if (pop_target - pop_prop * population[i] as f64).abs() > 2000.0 {
				print!(
					"Population too different: {:?}, target: {:?}. Index: {:?}\n",
					pop_prop * population[i] as f64, pop_target, i
				);
				assert!(false);
			}
		}
	}

	#[rustfmt::skip]
	#[test]
	#[ignore]
	fn generate_single() {
		let mut rng = StdRng::seed_from_u64(12);
		let population = generate_family_distribution(1_500_000, &Family::generate_alone_single, &mut rng).unwrap();
		let total_pop = population.iter().sum::<u32>() as f64;
		print!("total_pop: {:?}\n", total_pop);

		let pop_prop = 0.11;
		let target: [f64; Person::cohort_count()] = [
			0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
			0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
			0.0, 6.61E-05, 6.61E-05, 6.61E-05, 1.34E-04, 2.02E-04, 0.00026993,
			0.000337877, 0.000405824, 0.000474354, 0.000542885, 0.000611415, 0.000679945, 0.000748475,
			0.000757763, 0.00076705, 0.000776337, 0.000785625, 0.000794912, 0.000770452, 0.000745992,
			0.000721532, 0.000697072, 0.000672613, 0.000646369, 0.000620126, 0.000593883, 0.000567639,
			0.000541396, 0.000549895, 0.000558393, 0.000566892, 0.00057539, 0.000583889, 0.000611202,
			0.000638516, 0.000665829, 0.000693142, 0.000720455, 0.000763181, 0.000805907, 0.000848633,
			0.000891359, 0.000934085, 0.00098033, 0.001026574, 0.001072819, 0.001119064, 0.001165308,
			0.001180714, 0.00119612, 0.001211526, 0.001226931, 0.001242337, 0.001253977, 0.001265617,
			0.001277257, 0.001288897, 0.001300537, 0.001266873, 0.001233208, 0.001199543, 0.001165878,
			0.001132213, 0.001105016, 0.001077819, 0.001050623, 0.001023426, 0.000996229, 0.000938941,
			0.000881653, 0.000824365, 0.000767077, 0.000709789, 0.000638516, 0.000567242, 0.000495968,
			0.000424694, 0.00035342, 0.000298684, 0.000243947, 1.89E-04, 1.34E-04, 7.97E-05,
			6.44E-05, 4.91E-05,
			0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
			0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
			0.0, 6.35E-05, 6.35E-05, 6.35E-05, 1.25E-04, 1.86E-04, 0.000246739,
			0.000307813, 0.000368887, 0.000445258, 0.000521628, 0.000597998, 0.000674369, 0.000750739,
			0.000769156, 0.000787573, 0.00080599, 0.000824407, 0.000842823, 0.000824887, 0.00080695,
			0.000789013, 0.000771076, 0.000753139, 0.000735196, 0.000717252, 0.000699309, 0.000681365,
			0.000663421, 0.000675672, 0.000687922, 0.000700173, 0.000712423, 0.000724674, 0.000745752,
			0.00076683, 0.000787909, 0.000808987, 0.000830065, 0.00084329, 0.000856514, 0.000869739,
			0.000882963, 0.000896188, 0.000898692, 0.000901195, 0.000903699, 0.000906202, 0.000908706,
			0.000894274, 0.000879843, 0.000865411, 0.000850979, 0.000836547, 0.000817588, 0.00079863,
			0.000779671, 0.000760712, 0.000741753, 0.00070077, 0.000659786, 0.000618802, 0.000577818,
			0.000536835, 0.000507594, 0.000478353, 0.000449113, 0.000419872, 0.000390631, 0.000363345,
			0.000336059, 0.000308773, 0.000281488, 0.000254202, 0.000229927, 0.000205652, 0.000181378,
			0.000157103, 0.000132828, 0.000112532, 9.22356E-05, 7.19E-05, 5.16E-05, 3.13E-05,
			2.53E-05, 1.92E-05,
		];
		
		for i in 0..Person::cohort_count() {
			print!("{:?}\n", pop_prop * population[i] as f64 / total_pop);
		}
		for i in 0..Person::cohort_count() {
			let pop_target = target[i] * total_pop;
			if (pop_target - pop_prop * population[i] as f64).abs() > 200.0 {
				print!(
					"Population too different: {:?}, target: {:?}. Index: {:?}\n",
					pop_prop * population[i] as f64, pop_target, i
				);
				assert!(false);
			}
		}
	}
}
