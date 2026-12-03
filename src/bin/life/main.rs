mod grid;
use grid::{Grid, Status};
//use pixel_engine::canvas::Canvas;

const WIDTH: u32 = 5;
const HEIGHT: u32 = 5;
const CELL_SIZE: u32 = 10;

fn main() {
    let mut grid = Grid::new(WIDTH, HEIGHT);
    let mut canvas = grid.new_canvas(CELL_SIZE);

    let glider = [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];

    for (x, y) in glider {
        grid.set_status(x, y, Status::Alive);
    }

    grid.step();
    println!("{:?}", grid)
}
