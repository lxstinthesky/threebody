// Bad velocity verlet N-Body code

extern crate nalgebra as na;
use na::{Vector2};
use rand::{Rng, RngExt};

const G: f64 = 1e-6; // gravitational constant
const DT: f64 = 1e-4; // time step
const EPS: f64 = 1e-6; // softening parameter
const N_BODIES: usize = 3; // number of bodies to simulate

#[derive(Copy, Clone)]
struct Body {
    id: usize,
    mass: f64,
    pos: Vector2<f64>,
    vel: Vector2<f64>,
}

impl PartialEq for Body {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Body {
    fn simple() -> Self {
        Body {
            id: 0,
            mass: 1.0,
            pos: Vector2::new(0.0, 0.0),
            vel: Vector2::new(0.0, 0.0),
        }
    }

    fn set_random_pos<R: Rng>(&mut self, rng: &mut R) {
        self.pos = Vector2::new(rng.random::<f64>(), rng.random::<f64>());
    }

    fn set_id(&mut self, id: usize) {
        self.id = id;
    }

    fn acc(&self, bodies: &[Body; N_BODIES]) -> Vector2<f64> {
        let mut acc: Vector2<f64> = Vector2::new(0.0, 0.0);
        for other in bodies {
            if self == other {
                continue;
            }
            else {
                let r_ij: Vector2<f64> = other.pos - self.pos;
                acc += G * other.mass * (r_ij)/(r_ij.norm_squared() + EPS.powi(2)).powf(3.0/2.0);
            }
        }

        return acc;
    }
}

fn main() {

    let mut rng = rand::rng();

    let mut bodies: [Body; N_BODIES] = [Body::simple(); N_BODIES];

    // initialize positions and IDs
    let mut i: usize = 0;
    for body in &mut bodies {
        body.set_random_pos(&mut rng);
        body.set_id(i);
        i += 1;
    }

    let mut acc_old: [Vector2<f64>; N_BODIES] = [Vector2::zeros(); N_BODIES];
    let mut acc_new: [Vector2<f64>; N_BODIES] = [Vector2::zeros(); N_BODIES];

    // endless loop
    'time_loop: loop {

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

       for body in bodies {
        println!("New position for {:?} is {:?}", body.id, body.pos)
       }
    }
}
