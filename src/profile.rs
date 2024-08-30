
use std::collections::HashMap;
use std::time::Instant;

pub fn process_profiling(instants: &Vec<Instant>) -> Option<Vec<f64>> {
	if instants.len() == 0 {
		return None;
	}
	let mut times = Vec::<f64>::new();
	for (a, b) in instants.iter().clone().zip(instants.iter().skip(1)) {
		times.push(b.duration_since(*a).as_secs_f64());
	}
	Some(times)
}

pub struct Profiler {
	pub accumulators: HashMap<String, f64>,
	pub recent_instant: Instant,
}

impl Profiler {

	pub fn new() -> Self {
		Profiler {
			accumulators: HashMap::new(),
			recent_instant: Instant::now(),
		}
	}

	pub fn reset_instant(self: &mut Self) {
		self.recent_instant = Instant::now();
	}

	pub fn add_record(self: &mut Self, name: &str) {
		let elapsed = self.recent_instant.elapsed().as_secs_f64();
		let present = *self.accumulators.entry(name.to_string()).or_default();
		self.accumulators.insert(name.to_string(), elapsed + present);
		self.recent_instant = Instant::now();
	}

	pub fn print_output(self: &Self) {
		for (k, v) in self.accumulators.iter() {
			println!("{}: {:?}s", k, v);
		}
	}
}