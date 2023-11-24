use gif::{Encoder, Frame, Repeat};
use std::borrow::Cow;
use std::fs::File;
use std::{cell::RefCell, default::Default, error::Error, path::Path, rc::Rc};

use agent::Agent;

pub struct Gif {
	encoder: gif::Encoder<File>,
	width: u16,
	height: u16,
	pixels_per_patch: f64,
}

impl Gif {
	pub fn new(name: String, width: u16, height: u16) -> Gif {
		let pixels_per_patch = 4;
		let width = width * pixels_per_patch;
		let height = height * pixels_per_patch;
		let image = File::create(name).unwrap();
		let mut encoder = gif::Encoder::new(image, width, height, &[]).unwrap();
		encoder.set_repeat(Repeat::Infinite).unwrap();
		Gif {
			encoder: encoder,
			width: width,
			height: height,
			pixels_per_patch: f64::from(pixels_per_patch),
		}
	}

	pub fn add_frame(self: &mut Self, agents: &Vec<Rc<RefCell<Agent>>>) {
		let mut pixels: Vec<u8> = vec![90; usize::from(self.width) * usize::from(self.height) * 3];
		for ref_agent in agents.iter() {
			let agent = &ref_agent.borrow();
			let pos = (3 * f64::floor(agent.location.x * self.pixels_per_patch) as usize)
				+ (usize::from(self.width) * 3)
					* (f64::floor(agent.location.y * self.pixels_per_patch) as usize);
			if agent.infection.is_some() {
				pixels[pos] = 255;
				pixels[pos + 1] = 60;
				pixels[pos + 2] = 60;
			} else if agent.previous_infection.is_some() {
				pixels[pos] = 255;
				pixels[pos + 1] = 255;
				pixels[pos + 2] = 60;
			} else {
				pixels[pos] = 60;
				pixels[pos + 1] = 255;
				pixels[pos + 2] = 60;
			}
		}

		let frame = gif::Frame::from_rgb(self.width, self.height, &mut *pixels);
		self.encoder.write_frame(&frame).unwrap();
	}
}

pub fn gif_example() {
	let color_map = &[0xFF, 0xFF, 0xFF, 0, 0, 0];
	let (width, height) = (6, 6);
	let mut beacon_states = [
		[
			0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0,
			0, 0, 0, 0,
		],
		[
			0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0,
			0, 0, 0, 0,
		],
	];
	let mut image = File::create("beacon.gif").unwrap();
	let mut encoder = Encoder::new(&mut image, width, height, color_map).unwrap();
	encoder.set_repeat(Repeat::Infinite).unwrap();
	for state in &beacon_states {
		let mut frame = Frame::default();
		frame.width = width;
		frame.height = height;
		frame.buffer = Cow::Borrowed(&*state);
		encoder.write_frame(&frame).unwrap();
	}

	// Get pixel data from some source
	let mut pixels: Vec<u8> = vec![0; 30_000];
	// Create frame from data
	let frame = gif::Frame::from_rgb(100, 100, &mut *pixels);
	// Create encoder
	let mut image = File::create("indexed_color.gif").unwrap();
	let mut encoder = gif::Encoder::new(&mut image, frame.width, frame.height, &[]).unwrap();
	// Write frame to file
	encoder.write_frame(&frame).unwrap();
}
