// Bad velocity verlet N-Body code
extern crate nalgebra as na;
use na::{Vector2};
use rand::{Rng, RngExt};
use std::io::Write;

pub mod render;
pub mod body;
use crate::body::Body;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

const DT: f64 = 1e-1; // time step
const N_BODIES: usize = 6; // number of bodies to simulate


fn main() -> std::io::Result<()> {

    let mut stdout = std::io::stdout().lock();
    let mut fb = crate::render::FrameBuffer::new(WIDTH, HEIGHT);

    let mut rng = rand::rng();

    let mut bodies: [Body; N_BODIES] = [Body::simple(); N_BODIES];

    // initialize positions and IDs
    let mut i: usize = 0;
    for body in &mut bodies {
        body.set_random(&mut rng);
        body.set_id(i);
        i += 1;
    }

    let mut acc_old: [Vector2<f64>; N_BODIES] = [Vector2::zeros(); N_BODIES];
    let mut acc_new: [Vector2<f64>; N_BODIES] = [Vector2::zeros(); N_BODIES];

    // endless loop
    loop {

        // velocity verlet algorithm
        // first compute all current accelerations
        for i in 0..N_BODIES {
            acc_old[i] = bodies[i].acc(&bodies);
        }
        
        // update position
        for i in 0..N_BODIES {
            bodies[i].pos += bodies[i].vel * DT + 0.5 * acc_old[i] * DT.powi(2);
        }

        // compute new acceleration
        for i in 0..N_BODIES {
            acc_new[i] = bodies[i].acc(&bodies);
        }

        // update velocity 
        for i in 0..N_BODIES {
            bodies[i].vel += 0.5 * (acc_old[i] + acc_new[i]) * DT
        }

       // --- the actual rendering ---
        fb.clear();

        for body in &bodies {
            // scale from [-1.0, 1.0] to [0, WIDTH] bzw. [0, HEIGHT]
            // Wir multiplizieren mit 250.0, damit das System die Bildschirmhöhe gut ausnutzt
            let screen_x = (body.pos.x * 250.0) + (WIDTH as f64 / 2.0);
            
            // y is negative
            let screen_y = (-body.pos.y * 250.0) + (HEIGHT as f64 / 2.0);

            // draw planets
            fb.draw_circle(screen_x, screen_y, 5, 255, 0, 0);
        }

        // --- send bytes to mpv ---
        if stdout.write_all(&fb.pixels).is_err() {
            // in case mpv is interrupted
            break;
        }
    }

    Ok(())
}
