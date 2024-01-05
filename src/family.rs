use rand::{rngs::StdRng, Rng, RngCore, SeedableRng};
use std::error::Error;

use crate::dist::{self, RandomItem};
use crate::MAX_AGE;

use agent;

#[derive(PartialEq, Debug, Clone)]
pub enum FamilyGenerator {
	Normal,
	Huge,
}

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
		(self.age
			+ if self.sex == Sex::Female {
				0
			} else {
				MAX_AGE as u32
			}) as usize
	}

	pub const fn cohort_count() -> usize {
		(MAX_AGE * 2) as usize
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
	fn generate_family_with_children(
		child_dist: &Vec<RandomItem<i32>>,
		family_age_offset: i32,
		family_age_lower: i32,
		family_age_std: f64,
		male_child_chance: f64,
		child_age_std: f64,
		child_age_max: i32,
		has_father: bool,
		has_mother: bool,
		father_age_offset: f64,
		father_age_std: f64,
		mother_age_offset: f64,
		mother_age_std: f64,
		home: &agent::HomeType,
		rng: &mut StdRng,
	) -> Result<Self, Box<dyn Error>> {
		let child_count: i32 = dist::pick_random_option(child_dist, rng)?;
		let family_age: f64 = f64::max(
			dist::draw_normal(
				((child_count - 1) * 2 + family_age_offset) as f64,
				family_age_std,
				((child_count - 1) * 2 + family_age_lower) as f64,
				35.0,
				rng,
			)?,
			(child_count - 1) as f64,
		);
		let parent_age: f64 = dist::draw_normal(37.5 + family_age * 1.5, 5.0, 22.5 + family_age, 87.5, rng)?;
		let mut family = Family { members: Vec::new() };
		if has_mother {
			family.members.push(Person::new(
				Sex::Female,
				dist::draw_normal_integer(parent_age + mother_age_offset, mother_age_std, 0, MAX_AGE, rng)?
					as u32,
				home,
			));
		}
		if has_father {
			family.members.push(Person::new(
				Sex::Male,
				dist::draw_normal_integer(parent_age + father_age_offset, father_age_std, 0, MAX_AGE, rng)?
					as u32,
				home,
			));
		}
		for i in 0..child_count {
			family.members.push(Person::new(
				dist::draw_sex(male_child_chance, rng),
				dist::draw_normal_integer(family_age - (i * 2) as f64, child_age_std, 0, child_age_max, rng)?
					as u32,
				home,
			));
		}
		Ok(family)
	}

	fn generate_group_family(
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
		for i in 0..person_count {
			family.members.push(Person::new(
				dist::draw_sex(male_chance, rng),
				dist::draw_normal_integer(family_age, age_std, 0, MAX_AGE, rng)? as u32,
				home,
			));
		}
		Ok(family)
	}

	fn generate_single_two_parent_family(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let child_dist = &vec![
			RandomItem::new(0.32, 1),
			RandomItem::new(0.27, 2),
			RandomItem::new(0.18, 3),
			RandomItem::new(0.12, 4),
			RandomItem::new(0.06, 5),
			RandomItem::new(0.05, 6),
		];
		Self::generate_family_with_children(
			child_dist,
			3,
			-2,
			15.0,
			0.52,
			6.0,
			35,
			true,
			true,
			-0.5,
			10.0,
			-2.5,
			3.0,
			&agent::HomeType::Basic,
			rng,
		)
	}

	fn generate_single_female_parent_family(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let child_dist = &vec![
			RandomItem::new(0.42, 1),
			RandomItem::new(0.30, 2),
			RandomItem::new(0.16, 3),
			RandomItem::new(0.07, 4),
			RandomItem::new(0.03, 5),
			RandomItem::new(0.01, 6),
			RandomItem::new(0.01, 7),
		];
		Self::generate_family_with_children(
			child_dist,
			10,
			-2,
			5.0,
			0.52,
			10.0,
			40,
			false,
			true,
			-0.5,
			10.0,
			-2.5,
			14.0,
			&agent::HomeType::Basic,
			rng,
		)
	}

	fn generate_single_male_parent_family(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let child_dist = &vec![
			RandomItem::new(0.42, 1),
			RandomItem::new(0.30, 2),
			RandomItem::new(0.16, 3),
			RandomItem::new(0.07, 4),
			RandomItem::new(0.03, 5),
			RandomItem::new(0.01, 6),
			RandomItem::new(0.01, 7),
		];
		Self::generate_family_with_children(
			child_dist,
			10,
			-2,
			5.0,
			0.52,
			10.0,
			40,
			true,
			false,
			12.5,
			6.0,
			-2.5,
			3.0,
			&agent::HomeType::Basic,
			rng,
		)
	}

	fn generate_old_single_group(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let size_dist = &vec![
			RandomItem::new(0.80, 2),
			RandomItem::new(0.08, 3),
			RandomItem::new(0.05, 4),
			RandomItem::new(0.05, 5),
			RandomItem::new(0.02, 6),
		];
		Self::generate_group_family(
			size_dist,
			62.0,
			14.0,
			45,
			100,
			0.52,
			2.0,
			&agent::HomeType::Basic,
			rng,
		)
	}

	fn generate_young_single_group(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let size_dist = &vec![
			RandomItem::new(0.80, 2),
			RandomItem::new(0.08, 3),
			RandomItem::new(0.05, 4),
			RandomItem::new(0.05, 5),
			RandomItem::new(0.02, 6),
		];
		Self::generate_group_family(
			size_dist,
			30.0,
			9.0,
			15,
			50,
			0.52,
			2.0,
			&agent::HomeType::Basic,
			rng,
		)
	}

	fn generate_alone_single_old(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let mut family = Family { members: Vec::new() };
		family.members.push(pick_via_function!(
			Person,
			rng,
			(0.33, |r: &mut StdRng| -> Result<Person, Box<dyn Error>> {
				Ok(Person::new(
					Sex::Male,
					dist::draw_normal_integer(62.0, 16.0, 35, 100, r)? as u32,
					&agent::HomeType::Basic,
				))
			}),
			(0.67, |r: &mut StdRng| -> Result<Person, Box<dyn Error>> {
				Ok(Person::new(
					Sex::Female,
					dist::draw_normal_integer(65.0, 16.0, 38, 105, r)? as u32,
					&agent::HomeType::Basic,
				))
			})
		));
		Ok(family)
	}

	fn generate_alone_single_young(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let mut family = Family { members: Vec::new() };
		family.members.push(pick_via_function!(
			Person,
			rng,
			(0.33, |r: &mut StdRng| -> Result<Person, Box<dyn Error>> {
				Ok(Person::new(
					Sex::Male,
					dist::draw_normal_integer(25.0, 10.0, 15, 45, r)? as u32,
					&agent::HomeType::Basic,
				))
			}),
			(0.67, |r: &mut StdRng| -> Result<Person, Box<dyn Error>> {
				Ok(Person::new(
					Sex::Female,
					dist::draw_normal_integer(25.0, 10.0, 15, 45, r)? as u32,
					&agent::HomeType::Basic,
				))
			})
		));
		Ok(family)
	}

	fn generate_basic_family(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		Ok(pick_via_function!(
			Family,
			rng,
			(0.30, Self::generate_alone_single_old),
			(0.02, Self::generate_alone_single_young),
			(0.33, Self::generate_single_female_parent_family),
			(0.04, Self::generate_single_male_parent_family),
			(0.18, Self::generate_single_two_parent_family),
			(0.03, Self::generate_young_single_group),
			(0.10, Self::generate_old_single_group)
		))
	}

	pub fn get_random_family(home: &agent::HomeType, rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		match home {
			agent::HomeType::Basic => Self::generate_basic_family(rng),
		}
	}

	fn generate_huge_family(rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		let size_dist = &vec![RandomItem::new(1.0, 250)];
		Self::generate_group_family(
			size_dist,
			62.0,
			14.0,
			45,
			100,
			0.52,
			2.0,
			&agent::HomeType::Basic,
			rng,
		)
	}

	pub fn get_huge_family(home: &agent::HomeType, rng: &mut StdRng) -> Result<Self, Box<dyn Error>> {
		Self::generate_huge_family(rng)
	}

	pub fn get_flat_family(
		home: &agent::HomeType,
		rng: &mut StdRng,
	) -> Result<[f64; Person::cohort_count()], Box<dyn Error>> {
		let mut people: [f64; Person::cohort_count()] = [0.0; Person::cohort_count()];
		let mut family = Self::get_random_family(&home, rng)?;
		for person in family.members.iter() {
			people[person.to_index()] += 1.0;
		}
		Ok(people)
	}
}

pub fn generate_family_distribution(
	iterations: usize,
	rng: &mut StdRng,
) -> Result<[u32; Person::cohort_count()], Box<dyn Error>> {
	let mut people: [u32; Person::cohort_count()] = [0; Person::cohort_count()];
	for _i in 0..iterations {
		let home = agent::HomeType::Basic;
		let mut family = Family::get_random_family(&home, rng)?;
		for person in family.members.iter() {
			people[person.to_index()] += 1;
		}
	}
	Ok(people)
}
