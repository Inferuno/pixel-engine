use pixel_engine::canvas::Canvas;

#[derive(Clone, PartialEq, Copy, Debug)]
pub enum Status {
    Alive,
    Dead,
}

#[derive(Debug)]
pub struct Grid {
    width: u32,
    height: u32,
    cells: Vec<Status>,
}

impl Grid {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width: width,
            height: height,
            cells: vec![Status::Dead; width as usize * height as usize],
        }
    }

    pub fn get_status(&self, x: u32, y: u32) -> Option<Status> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.cells[self.index(x, y)])
    }

    pub fn set_status(&mut self, x: u32, y: u32, state: Status) {
        if x >= self.width || y >= self.height {
            return;
        }
        let index = self.index(x, y);
        self.cells[index] = state;
    }

    pub fn new_canvas(&self, cell_size: u32) -> Canvas {
        Canvas::new(self.width * cell_size, self.height * cell_size)
    }

    pub fn draw(&self, canvas: &mut Canvas, cell_size: u32) {
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get_status(x, y) == Some(Status::Alive) {
                    canvas.fill_rect(
                        x * cell_size,
                        y * cell_size,
                        cell_size,
                        cell_size,
                        [255, 255, 255],
                    );
                }
            }
        }
    }

    fn index(&self, x: u32, y: u32) -> usize {
        y as usize * self.width as usize + x as usize
    }
}

// Game rules
impl Grid {
    pub fn alive_neighbors(&self, x: u32, y: u32) -> u32 {
        let mut alive_count: u32 = 0;

        for neighbor_y in [y.wrapping_sub(1), y, y + 1] {
            for neighbor_x in [x.wrapping_sub(1), x, x + 1] {
                if (neighbor_x, neighbor_y) == (x, y) {
                    continue;
                }

                if self.get_status(neighbor_x, neighbor_y) == Some(Status::Alive) {
                    alive_count += 1;
                }
            }
        }

        alive_count
    }

    pub fn next_status(&self, x: u32, y: u32) -> Status {
        let alive_neighbors = self.alive_neighbors(x, y);

        match (self.get_status(x, y), alive_neighbors) {
            (Some(Status::Alive), 2 | 3) => Status::Alive,
            (Some(Status::Dead), 3) => Status::Alive,
            _ => Status::Dead,
        }
    }

    pub fn step(&mut self) {
        let mut new_cells: Vec<Status> =
            Vec::with_capacity(self.width as usize * self.height as usize);

        for y in 0..self.height {
            for x in 0..self.width {
                new_cells.push(self.next_status(x, y));
            }
        }

        self.cells = new_cells;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glider_grid() -> Grid {
        let mut grid = Grid::new(5, 5);

        let glider = [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];
        for (x, y) in glider {
            grid.set_status(x, y, Status::Alive);
        }

        grid
    }

    fn alive_cells(grid: &Grid) -> Vec<(u32, u32)> {
        let mut alive_cells: Vec<(u32, u32)> = Vec::new();

        for y in 0..grid.height {
            for x in 0..grid.width {
                if grid.get_status(x, y) == Some(Status::Alive) {
                    alive_cells.push((x, y));
                }
            }
        }

        alive_cells
    }

    // new()
    #[test]
    fn new_grid_is_all_dead() {
        let grid = Grid::new(2, 1);

        assert_eq!(grid.get_status(0, 0), Some(Status::Dead));
        assert_eq!(grid.get_status(1, 0), Some(Status::Dead));
    }

    // get_status()
    #[test]
    fn get_status_off_grid_is_none() {
        let grid = Grid::new(1, 1);

        assert_eq!(grid.get_status(1, 0), None);
        assert_eq!(grid.get_status(0, 1), None);
    }

    // set_status()
    #[test]
    fn set_status_gives_a_cell_a_status() {
        let mut grid = Grid::new(4, 2);
        grid.set_status(3, 1, Status::Alive);

        assert_eq!(grid.get_status(3, 1), Some(Status::Alive));
        assert_eq!(grid.get_status(1, 0), Some(Status::Dead));
        assert_eq!(grid.cells[7], Status::Alive); // (3, 1)
    }

    #[test]
    fn set_status_off_the_grid_does_nothing() {
        let mut grid = Grid::new(1, 1);
        grid.set_status(1, 1, Status::Alive);

        assert_eq!(grid.get_status(0, 0), Some(Status::Dead));
        assert_eq!(grid.get_status(1, 0), None);
        assert_eq!(grid.get_status(0, 1), None);
    }

    // alive_neighbors()
    #[test]
    fn alive_neighbors_gives_the_correct_numbers() {
        let grid = glider_grid();

        assert_eq!(grid.alive_neighbors(0, 1), 3);
        assert_eq!(grid.alive_neighbors(1, 1), 5);
        assert_eq!(grid.alive_neighbors(2, 1), 3);
        assert_eq!(grid.alive_neighbors(2, 2), 2);
        assert_eq!(grid.alive_neighbors(0, 0), 1);
    }

    // next_status()
    #[test]
    fn next_status_gives_the_correct_status() {
        let grid = glider_grid();

        assert_eq!(grid.next_status(0, 1), Status::Alive);
        assert_eq!(grid.next_status(1, 1), Status::Dead);
        assert_eq!(grid.next_status(2, 1), Status::Alive);
        assert_eq!(grid.next_status(2, 2), Status::Alive);
        assert_eq!(grid.next_status(1, 0), Status::Dead);
        assert_eq!(grid.next_status(5, 5), Status::Dead);
    }

    // step()
    #[test]
    fn steps_does_next_status_on_everything() {
        let mut grid = glider_grid();

        grid.step();

        assert_eq!(
            alive_cells(&grid),
            vec![(0, 1), (2, 1), (1, 2), (2, 2), (1, 3)]
        );

        for _ in 0..3 {
            grid.step();
        }

        assert_eq!(
            alive_cells(&grid),
            vec![(2, 1), (3, 2), (1, 3), (2, 3), (3, 3)]
        );
    }

    // draw()
    #[test]
    fn draw_fills_each_alive_cell_in_the_right_place() {
        let grid = glider_grid();
        let mut canvas = grid.new_canvas(10);
        grid.draw(&mut canvas, 10);

        assert_eq!(canvas.get_pixel(9, 0), Some([0, 0, 0]));
        assert_eq!(canvas.get_pixel(10, 0), Some([255, 255, 255]));
        assert_eq!(canvas.get_pixel(19, 9), Some([255, 255, 255]));
        assert_eq!(canvas.get_pixel(20, 0), Some([0, 0, 0]));
    }

    // new_canvas()
    #[test]
    fn new_canvas_draws_correctly() {
        let grid = glider_grid();
        let canvas = grid.new_canvas(10);

        assert!(canvas.get_pixel(49, 49).is_some());
        assert_eq!(canvas.get_pixel(50, 0), None);
        assert_eq!(canvas.get_pixel(0, 50), None);
    }
}
