use crate::Particle;
use crate::Vector2;
use std::f32::consts::PI;

const REST_DENSITY: f32 = 1.0023291; // 1.0023291
const FLUID_STIFFNESS: f32 = 800.0; // 800.0
const MASS: f32 = 1.0; // 1.0
const VISCOSITY: f32 = 0.5; // 0.5
const INTERACTION_DISTANCE: f32 = 3.0; // 3.0
const WALL_DENSITY: f32 = 3.0; // 3.0
const WALL_FRICTION: f32 = 1.0; // 1.0
const GRAVITY: Vector2 = Vector2 { x: 0.0, y: 10.0 }; // x: 0.0, y: 10.0
const MAX_PARTICLE_VELOCITY: f32 = 15.0;

pub fn step(mut parts: &mut Vec<Particle>, mut walls: &mut Vec<Particle>, dt: f32) {
    calc_density_pressure(&mut parts, &mut walls);
    pressure_force(&mut parts, &mut walls);
    viscosity_force(&mut parts);
    update_particles(&mut parts, dt);
}

pub fn compute_walls(walls: &mut Vec<Particle>) {
    let len = walls.iter().len();
    for i in 0..len {
        let mut sum = 0.0;
        for j in 0..len {
            let dist = (walls[i].pos - walls[j].pos).len();
            sum += poly6(dist, INTERACTION_DISTANCE);
        }
        walls[i].pressure = WALL_DENSITY / sum;
    }
}

pub fn add_particle(arr: &mut Vec<Particle>, pos: Vector2) {
    arr.push(Particle::new(pos));
}

// Weights for fluid simulation
fn poly6(r: f32, h: f32) -> f32 {
    if r > h {
        return 0.0;
    }

    (4.0 / (PI * h.powi(8))) * ((h * h) - (r * r)).powi(3)
}

fn spiky_grad(r: f32, h: f32) -> f32 {
    if r > h {
        return 0.0;
    }

    (30.0 / (PI * h.powi(5))) * (h - r).powi(2)
}

fn visc_laplacian(r: f32, h: f32) -> f32 {
    if r > h {
        return 0.0;
    }

    40.0 / (PI * h.powi(5)) * (h - r)
}

// Density and pressure calulations for the particles
fn calc_density_pressure(parts: &mut Vec<Particle>, walls: &mut Vec<Particle>) {
    let len = parts.iter().len();
    for i in 0..len {
        let mut sum = 0.0;

        for j in 0..len {
            let dist = (parts[i].pos - parts[j].pos).len();
            sum += MASS * poly6(dist, INTERACTION_DISTANCE);
        }
        for w in 0..walls.iter().len() {
            let dist = (parts[i].pos - walls[w].pos).len();
            sum += walls[w].pressure * poly6(dist, INTERACTION_DISTANCE);
        }
        parts[i].dens = sum;
        parts[i].pressure = FLUID_STIFFNESS * (parts[i].dens - REST_DENSITY);
    }
}

// Force calculations
fn pressure_force(parts: &mut Vec<Particle>, walls: &mut Vec<Particle>) {
    let len = parts.iter().len();
    for i in 0..len {
        parts[i].force = Vector2::zero(); // Reset force vector

        for j in 0..len {
            let disp = parts[i].pos - parts[j].pos;
            let dist = disp.len();
            if i == j || dist >= INTERACTION_DISTANCE || dist < 1e-6 {
                continue;
            }
            let big_p = MASS * (parts[i].pressure + parts[j].pressure) / (2.0 * parts[j].dens)
                * spiky_grad(dist, INTERACTION_DISTANCE);
            parts[i].force += big_p * disp / dist;
        }
        for w in 0..walls.iter().len() {
            let disp = parts[i].pos - walls[w].pos;
            let dist = disp.len();
            if dist >= INTERACTION_DISTANCE || dist < 1e-6 {
                continue;
            }
            let j =
                parts[i].pressure.max(0.0) / parts[i].dens * spiky_grad(dist, INTERACTION_DISTANCE);
            parts[i].force += walls[w].pressure * j * disp / dist;
            let vx = (parts[i].vel.x * disp.x) + (parts[i].vel.y * disp.y);
            let nu = WALL_FRICTION * INTERACTION_DISTANCE * FLUID_STIFFNESS.sqrt()
                / (2.0 * parts[i].dens);
            let big_pi = -nu * vx.min(0.0)
                / (dist * dist + 0.01 * INTERACTION_DISTANCE * INTERACTION_DISTANCE);
            let strength =
                parts[i].dens * walls[w].pressure * big_pi * spiky_grad(dist, INTERACTION_DISTANCE);
            parts[i].force += strength * disp / dist;
        }
    }
}

fn viscosity_force(parts: &mut Vec<Particle>) {
    let len = parts.iter().len();
    for i in 0..len {
        for j in 0..len {
            let dist = (parts[i].pos - parts[j].pos).len();
            if i == j || dist >= INTERACTION_DISTANCE || dist < 1e-6 {
                continue;
            }
            let big_v =
                VISCOSITY * MASS / (parts[j].dens) * visc_laplacian(dist, INTERACTION_DISTANCE);
            let del_v = parts[j].vel - parts[i].vel;
            parts[i].force += big_v * del_v;
        }
    }
}

// Integration
fn update_particles(parts: &mut Vec<Particle>, dt: f32) {
    let len = parts.iter().len();
    for i in 0..len {
        let acc = parts[i].force / parts[i].dens + GRAVITY;
        parts[i].vel += acc * dt;
        let velocity = Vector2::new(
            parts[i]
                .vel
                .x
                .min(MAX_PARTICLE_VELOCITY)
                .max(-MAX_PARTICLE_VELOCITY),
            parts[i]
                .vel
                .y
                .min(MAX_PARTICLE_VELOCITY)
                .max(-MAX_PARTICLE_VELOCITY),
        );
        parts[i].pos += velocity * dt;
    }
}
