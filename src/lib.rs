pub mod canvas {
    pub struct Canvas {
        width: u32,
        height: u32,
        pixels: Vec<[u8; 3]>,
    }

    impl Canvas {
        pub fn new(width: u32, height: u32) -> Canvas {
            Canvas {
                width,
                height,
                pixels: vec![[0, 0, 0]; (width * height) as usize],
            }
        }
        pub fn set_pixel(&mut self, x: u32, y: u32, color: [u8; 3]) {
            let index = (y * self.width + x) as usize;
            self.pixels[index] = color;
        }
        pub fn save(&self, name: &str) {
            let mut contents: Vec<u8> =
                format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
            contents.extend_from_slice(&self.pixels.concat());

            let path: String = format!("{}.ppm", name);
            std::fs::write(path, contents).expect("could not write the file");
        }
        pub fn fill_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: [u8; 3]) {
            for row in y..y + height {
                for column in x..x + width {
                    if row >= self.height || column >= self.width {
                        continue;
                    }

                    self.set_pixel(column, row, color);
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn set_pixel_puts_the_color_in_the_right_spot() {
            let mut canvas = Canvas::new(4, 2);
            canvas.set_pixel(3, 1, [255, 0, 0]);
            assert_eq!(canvas.pixels[7], [255, 0, 0]);
        }
        #[test]
        fn fill_rect_puts_the_pixels_down_correctly() {
            let mut canvas = Canvas::new(4, 2);
            canvas.fill_rect(3, 1, canvas.width, canvas.height, [255, 0, 0]);
            assert_eq!(canvas.pixels[7], [255, 0, 0]);
            assert_eq!(canvas.pixels[6], [0, 0, 0]);
        }
    }
}
