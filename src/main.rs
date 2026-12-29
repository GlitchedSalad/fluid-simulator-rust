use std::io::{self, IsTerminal};
use std::time::{Duration, Instant};

mod particle;
mod physics;
mod render;
mod vector;

use particle::Particle;
use vector::Vector2;

const FIXED_DT: f32 = 1.0 / 60.0;
const FIXED_STEP: Duration = Duration::from_nanos((FIXED_DT * 1_000_000_000.0) as u64);
const MAX_FRAME_TIME: Duration = Duration::from_millis(250);

fn main() {
    if io::stdin().is_terminal() {
        println!(
            "No input piped.\nUsage:\n\tcargo run --release < scene.txt\n  or\tcat scene.txt | cargo run --release\n  or\t./fluid_sim < scene.txt"
        );
        return;
    }

    let input = io::read_to_string(io::stdin()).expect("Failed to read from stdin");

    let mut parts: Vec<Particle> = Vec::new();
    let mut walls: Vec<Particle> = Vec::new();

    // input particles
    {
        let mut x = 0;
        let mut y = 0;

        for c in input.chars() {
            match c {
                '#' => {
                    physics::add_particle(&mut walls, Vector2::new(x as f32, y as f32));
                    physics::add_particle(&mut walls, Vector2::new(x as f32, (y + 1) as f32));
                }
                c if !c.is_whitespace() => {
                    physics::add_particle(&mut parts, Vector2::new(x as f32, y as f32));
                    physics::add_particle(&mut parts, Vector2::new(x as f32, (y + 1) as f32));
                }
                '\n' => {
                    y += 2;
                    x = 0;
                    continue;
                }
                _ => {}
            }
            x += 1;
        }
    }

    // precompute wall pressure (psi)
    physics::compute_walls(&mut walls);

    let mut previous_time = Instant::now();
    let mut accumulator = Duration::ZERO;

    // main loop
    loop {
        let current_time = Instant::now();
        let mut frame_time = current_time.saturating_duration_since(previous_time);
        previous_time = current_time;

        if frame_time > MAX_FRAME_TIME {
            frame_time = MAX_FRAME_TIME;
        }

        accumulator += frame_time;

        while accumulator >= FIXED_STEP {
            physics::step(&mut parts, &mut walls, FIXED_DT);
            accumulator -= FIXED_STEP;
        }
        render::render(&mut parts, &mut walls);
        std::thread::sleep(Duration::from_millis(16));
    }
}
