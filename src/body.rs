extern crate nalgebra as na;
use na::{Vector2};
use rand::{Rng, RngExt};

const G: f64 = 1e-4; // gravitational constant
const EPS: f64 = 0.1; // softening parameter

#[derive(Copy, Clone)]
pub struct Body {
    id: usize,
    pub mass: f64,
    pub pos: Vector2<f64>,
    pub lpos: Vector2<f64>, // last position
    pub vel: Vector2<f64>,
}

impl PartialEq for Body {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Body {
    pub fn simple() -> Self {
        Body {
            id: 0,
            mass: 1.0,
            pos: Vector2::new(0.0, 0.0),
            lpos: Vector2::new(0.0, 0.0),
            vel: Vector2::new(0.0, 0.0),
        }
    }

    pub fn set_random<R: Rng>(&mut self, rng: &mut R) {

        // random position between 0 and 1
        self.pos = Vector2::new(0.1 + rng.random::<f64>()*0.8, 0.1 + rng.random::<f64>() * 0.8);

        // random but slow velocity
        // self.vel = Vector2::new(0.1 * (rng.random::<f64>() - 0.5), 0.1 * (rng.random::<f64>() - 0.5));
    }

    pub fn set_id(&mut self, id: usize) {
        self.id = id;
    }

    // compute acceleration on some body
    pub fn acc(&self, bodies: &[Body]) -> Vector2<f64> {
        let mut acc: Vector2<f64> = Vector2::new(0.0, 0.0);
        for other in bodies {
            if self == other { // exclude itself
                continue;
            }
            else {
                let r_ij: Vector2<f64> = other.pos - self.pos; // TODO use symmetry
                acc += G * other.mass * (r_ij)/(r_ij.norm_squared() + EPS.powi(2)).powf(3.0/2.0);
            }
        }
        return acc;
    }
}