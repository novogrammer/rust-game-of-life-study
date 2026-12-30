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
    pub fn swap(&mut self) {
        std::mem::swap(&mut self.ping, &mut self.pong);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
