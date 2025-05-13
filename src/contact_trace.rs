use rand::rngs::StdRng;
use std::error::Error;

use draw_reader::DrawParams;
use observer::Observer;
use policy::Policy;
use observer::DayData;
use simulation::SimConfig;

use dist;

pub struct ContactTrace {
	pub pervasive_track_chance: f64,
	traces_remaining_today: u32,
	daily_trace_limit: f64,
	daily_trace_limit_std: f64,
	hit_adjust_average_days: u32,
	disable_component: bool,
	rng: StdRng,
}

impl ContactTrace {
	pub fn new(config: &SimConfig, draw_params: &DrawParams, rng: StdRng) -> Result<Self, Box<dyn Error>> {
		Ok(ContactTrace {
			pervasive_track_chance: draw_params.track.pervasive_track_chance,
			daily_trace_limit: draw_params.track.daily_trace_limit,
			daily_trace_limit_std: draw_params.track.daily_trace_limit_std,
			hit_adjust_average_days: config.track.hit_adjust_average_days,
			traces_remaining_today: 0,
			disable_component: config.track.disable_contact_tracing,
			rng: rng,
		})
	}

	pub fn daily_traces_remaining(self: &Self) -> bool {
		!self.disable_component && self.traces_remaining_today > 0
	}

	pub fn use_daily_trace(self: &mut Self) {
		self.traces_remaining_today -= 1;
	}

	pub fn reset_daily_races_remaining(self: &mut Self, policy: &Policy, observer: &Observer) -> Result<(), Box<dyn Error>> {
		let total_calls = dist::draw_normal(
			self.daily_trace_limit * policy.get_trace_mult(),
			self.daily_trace_limit_std * policy.get_trace_mult(),
			0.0,
			(self.daily_trace_limit * policy.get_trace_mult() * 2.0),
			&mut self.rng,
		)?;
		let mut contacts = 0;
		let mut infections = 0;
		for i in 0..(self.hit_adjust_average_days as usize) {
			if let Some(day_data) = observer.get_previous_status(i + 1) {
				contacts += day_data.new_community_contact;
				infections += day_data.new_community_infected;
			}
		}
		let hit_factor = if contacts > (total_calls as u32) * self.hit_adjust_average_days {
			(infections as f64) / (contacts as f64)
		} else {
			1.0
		};
		self.traces_remaining_today = (total_calls * hit_factor).round() as u32;
		Ok(())
	}
}
