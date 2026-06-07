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

    fn draw_circle(&mut self, cx: f64, cy: f64, radius: isize, r: u8, g: u8, b: u8) {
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

    pub fn fade(&mut self) {
        for rgba in self.pixels.chunks_exact_mut(4) {
            // index 3 is alpha
            rgba[3] = rgba[3].saturating_sub(2);

            // give a red trail
            rgba[2] = rgba[2].saturating_sub(5);
            rgba[1] = rgba[1].saturating_sub(5);
        }
    }

    pub fn draw_body_trail(&mut self, start_x: f64, start_y: f64, end_x: f64, end_y: f64, radius: isize, r: u8, g: u8, b: u8) {
        let x0 = start_x as isize;
        let y0 = start_y as isize;
        let x1 = end_x as isize;
        let y1 = end_y as isize;

        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        
        let mut err = dx - dy;
        let mut x = x0;
        let mut y = y0;

        loop {
            // Zeichne an jeder Zwischenposition deinen Kreis
            // (Verwendet deine bestehende draw_circle-Logik)
            self.draw_circle(x as f64, y as f64, radius, r, g, b);

            if x == x1 && y == y1 { break; }
            
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }
}