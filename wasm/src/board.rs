use wasm_bindgen::prelude::*;

use crate::grid::Grid;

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
    pub fn get(&self, index_x: i32, index_y: i32) -> u8 {
        self.ping.get(index_x, index_y)
    }
    pub fn set(&mut self, index_x: i32, index_y: i32, value: u8) {
        self.ping.set(index_x, index_y, value);
    }
    pub fn swap(&mut self) {
        std::mem::swap(&mut self.ping, &mut self.pong);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_initializes_fields() {
        let board = Board::new(100, 80);

        assert_eq!(board.width(), 100);
        assert_eq!(board.height(), 80);
        assert_eq!(board.ping.width, 100);
        assert_eq!(board.ping.height, 80);
        assert_eq!(board.pong.width, 100);
        assert_eq!(board.pong.height, 80);
    }
    #[test]
    fn get_returns_cell_value() {
        let mut board = Board::new(2, 2);
        board.ping.buffer.copy_from_slice(&[0, 1, 1, 0]);
        board.pong.buffer.copy_from_slice(&[1, 0, 0, 1]);

        assert_eq!(board.get(0, 0), 0);
        assert_eq!(board.get(1, 0), 1);
        assert_eq!(board.get(0, 1), 1);
        assert_eq!(board.get(1, 1), 0);
    }

    #[test]
    fn set_updates_cell_value() {
        let mut board = Board::new(2, 2);
        board.ping.buffer.copy_from_slice(&[0, 1, 1, 0]);
        board.pong.buffer.copy_from_slice(&[1, 1, 1, 1]);

        board.set(0, 0, 1);
        assert_eq!(board.get(0, 0), 1);
        board.set(1, 0, 0);
        assert_eq!(board.get(1, 0), 0);
        board.set(0, 1, 0);
        assert_eq!(board.get(0, 1), 0);
        board.set(1, 1, 1);
        assert_eq!(board.get(1, 1), 1);

        assert_eq!(board.ping.buffer, vec![1, 0, 0, 1]);
        assert_eq!(board.pong.buffer, vec![1, 1, 1, 1]);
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
