use std::fs::{File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::PathBuf;
use crate::sink::FrameSink;

pub fn shm_path() -> PathBuf {
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
        PathBuf::from(dir).join("threebody-shm.rgba")
    } else {
        PathBuf::from("/tmp/threebody-shm.rgba")
    }
}
pub const SHM_PATH_FALLBACK: &str = "/dev/shm/threebody-shm.rgba";

pub struct GnomeWallpaperSink {
    width: usize,
    height: usize,
    file: File,
    path: PathBuf,
}

impl GnomeWallpaperSink {
    pub fn new(width: usize, height: usize) -> Result<Self, String> {
        let path = shm_path();
        let size = width * height * 4;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .map_err(|e| format!("failed to create SHM file {path:?}: {e}"))?;
        file.set_len(size as u64)
            .map_err(|e| format!("failed to size SHM file: {e}"))?;
        // Also ensure fallback symlink for compatibility
        let _ = std::fs::remove_file(SHM_PATH_FALLBACK);
        let _ = std::os::unix::fs::symlink(&path, SHM_PATH_FALLBACK);
        Ok(Self { width, height, file, path })
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }
}

impl FrameSink for GnomeWallpaperSink {
    fn submit(&mut self, frame: &[u8]) -> std::io::Result<()> {
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(frame)?;
        self.file.flush()?;
        Ok(())
    }
    fn width(&self) -> usize { self.width }
    fn height(&self) -> usize { self.height }
}
