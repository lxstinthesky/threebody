use std::io::Write;

pub trait FrameSink {
    fn submit(&mut self, frame: &[u8]) -> std::io::Result<()>;
    fn width(&self) -> usize;
    fn height(&self) -> usize;
}

pub struct StdoutSink {
    width: usize,
    height: usize,
}

impl StdoutSink {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
}

impl FrameSink for StdoutSink {
    fn submit(&mut self, frame: &[u8]) -> std::io::Result<()> {
        let stdout = std::io::stdout();
        let mut lock = stdout.lock();
        lock.write_all(frame)?;
        lock.flush()
    }
    fn width(&self) -> usize { self.width }
    fn height(&self) -> usize { self.height }
}

pub struct MemorySink {
    width: usize,
    height: usize,
    pub frames: Vec<Vec<u8>>,
}

impl MemorySink {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, frames: Vec::new() }
    }
}

impl FrameSink for MemorySink {
    fn submit(&mut self, frame: &[u8]) -> std::io::Result<()> {
        self.frames.push(frame.to_vec());
        Ok(())
    }
    fn width(&self) -> usize { self.width }
    fn height(&self) -> usize { self.height }
}
