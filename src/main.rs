extern crate sdl3;

use sdl3::render::FPoint;
use sdl3::{event::Event, pixels::Color};
use sdl3::keyboard::Keycode;
use std::time::Instant;

mod math;

pub fn main() {
    const SCREEN_HEIGHT: u32 = 480;
    const SCREEN_WIDTH: u32 = 640;

    // Initialize SDL
    let sdl_context = sdl3::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let mut canvas = video_subsystem.window_and_renderer("rust-sdl3 demo", SCREEN_WIDTH, SCREEN_HEIGHT)
        .unwrap();

    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.clear();

    let mut event_pump = sdl_context.event_pump().unwrap();
    let mut last_frame = Instant::now();

    'running: loop {
        // Calculate delta time
        let _current_time = last_frame.elapsed().as_millis();
        last_frame = Instant::now();

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit {..} |
                Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                    break 'running
                },
                _ => {}
            }
        }

        // Draw lines
        canvas.set_draw_color(Color::RGB(255, 255, 255));
        canvas.draw_line(FPoint::new(0.0, 0.0), FPoint::new(SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32)).unwrap();
        
        canvas.present();
    }
}