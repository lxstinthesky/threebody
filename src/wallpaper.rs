use std::path::PathBuf;
use std::process::Command;
use crate::sink::FrameSink;

pub struct GnomeWallpaperSink {
    width: usize,
    height: usize,
    path: PathBuf,
    frame_counter: u64,
    throttle: u64,
}

impl GnomeWallpaperSink {
    pub fn new(width: usize, height: usize) -> Result<Self, String> {
        if Command::new("gsettings").arg("--version").output().is_err() {
            return Err("gsettings not found - not a GNOME session?".to_string());
        }
        let path = std::env::temp_dir().join("threebody-live-wallpaper.png");
        Command::new("gsettings")
            .args(["set", "org.gnome.desktop.background", "picture-options", "zoom"])
            .output()
            .ok();
        Command::new("gsettings")
            .args(["set", "org.gnome.desktop.background", "picture-options", "zoom"])
            .output()
            .ok();
        Ok(Self { width, height, path, frame_counter: 0, throttle: 1 })
    }

    fn apply(&self) -> std::io::Result<()> {
        let uri = format!("file://{}", self.path.display());
        let status = Command::new("gsettings")
            .args(["set", "org.gnome.desktop.background", "picture-uri", &uri])
            .status()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        if !status.success() {
            return Err(std::io::Error::new(std::io::ErrorKind::Other, "gsettings picture-uri failed"));
        }
        let _ = Command::new("gsettings")
            .args(["set", "org.gnome.desktop.background", "picture-uri-dark", &uri])
            .status();
        Ok(())
    }
}

impl FrameSink for GnomeWallpaperSink {
    fn submit(&mut self, frame: &[u8]) -> std::io::Result<()> {
        self.frame_counter += 1;
        if self.frame_counter % self.throttle != 0 {
            return Ok(());
        }
        let mut img = image::RgbaImage::new(self.width as u32, self.height as u32);
        for (i, pixel) in frame.chunks_exact(4).enumerate() {
            let x = (i % self.width) as u32;
            let y = (i / self.width) as u32;
            if y < self.height as u32 {
                img.put_pixel(x, y, image::Rgba([pixel[0], pixel[1], pixel[2], pixel[3]]));
            }
        }
        img.save(&self.path).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        self.apply()
    }
    fn width(&self) -> usize { self.width }
    fn height(&self) -> usize { self.height }
}
