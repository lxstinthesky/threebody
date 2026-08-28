extern crate nalgebra as na;

pub mod body;
pub mod render;
pub mod simulation;
pub mod sink;
pub mod wallpaper;

use simulation::Simulation;
use sink::FrameSink;
use std::time::{Duration, Instant};

const TARGET_FPS: u64 = 60;
const FRAME_TIME: Duration = Duration::from_micros(1_000_000 / TARGET_FPS);

fn print_help() {
    eprintln!("threebody - N-Body live wallpaper for GNOME Wayland");
    eprintln!("Usage: threebody [OPTIONS]");
    eprintln!("  --wallpaper  Live desktop background via SHM + Shell extension @ 60fps");
    eprintln!("  --stdout     Stream raw RGBA frames to stdout @ 60fps");
    eprintln!("  --help       Show this help");
}

fn run_with_sink(sink: &mut dyn FrameSink) -> std::io::Result<()> {
    let mut sim = Simulation::new();
    loop {
        let frame_start = Instant::now();
        sim.step();
        sim.render();
        if sink.submit(sim.frame()).is_err() {
            break;
        }
        let elapsed = frame_start.elapsed();
        if elapsed < FRAME_TIME {
            std::thread::sleep(FRAME_TIME - elapsed);
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let use_wallpaper = args.iter().any(|a| a == "--wallpaper");
    let use_help = args.iter().any(|a| a == "--help" || a == "-h");

    if use_help {
        print_help();
        return Ok(());
    }

    if use_wallpaper {
        match wallpaper::GnomeWallpaperSink::new(simulation::WIDTH, simulation::HEIGHT) {
            Ok(mut sink) => {
                eprintln!("Running as GNOME live wallpaper ({}x{} @ 60fps)", sink.width(), sink.height());
                eprintln!("Writing SHM to {} (consumed by GNOME Shell extension)", sink.path().display());
                return run_with_sink(&mut sink);
            }
            Err(e) => {
                eprintln!("GNOME wallpaper failed: {e}");
                return Err(std::io::Error::new(std::io::ErrorKind::Other, e));
            }
        }
    }

    let mut sink = sink::StdoutSink::new(simulation::WIDTH, simulation::HEIGHT);
    run_with_sink(&mut sink)
}
