//! A simple in-memory pixel canvas thats saved as a PPM image.

/// an RGB triple: red, green, blue (0-255 each)
pub type Color = [u8; 3];

// convert RGB to 0RGB
fn pack(color: Color) -> u32 {
    let red = (color[0] as u32) << 16;
    let blue = (color[1] as u32) << 8;
    let green = color[2] as u32;

    red | blue | green
}

/// (0,0) is the top-left corner.
#[derive(Debug, Clone, PartialEq)]
pub struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

// Core building functions
impl Canvas {
    /// Creates a blank canvas in your size (in pixels), starts all black.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0, 0, 0]; width as usize * height as usize],
        }
    }

    /// Creates a PPM (binary, P6) file at your name (/path).
    ///
    /// Returns an error if the file can't be written.
    pub fn save(&self, name: &str) -> std::io::Result<()> {
        let mut contents = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        contents.extend(self.pixels.iter().flatten());

        std::fs::write(format!("{name}.ppm"), contents)
    }

    pub fn to_buffer(&self) -> Vec<u32> {
        self.pixels.iter().map(|color| pack(*color)).collect()
    }
}

// Core pixel access
impl Canvas {
    /// Returns the color at (`x`, `y`), or `None` if the coordinates are outside the canvas.
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.pixels[self.index(x, y)])
    }

    /// Sets pixel at (`x`. `y`) to `color`.
    ///
    /// Coordinates outside the canvas are ignored.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }

        let index = self.index(x, y);
        self.pixels[index] = color;
    }

    // Take a cord and give how many to move to get to it.
    fn index(&self, x: u32, y: u32) -> usize {
        y as usize * self.width as usize + x as usize
    }
}

// Shapes
impl Canvas {
    /// It paints a solid rectangle with its top-left corner at (`x`, y`).
    ///
    /// Coordinates outside the canvas are ignored.
    pub fn fill_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: Color) {
        let x_end = x.saturating_add(width).min(self.width);
        let y_end = y.saturating_add(height).min(self.height);

        for row in y..y_end {
            for column in x..x_end {
                self.set_pixel(column, row, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixels_with_color(canvas: &Canvas, color: Color) -> Vec<(u32, u32)> {
        let mut found = Vec::new();
        for y in 0..canvas.height {
            for x in 0..canvas.width {
                if canvas.get_pixel(x, y) == Some(color) {
                    found.push((x, y));
                }
            }
        }
        found
    }

    // new()
    #[test]
    fn new_canvas_is_all_black() {
        let canvas = Canvas::new(4, 4);

        assert_eq!(canvas.width, 4);
        assert_eq!(canvas.height, 4);
        assert_eq!(canvas.pixels.len(), 16);
        assert_eq!(canvas.pixels, vec![[0, 0, 0]; 16]);
    }

    #[test]
    fn save_writes_a_valid_ppm_file() {
        let mut canvas = Canvas::new(2, 2);
        canvas.set_pixel(0, 0, [255, 0, 0]);
        canvas.set_pixel(1, 0, [0, 255, 0]);
        canvas.set_pixel(0, 1, [0, 0, 255]);

        let path = std::env::temp_dir().join(format!("canvas_save_test_{}", std::process::id()));
        let name = path.to_str().unwrap();
        canvas.save(name).unwrap();

        let file = format!("{name}.ppm");
        let bytes = std::fs::read(&file).unwrap();
        std::fs::remove_file(&file).unwrap();

        let mut expected = b"P6\n2 2\n255\n".to_vec();
        expected.extend([255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0]);
        assert_eq!(bytes, expected);
    }

    #[test]
    fn save_returns_an_error_when_the_file_cant_be_written() {
        let canvas = Canvas::new(2, 2);

        assert!(
            canvas
                .save("/this/directory/does/not/exist/canvas")
                .is_err()
        );
    }

    // get_pixel()
    #[test]
    fn get_pixel_handles_edges_and_clips() {
        let canvas = Canvas::new(4, 2);

        assert_eq!(canvas.get_pixel(0, 0), Some([0, 0, 0]));
        assert_eq!(canvas.get_pixel(3, 1), Some([0, 0, 0]));
        assert_eq!(canvas.get_pixel(4, 1), None);
        assert_eq!(canvas.get_pixel(3, 2), None);
        assert_eq!(canvas.get_pixel(4, 2), None);
        assert_eq!(canvas.get_pixel(u32::MAX, u32::MAX), None);
    }

    // set_pixel()
    #[test]
    fn set_pixel_puts_the_color_in_the_right_spot() {
        let mut canvas = Canvas::new(4, 2);
        canvas.set_pixel(2, 1, [255, 0, 0]);

        assert_eq!(canvas.get_pixel(2, 1), Some([255, 0, 0]));
        assert_eq!(pixels_with_color(&canvas, [255, 0, 0]), vec![(2, 1)]);
    }

    #[test]
    fn set_pixel_works_in_every_corner() {
        let mut canvas = Canvas::new(4, 2);
        for (x, y) in [(0, 0), (3, 0), (0, 1), (3, 1)] {
            canvas.set_pixel(x, y, [255, 0, 0]);
        }

        assert_eq!(
            pixels_with_color(&canvas, [255, 0, 0]),
            vec![(0, 0), (3, 0), (0, 1), (3, 1)]
        );
    }

    #[test]
    fn set_pixel_ignores_x_out_of_range() {
        let mut canvas = Canvas::new(4, 2);
        canvas.set_pixel(4, 0, [255, 0, 0]);

        assert_eq!(canvas, Canvas::new(4, 2));
    }

    #[test]
    fn set_pixel_ignores_y_out_of_range() {
        let mut canvas = Canvas::new(4, 2);
        canvas.set_pixel(0, 2, [255, 0, 0]);

        assert_eq!(canvas, Canvas::new(4, 2));
    }

    #[test]
    fn set_pixel_ignores_both_coords_out_of_range() {
        let mut canvas = Canvas::new(4, 2);
        canvas.set_pixel(5, 3, [255, 0, 0]);

        assert_eq!(canvas, Canvas::new(4, 2));
    }

    // fill_rect()
    #[test]
    fn fill_rect_paints_inside_only() {
        let mut canvas = Canvas::new(4, 3);
        canvas.fill_rect(1, 1, 2, 2, [255, 0, 0]);

        assert_eq!(
            pixels_with_color(&canvas, [255, 0, 0]),
            vec![(1, 1), (2, 1), (1, 2), (2, 2)]
        );
    }

    #[test]
    fn fill_rect_clipped_at_edges() {
        let mut canvas = Canvas::new(4, 2);
        canvas.fill_rect(3, 1, 4, 2, [255, 0, 0]);

        assert_eq!(pixels_with_color(&canvas, [255, 0, 0]), vec![(3, 1)]);
    }

    #[test]
    fn fill_rect_can_cover_the_whole_canvas() {
        let mut canvas = Canvas::new(4, 2);
        canvas.fill_rect(0, 0, 4, 2, [255, 0, 0]);

        assert_eq!(canvas.pixels, vec![[255, 0, 0]; 8]);
    }

    #[test]
    fn fill_rect_is_fine_starting_off_canvas() {
        let mut canvas = Canvas::new(4, 2);
        canvas.fill_rect(10, 1, 4, 2, [255, 0, 0]);
        canvas.fill_rect(2, 20, 4, 2, [255, 0, 0]);

        assert_eq!(canvas, Canvas::new(4, 2));
    }

    #[test]
    fn fill_rect_with_huge_size_does_not_overflow() {
        let mut canvas = Canvas::new(4, 2);
        canvas.fill_rect(2, 0, u32::MAX, u32::MAX, [255, 0, 0]);

        assert_eq!(
            pixels_with_color(&canvas, [255, 0, 0]),
            vec![(2, 0), (3, 0), (2, 1), (3, 1)]
        );
    }

    #[test]
    fn fill_rect_with_zero_size_does_nothing() {
        let mut canvas = Canvas::new(4, 2);
        canvas.fill_rect(1, 1, 0, 1, [255, 0, 0]);
        canvas.fill_rect(1, 1, 1, 0, [255, 0, 0]);

        assert_eq!(canvas, Canvas::new(4, 2));
    }

    // to_buffer()
    #[test]
    fn to_buffer_packs_each_pixel() {
        let mut canvas = Canvas::new(2, 1);
        canvas.set_pixel(0, 0, [255, 128, 0]);
        canvas.set_pixel(1, 0, [255, 255, 255]);

        assert_eq!(canvas.to_buffer(), vec![16744448, 16777215])
    }
}
