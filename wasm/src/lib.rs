use wasm_bindgen::prelude::*;

pub struct Grid {
    width: u32,
    height: u32,
    buffer: Vec<u8>,

}

impl Grid{
    pub fn new(width: u32, height: u32) -> Self {
        assert!(width > 0 && height > 0, "grid dimensions must be greater than zero");
        let len = (width as usize) * (height as usize);
        Self {
            width,
            height,
            buffer:vec![0; len],
        }
    }
    pub fn calc_index(&self,index_x:i64,index_y:i64) -> usize {
        let x=index_x.rem_euclid(self.width as i64) as usize;
        let y=index_y.rem_euclid(self.height as i64) as usize;
        y * (self.width as usize) + x
    }
    pub fn get(&self,index_x:i64,index_y:i64) -> u8{
        let index = self.calc_index(index_x,index_y);
        self.buffer[index]
    }

}

#[wasm_bindgen]
pub struct Board {
    width: u32,
    height: u32,
    ping: Grid,
    pong: Grid,
}

#[wasm_bindgen]
impl Board {
    #[wasm_bindgen(constructor)]
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            ping:Grid::new(width,height),
            pong:Grid::new(width,height),
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }
    pub fn height(&self) -> u32 {
        self.height
    }
    pub fn swap(&mut self) {
        std::mem::swap(&mut self.ping, &mut self.pong);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_initializes_grid_dimensions_and_zeroed_cells() {
        let grid = Grid::new(3, 2);

        assert_eq!(grid.width, 3);
        assert_eq!(grid.height, 2);
        assert_eq!(grid.buffer, vec![0; 6]);
    }

    #[test]
    #[should_panic(expected = "grid dimensions must be greater than zero")]
    fn new_rejects_zero_width() {
        Grid::new(0, 2);
    }

    #[test]
    #[should_panic(expected = "grid dimensions must be greater than zero")]
    fn new_rejects_zero_height() {
        Grid::new(3, 0);
    }

    #[test]
    fn calc_index_returns_expected_index() {
        let grid = Grid::new(3, 2);
        let cases = [
            (0, 0, 0),
            (2, 0, 2),
            (0, 1, 3),
            (2, 1, 5),
            (-1, 0, 2),
            (3, 0, 0),
            (0, -1, 3),
            (0, 2, 0),
            (-1, -1, 5),
            (3, 2, 0),
            (-7, -5, 5),
            (8, 5, 5),
        ];

        for (x, y, expected) in cases {
            assert_eq!(grid.calc_index(x, y), expected, "coordinates: ({x}, {y})");
        }
    }

    #[test]
    fn get_returns_cells_at_wrapped_coordinates() {
        let mut grid = Grid::new(3, 2);
        grid.buffer.copy_from_slice(&[0, 1, 0, 1, 0, 1]);

        assert_eq!(grid.get(1, 0), 1);
        assert_eq!(grid.get(1, 1), 0);
        assert_eq!(grid.get(-1, 0), 0);
        assert_eq!(grid.get(3, 1), 1);
        assert_eq!(grid.get(0, -1), 1);
        assert_eq!(grid.get(1, 2), 1);
        assert_eq!(grid.get(-1, -1), 1);
    }

    #[test]
    fn new_sets_board_dimensions() {
        let board = Board::new(100, 80);

        assert_eq!(board.width(), 100);
        assert_eq!(board.height(), 80);
        assert_eq!(board.ping.width, 100);
        assert_eq!(board.ping.height, 80);
        assert_eq!(board.pong.width, 100);
        assert_eq!(board.pong.height, 80);
    }
    #[test]
    fn swap_exchanges_buffers() {
        let mut board = Board::new(2, 2);
        board.ping.buffer.copy_from_slice(&[1, 0, 0, 1]);
        board.pong.buffer.copy_from_slice(&[0, 1, 1, 0]);

        board.swap();

        assert_eq!(board.ping.buffer, vec![0, 1, 1, 0]);
        assert_eq!(board.pong.buffer, vec![1, 0, 0, 1]);
    }
}
