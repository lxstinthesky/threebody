# threebody — N-Body Live Wallpaper for GNOME Wayland

A Rust N-Body simulator using Velocity Verlet integration, rendered as a **smooth 60 FPS live desktop background** for GNOME on Wayland.

The simulation computes gravitational interaction between three bodies with softened potentials and renders fading trails into a 1920×1080 RGBA framebuffer. Frames are written to shared memory (`/dev/shm/threebody-shm.rgba`) and composited directly by Mutter via a GNOME Shell extension — zero-copy, vsynced, and without disk I/O stutter.

## Prerequisites

* **NixOS** with flakes enabled + **GNOME 45–50** on **Wayland** (`echo $XDG_SESSION_TYPE` → `wayland`)
* Or any GNOME Wayland distro with Rust 1.70+ (for `cargo` build)

Verify your session:
```bash
echo $XDG_SESSION_TYPE  # → wayland
gnome-shell --version   # → GNOME Shell 45+
```

## NixOS Installation (All-in-One, Recommended)

This repository is a flake that packages the binary **and** the Shell extension together — like any `gnomeExtensions.*` in `nixpkgs` (`arcmenu`, `pano`, etc. via `pkgs/desktops/gnome/extensions/`).

The flake exposes:
* `packages.x86_64-linux.threebody` — Rust binary (`threebody`/`threebody-bin`)
* `packages.x86_64-linux.threebody-extension` — `stdenv.mkDerivation` for `threebody@henrik.local` (`passthru.extensionUuid`, installs to `share/gnome-shell/extensions/`)
* `packages.x86_64-linux.threebody-all` / `default` — `symlinkJoin` of both (binary + extension) — **all-in-one**
* `overlays.default` — adds `gnomeExtensions.threebody` and `threebody` to `pkgs`
* `nixosModules.default` — declarative option `services.threebody-wallpaper.enable`

### Option 1: Declarative NixOS Module (one line)

Add the flake as input in your system `flake.nix`:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    threebody.url = "path:/home/henrik/Code/threebody"; # or github:henrik/threebody
  };
  outputs = { self, nixpkgs, threebody, ... }: {
    nixosConfigurations.yourhost = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        threebody.nixosModules.default
        {
          services.threebody-wallpaper.enable = true;
          # optional overrides:
          # services.threebody-wallpaper.package = threebody.packages.x86_64-linux.threebody;
          # services.threebody-wallpaper.extensionPackage = threebody.packages.x86_64-linux.threebody-extension;
        }
      ];
    };
  };
}
```

Rebuild:
```bash
sudo nixos-rebuild switch --flake .#yourhost
```

This does three things declaratively:
1. Adds both packages to `environment.systemPackages` and `environment.pathsToLink = [ "/share/gnome-shell/extensions" ]` so GNOME finds the extension (same mechanism as `gnomeExtensions.*`).
2. Enables the extension (install to `/run/current-system/sw/share/gnome-shell/extensions/threebody@henrik.local`).
3. Starts a user `systemd` service `threebody-wallpaper.service` (`After=graphical-session.target`) that runs `threebody --wallpaper` @ 60 FPS writing to `/dev/shm/threebody-shm.rgba`. The extension polls it via `Clutter.Canvas`.

Log out/in once, then enable the extension if not auto-enabled:
```bash
gnome-extensions enable threebody@henrik.local
journalctl -f -o cat /usr/bin/gnome-shell | grep threebody
```

### Option 2: Overlay + environment.systemPackages

```nix
{
  nixpkgs.overlays = [ threebody.overlays.default ];
  environment.systemPackages = with pkgs; [
    threebody-all          # or threebody threebody-extension separately
    # also available as pkgs.gnomeExtensions.threebody via overlay
  ];
  environment.pathsToLink = [ "/share/gnome-shell/extensions" ];
  systemd.user.services.threebody-wallpaper = {
    wantedBy = [ "graphical-session.target" ];
    partOf = [ "graphical-session.target" ];
    after = [ "graphical-session.target" ];
    serviceConfig.ExecStart = "${pkgs.threebody}/bin/threebody --wallpaper";
  };
}
```

### Option 3: Imperative Try (no system rebuild)

```bash
nix build .#threebody-all
ls result/share/gnome-shell/extensions/threebody@henrik.local/
result/bin/threebody --help
nix run . -- --wallpaper
```

The extension can also be installed imperatively like any `manuallyPackaged.nix` extension:

```bash
nix profile install .#threebody-extension
# or: nix profile install .#threebody-all
```

### Manual Fallback (non-NixOS GNOME)

```bash
cargo build --release
mkdir -p ~/.local/share/gnome-shell/extensions
ln -sf "$(pwd)/extension" ~/.local/share/gnome-shell/extensions/threebody@henrik.local
# log out/in
gnome-extensions enable threebody@henrik.local
./target/release/threebody-bin --wallpaper
```

## Usage

```
threebody --wallpaper  # Live wallpaper (GNOME Wayland, SHM + extension) @ 60fps
threebody --stdout     # Raw RGBA to stdout @ 60fps
threebody --help       # Help
```

**Live Wallpaper Mode** writes to `/dev/shm/threebody-shm.rgba` (8.3 MiB, `WIDTH×HEIGHT×4` RGBA). The extension polls every ~16 ms and repaints via Cairo (`RGBA→BGRA` swap, scale-to-stage).

```bash
./result/bin/threebody --wallpaper
# Running as GNOME live wallpaper (1920x1080 @ 60fps)
# Writing SHM to /dev/shm/threebody-shm.rgba (consumed by GNOME Shell extension)
```

Stop with `Ctrl`+`C` or `systemctl --user stop threebody-wallpaper`.

**Raw Stream Mode** (debugging):
```bash
cargo run -- --stdout | head -c 8294400 | wc -c  # → 8294400
```

Fixed 60 FPS loop:
```rust
const FRAME_TIME = Duration::from_micros(1_000_000 / 60);
let elapsed = frame_start.elapsed();
if elapsed < FRAME_TIME { sleep(FRAME_TIME - elapsed); }
```

## Troubleshooting

**Black background / no animation:**
* `echo $XDG_SESSION_TYPE` → must be `wayland`
* `gnome-extensions show threebody@henrik.local` → must be enabled
* `ls -lh /dev/shm/threebody-shm.rgba` → must exist while `threebody --wallpaper` runs
* `journalctl -f -o cat /usr/bin/gnome-shell | grep threebody`

**Extension not loading:**
* `metadata.json` `shell-version` must include your `gnome-shell --version`
* `journalctl -o cat /usr/bin/gnome-shell | grep threebody`

**Stutter before this fix:** The old `image`+`gsettings` path encoded PNG + `fsync` + `dconf` DBus per frame (~30-50 ms) and forced Shell to reload `Meta.BackgroundContent` off-vsync. The new SHM path is zero-copy and vsynced.

## Architecture

* `src/simulation.rs` — `Simulation` (Velocity Verlet `DT=0.1`, `N_BODIES=3`, 1920×1080)
* `src/body.rs` — `Body` (`mass`, `pos`, `lpos`, `vel`; `G=1e-4`, `EPS=0.1`)
* `src/render.rs` — `FrameBuffer` RGBA, `fade()`, `draw_body_trail()` (Bresenham)
* `src/sink.rs` — `FrameSink` trait (`StdoutSink`, `MemorySink`)
* `src/wallpaper.rs` — `GnomeWallpaperSink` (SHM writer to `/dev/shm/threebody-shm.rgba`)
* `src/main.rs` — CLI (`--wallpaper`/`--stdout`/`--help`), fixed 60 FPS `run_with_sink()`
* `extension/extension.js` — Shell extension (GNOME 45–50): `Clutter.Actor`+`Clutter.Canvas` on `Main.layoutManager._backgroundGroup`, 60 FPS SHM poll, `Cairo.ImageSurface` RGBA→BGRA
* `extension/metadata.json` — `uuid: threebody@henrik.local`
* `nix/extension.nix` — `stdenv.mkDerivation` like `pkgs/desktops/gnome/extensions/arcmenu/default.nix` (`passthru.extensionUuid`, `glib-compile-schemas`)
* `default.nix` — `rustPlatform.buildRustPackage` (`threebody`/`threebody-bin`)
* `flake.nix` — `packages.threebody` / `threebody-extension` / `threebody-all` (`symlinkJoin`), `overlays.default` (`gnomeExtensions.threebody`), `nixosModules.default` (`services.threebody-wallpaper.enable`)

## Uninstall

**NixOS module:** set `services.threebody-wallpaper.enable = false;` and rebuild.

**Manual:**
```bash
systemctl --user disable --now threebody-wallpaper 2>/dev/null; true
gnome-extensions disable threebody@henrik.local
rm -rf ~/.local/share/gnome-shell/extensions/threebody@henrik.local
rm -f /dev/shm/threebody-shm.rgba
# Nix imperative:
nix profile remove threebody-all 2>/dev/null; true
```
