# threebody — N-Body Live Wallpaper for GNOME Wayland

A Rust N-Body simulator (Velocity Verlet) that renders as a **live desktop background** on GNOME Wayland.

## Enable Direnv

```
direnv allow
```

## Build

### The Nix Way
```
nix build
nix run -- --wallpaper
```

### The Rust Way
```
cargo build --release
cargo run -- --wallpaper
```

## Usage

```
threebody --wallpaper  # Live wallpaper (GNOME Wayland)
threebody --stdout     # Raw RGBA to stdout
threebody --help       # Help
```

### GNOME Wayland Live Wallpaper

`--wallpaper` writes frames to `/tmp/threebody-live-wallpaper.png` and updates GNOME via:

```
gsettings set org.gnome.desktop.background picture-uri file:///tmp/threebody-live-wallpaper.png
gsettings set org.gnome.desktop.background picture-uri-dark file:///tmp/threebody-live-wallpaper.png
gsettings set org.gnome.desktop.background picture-options zoom
```

Runs at ~20fps (every 3rd simulation frame). Throttled to avoid `gsettings` spam.

**Autostart:** Add to GNOME Startup Applications:
```
threebody --wallpaper
```
Or systemd user service:
```
mkdir -p ~/.config/systemd/user
cat > ~/.config/systemd/user/threebody.service <<EOF
[Unit]
Description=threebody live wallpaper
After=graphical-session.target

[Service]
ExecStart=%h/Code/threebody/target/release/threebody-bin --wallpaper
Restart=on-failure

[Install]
WantedBy=default.target
EOF
systemctl --user enable --now threebody
```

**Restore static wallpaper:**
```
gsettings set org.gnome.desktop.background picture-uri file:///usr/share/backgrounds/gnome/adwaita-l.jpg
```

## Architecture

* `src/simulation.rs` — `Simulation` struct: Velocity Verlet integration (`DT=0.1`, `N_BODIES=3`)
* `src/body.rs` — `Body` mass/position/velocity, softened gravity (`G=1e-4`, `EPS=0.1`)
* `src/render.rs` — `FrameBuffer` RGBA 1920×1080, `fade()` + `draw_body_trail()`
* `src/sink.rs` — `FrameSink` trait: `StdoutSink`, `MemorySink`
* `src/wallpaper.rs` — `GnomeWallpaperSink`: PNG encode + `gsettings` updates for GNOME Wayland
* `src/main.rs` — CLI dispatch, `run_with_sink()` loop
