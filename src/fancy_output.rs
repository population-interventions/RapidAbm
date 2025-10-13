use gif::Repeat;
use std::fs::File;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

use crate::agent::Agent;

pub struct Gif {
	encoder: gif::Encoder<File>,
	width: u16,
	height: u16,
	pixels_per_patch: f64,
}

impl Gif {
	pub fn new(name: String, out_path: &Box<PathBuf>, width: u16, height: u16) -> Gif {
		let pixels_per_patch = 4;
		let width = width * pixels_per_patch;
		let height = height * pixels_per_patch;
		let gif_file_path = out_path.join(PathBuf::from(name));
		println!("Gif path: {:?}", gif_file_path);
		let image = File::create(gif_file_path).unwrap();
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
			let pos = (3 * f64::floor(agent.patch.x as f64 * self.pixels_per_patch) as usize)
				+ (usize::from(self.width) * 3) * (f64::floor(agent.patch.y as f64 * self.pixels_per_patch) as usize);
			if agent.infection.is_some() {
				pixels[pos] = 255;
				pixels[pos + 1] = 60;
				pixels[pos + 2] = 60;
			} else if agent.previous_infection.is_some() {
				pixels[pos] = 255;
				pixels[pos + 1] = 255;
				pixels[pos + 2] = 60;
			} else {
				pixels[pos] = (pixels[pos] + 2).min(255).max(150);
				pixels[pos + 1] = if agent.person_type.age > 20 { 20 } else { 240 };
				pixels[pos + 2] = 20 + (agent.person_type.age * 2) as u8;
			}
		}

		let frame = gif::Frame::from_rgb(self.width, self.height, &mut *pixels);
		self.encoder.write_frame(&frame).unwrap();
	}
}
