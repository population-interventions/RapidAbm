use rand::distributions::{Normal, Distribution};
use rand::{rngs::StdRng, RngCore, SeedableRng};

pub fn rounded_normal_dist(mean: f64, std: f64, rng: &mut StdRng) -> u32 {
	let normal = Normal(mean, std);
	u32::round(f64::max(0, normal.sample(&mut rng)))
}
