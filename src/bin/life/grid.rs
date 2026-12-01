use pixel_engine::canvas::Canvas;

#[derive(Clone, PartialEq, Copy, Debug)]
pub enum Status {
    Alive,
    Dead,
}
pub struct Grid {
    width: u32,
    height: u32,
    cells: Vec<Status>,
}

impl Grid {
    pub fn new_grid(width: u32, height: u32) -> Self {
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

    fn index(&self, x: u32, y: u32) -> usize {
        y as usize * self.width as usize + x as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_grid_grid_is_all_dead() {
        let grid = Grid::new_grid(2, 1);

        assert_eq!(grid.get_status(0, 0), Some(Status::Dead));
        assert_eq!(grid.get_status(1, 0), Some(Status::Dead));
    }

    #[test]
    fn get_status_off_grid_is_none() {
        let grid = Grid::new_grid(1, 1);

        assert_eq!(grid.get_status(1, 0), None);
        assert_eq!(grid.get_status(0, 1), None);
    }

    #[test]
    fn set_status_gives_a_cell_a_status() {
        let mut grid = Grid::new_grid(4, 2);
        grid.set_status(3, 1, Status::Alive);

        assert_eq!(grid.get_status(3, 1), Some(Status::Alive));
        assert_eq!(grid.get_status(1, 0), Some(Status::Dead));
        assert_eq!(grid.cells[7], Status::Alive); // (3, 1)
    }

    #[test]
    fn set_status_off_the_grid_does_nothing() {
        let mut grid = Grid::new_grid(1, 1);
        grid.set_status(1, 1, Status::Alive);

        assert_eq!(grid.get_status(0, 0), Some(Status::Dead));
        assert_eq!(grid.get_status(1, 0), None);
        assert_eq!(grid.get_status(0, 1), None);
    }
}
