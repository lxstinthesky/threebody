// --- Graphics BUFFER STRUCTURE ---
pub struct FrameBuffer {
    pub pixels: Vec<u8>,
    width: usize,
    height: usize,
}

impl FrameBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            pixels: vec![0; width * height * 4],
            width,
            height,
        }
    }

    pub fn clear(&mut self) {
        self.pixels.fill(0);
    }

    fn draw_pixel(&mut self, x: isize, y: isize, r: u8, g: u8, b: u8) {
        // Wichtig: Die Randprüfung verhindert, dass wir ausserhalb des Arrays schreiben
        if x >= 0 && x < self.width as isize && y >= 0 && y < self.height as isize {
            let index = ((y as usize) * self.width + (x as usize)) * 4;
            
            // Falls mpv die Farben Rot und Blau vertauscht, 
            // kannst du diese Zuweisungen hier rotieren (z.B. BGRA statt RGBA)
            self.pixels[index]     = r;   // R
            self.pixels[index + 1] = g;   // G
            self.pixels[index + 2] = b;   // B
            self.pixels[index + 3] = 255; // A (Muss 255 sein, sonst ist das Pixel unsichtbar!)
        }
    }

    pub fn draw_circle(&mut self, cx: f64, cy: f64, radius: isize, r: u8, g: u8, b: u8) {
        let cx = cx as isize;
        let cy = cy as isize;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= radius * radius {
                    self.draw_pixel(cx + dx, cy + dy, r, g, b);
                }
            }
        }
    }
}