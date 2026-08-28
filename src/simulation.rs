use nalgebra::Vector2;
use crate::body::Body;
use crate::render::FrameBuffer;

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
pub const DT: f64 = 1e-1;
pub const N_BODIES: usize = 3;

pub struct Simulation {
    pub bodies: [Body; N_BODIES],
    pub fb: FrameBuffer,
    acc_old: [Vector2<f64>; N_BODIES],
    acc_new: [Vector2<f64>; N_BODIES],
}

impl Simulation {
    pub fn new() -> Self {
        let mut rng = rand::rng();
        let mut bodies: [Body; N_BODIES] = [Body::simple(); N_BODIES];
        for (i, body) in bodies.iter_mut().enumerate() {
            body.set_random(&mut rng);
            body.set_id(i);
        }
        Self {
            bodies,
            fb: FrameBuffer::new(WIDTH, HEIGHT),
            acc_old: [Vector2::zeros(); N_BODIES],
            acc_new: [Vector2::zeros(); N_BODIES],
        }
    }

    pub fn step(&mut self) {
        for i in 0..N_BODIES {
            self.acc_old[i] = self.bodies[i].acc(&self.bodies);
        }
        for i in 0..N_BODIES {
            self.bodies[i].lpos = self.bodies[i].pos;
            self.bodies[i].pos += self.bodies[i].vel * DT + 0.5 * self.acc_old[i] * DT.powi(2);
        }
        for i in 0..N_BODIES {
            self.acc_new[i] = self.bodies[i].acc(&self.bodies);
        }
        for i in 0..N_BODIES {
            self.bodies[i].vel += 0.5 * (self.acc_old[i] + self.acc_new[i]) * DT;
        }
    }

    pub fn render(&mut self) {
        self.fb.fade();
        for body in &self.bodies {
            let screen_x = body.pos.x * (WIDTH as f64);
            let screen_y = (1.0 - body.pos.y) * (HEIGHT as f64);
            let last_screen_x = body.lpos.x * (WIDTH as f64);
            let last_screen_y = (1.0 - body.lpos.y) * (HEIGHT as f64);
            self.fb.draw_body_trail(last_screen_x, last_screen_y, screen_x, screen_y, 4, 20, 20, 20);
        }
    }

    pub fn frame(&self) -> &[u8] {
        &self.fb.pixels
    }
}
