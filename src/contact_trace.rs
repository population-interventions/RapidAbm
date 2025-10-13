use rand::rngs::StdRng;
use std::error::Error;

use crate::draw_reader::DrawParams;
use crate::observer::{Observer, OutEntry};
use crate::param_readers::track_params::TrackParameters;
use crate::policy::Policy;
use crate::simulation::SimConfig;

use crate::dist;

pub struct ContactTrace {
	pub pervasive_track_chance: f64,
	traces_remaining_today: u32,
	daily_trace_limit: f64,
	daily_trace_limit_std: f64,
	hit_adjust_average_days: u32,
	disable_component: bool,
	healthy_calls_per_case: f64,
	draw_params: TrackParameters,
	rng: StdRng,
}

impl ContactTrace {
	pub fn new(config: &SimConfig, draw_params: &DrawParams, rng: StdRng) -> Result<Self, Box<dyn Error>> {
		Ok(ContactTrace {
			pervasive_track_chance: draw_params.track.pervasive_track_chance,
			daily_trace_limit: draw_params.track.daily_trace_limit,
			daily_trace_limit_std: draw_params.track.daily_trace_limit_std,
			draw_params: draw_params.track.clone(),
			hit_adjust_average_days: config.track.hit_adjust_average_days,
			traces_remaining_today: 0,
			healthy_calls_per_case: 1.0,
			disable_component: config.track.disable_contact_tracing,
			rng: rng,
		})
	}

	pub fn pervasive_track(self: &mut Self) -> bool {
		!self.disable_component && dist::with_probability(self.pervasive_track_chance, &mut self.rng)
	}

	pub fn daily_traces_remaining(self: &Self) -> bool {
		!self.disable_component && self.traces_remaining_today > 0
	}

	pub fn use_daily_trace(self: &mut Self, observer: &mut Observer) {
		observer.add_healthy_tracks_for_found_case(self.healthy_calls_per_case);
		self.traces_remaining_today -= 1;
	}

	pub fn reset_daily_traces_remaining(self: &mut Self, policy: &Policy, observer: &Observer) -> Result<(), Box<dyn Error>> {
		let total_calls = dist::draw_normal(
			self.daily_trace_limit * policy.get_trace_mult(),
			self.daily_trace_limit_std * policy.get_trace_mult(),
			0.0,
			(self.daily_trace_limit * policy.get_trace_mult() * 2.0),
			&mut self.rng,
		)?;
		let mut contacts = 0.0;
		let mut infections = 0.0;
		for i in 0..(self.hit_adjust_average_days as usize) {
			if let Some(day_data) = observer.get_previous_status(i + 1) {
				contacts += day_data.new_community_contact as f64;
				infections += day_data.new_community_infected as f64;
			}
		}
		let contacts = contacts / (self.hit_adjust_average_days as f64);
		let infections = infections / (self.hit_adjust_average_days as f64);
		let hit_factor = if contacts > total_calls { infections / contacts } else { 1.0 };
		self.traces_remaining_today = (total_calls * hit_factor).round() as u32;
		self.healthy_calls_per_case = (contacts / infections.max(1.0) - 1.0).max(0.0);
		Ok(())
	}

	#[cfg_attr(rustfmt, rustfmt_skip)]
	pub fn write_init_state(self: &Self) -> Vec<OutEntry> {
		let mut output = Vec::<OutEntry>::new();
		output.push(OutEntry::new("trace", 0, "daily_trace_limit", self.daily_trace_limit));
		output.push(OutEntry::new("trace", 0, "daily_trace_limit_std", self.daily_trace_limit_std));
		output.push(OutEntry::new("trace", 0, "pervasive_track_chance", self.pervasive_track_chance));
		output.push(OutEntry::new("trace", 0, "notice_chance", self.draw_params.notice_chance));
		output.push(OutEntry::new("trace", 0, "asymptomatic_notice_mult", self.draw_params.asymptomatic_notice_mult));
		output.push(OutEntry::new("trace", 0, "track_chance", self.draw_params.track_chance));
		output.push(OutEntry::new("trace", 0, "asymptomatic_track_mult", self.draw_params.asymptomatic_track_mult));
		output.push(OutEntry::new("trace", 0, "track_from_notice_chance", self.draw_params.track_from_notice_chance));
		output
	}
}
