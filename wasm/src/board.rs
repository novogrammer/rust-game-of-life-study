#[cfg(all(feature = "parallel", not(target_arch = "wasm32")))]
use rayon::prelude::*;
use wasm_bindgen::prelude::*;

use crate::grid::Grid;

fn next_state(current_state: u8, neighbor_count: u8) -> u8 {
    match neighbor_count {
        3 => 1,
        2 => current_state,
        _ => 0,
    }
}
#[wasm_bindgen]
pub struct Board {
    width: u32,
    height: u32,
    ping: Grid,
    pong: Grid,
    horizontal_sums: Vec<u8>,
}

#[wasm_bindgen]
impl Board {
    #[wasm_bindgen(constructor)]
    pub fn new(width: u32, height: u32) -> Self {
        let ping = Grid::new(width, height);
        let pong = Grid::new(width, height);
        let horizontal_sums = vec![0; ping.buffer.len()];
        Self {
            width,
            height,
            ping,
            pong,
            horizontal_sums,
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
    pub fn dump(&self) -> Vec<u8> {
        self.ping.buffer.clone()
    }
    #[cfg(all(feature = "parallel", not(target_arch = "wasm32")))]
    pub fn update(&mut self) {
        let width = self.width as usize;
        let height = self.height as usize;
        let source = &self.ping.buffer;
        let horizontal = &mut self.horizontal_sums;

        // 横方向の3セル合計を行単位で並列に作る。
        horizontal
            .par_chunks_mut(width)
            .enumerate()
            .for_each(|(y, horizontal_row)| {
                let row_start = y * width;
                let source_row = &source[row_start..row_start + width];
                for x in 0..width as i32 {
                    let left = (x - 1).rem_euclid(width as i32) as usize;
                    let right = (x + 1).rem_euclid(width as i32) as usize;
                    let x = x as usize;
                    horizontal_row[x] = source_row[left] + source_row[x] + source_row[right];
                }
            });

        // 全行の横合計が揃ってから、次状態を行単位で並列に求める。
        let target = &mut self.pong.buffer;
        target
            .par_chunks_mut(width)
            .enumerate()
            .for_each(|(y, target_row)| {
                let y = y as i32;
                let top_row_start = (y - 1).rem_euclid(height as i32) as usize * width;
                let current_row_start = y as usize * width;
                let bottom_row_start = (y + 1).rem_euclid(height as i32) as usize * width;
                let top_row = &horizontal[top_row_start..top_row_start + width];
                let current_row = &horizontal[current_row_start..current_row_start + width];
                let bottom_row = &horizontal[bottom_row_start..bottom_row_start + width];
                let source_row = &source[current_row_start..current_row_start + width];
                for x in 0..width as i32 {
                    let x = x as usize;
                    let current_state = source_row[x];
                    let neighbor_count = top_row[x] + current_row[x] + bottom_row[x] - current_state;
                    target_row[x] = next_state(current_state, neighbor_count);
                }
            });
        self.swap();
    }

    #[cfg(not(all(feature = "parallel", not(target_arch = "wasm32"))))]
    pub fn update(&mut self) {
        let width = self.width as usize;
        let height = self.height as usize;
        let source = &self.ping.buffer;
        let horizontal = &mut self.horizontal_sums;

        // 横方向の3セル合計を全セル分作る。
        for y in 0..height as i32 {
            let row_start = y as usize * width;
            let source_row = &source[row_start..row_start + width];
            let horizontal_row = &mut horizontal[row_start..row_start + width];
            for x in 0..width as i32 {
                let left = (x - 1).rem_euclid(width as i32) as usize;
                let right = (x + 1).rem_euclid(width as i32) as usize;
                let x = x as usize;
                horizontal_row[x] = source_row[left] + source_row[x] + source_row[right];
            }
        }

        // 横合計を縦に足し、自分自身を除いて次状態を求める。
        let target = &mut self.pong.buffer;
        for y in 0..height as i32 {
            let top_row_start = (y - 1).rem_euclid(height as i32) as usize * width;
            let current_row_start = y as usize * width;
            let bottom_row_start = (y + 1).rem_euclid(height as i32) as usize * width;
            let top_row = &horizontal[top_row_start..top_row_start + width];
            let current_row = &horizontal[current_row_start..current_row_start + width];
            let bottom_row = &horizontal[bottom_row_start..bottom_row_start + width];
            let source_row = &source[current_row_start..current_row_start + width];
            let target_row = &mut target[current_row_start..current_row_start + width];
            for x in 0..width as i32 {
                let x = x as usize;
                let current_state = source_row[x];
                let neighbor_count = top_row[x] + current_row[x] + bottom_row[x] - current_state;
                target_row[x] = next_state(current_state, neighbor_count);
            }
        }
        self.swap();
    }
    pub fn update_many(&mut self, iterations: u32) {
        for _ in 0..iterations {
            self.update();
        }
    }
}

impl Board {
    fn swap(&mut self) {
        std::mem::swap(&mut self.ping, &mut self.pong);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_state_returns_next_cell_value() {
        // 列は周囲の生存数0〜8、行は現在の状態0・1。
        let expected = [
            [0, 0, 0, 1, 0, 0, 0, 0, 0],
            [0, 0, 1, 1, 0, 0, 0, 0, 0],
        ];

        for (current_state, row) in expected.iter().enumerate() {
            for (neighbor_count, &value) in row.iter().enumerate() {
                assert_eq!(
                    next_state(current_state as u8, neighbor_count as u8),
                    value,
                    "current_state: {current_state}, neighbor_count: {neighbor_count}"
                );
            }
        }
    }

    #[test]
    fn new_initializes_fields() {
        let board = Board::new(100, 80);

        assert_eq!(board.width(), 100);
        assert_eq!(board.height(), 80);
        assert_eq!(board.ping.width, 100);
        assert_eq!(board.ping.height, 80);
        assert_eq!(board.pong.width, 100);
        assert_eq!(board.pong.height, 80);
        assert_eq!(board.horizontal_sums, vec![0; 100 * 80]);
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
    fn dump_returns_buffer_copy() {
        let mut board = Board::new(3, 2);
        board.ping.buffer.copy_from_slice(&[
            0, 1, 0,
            1, 0, 1,
        ]);
        board.pong.buffer.copy_from_slice(&[
            1, 0, 1,
            0, 1, 0,
        ]);

        let mut values = board.dump();
        assert_eq!(values, vec![0, 1, 0, 1, 0, 1]);

        values[0] = 1;
        assert_eq!(board.get(0, 0), 0);

        board.set(1, 0, 0);
        assert_eq!(values[1], 1);
        assert_eq!(board.dump(), vec![0, 0, 0, 1, 0, 1]);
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

    #[test]
    fn update_many_matches_repeated_updates() {
        for iterations in [0, 1, 2, 3, 4, 5, 16] {
            let mut repeated = Board::new(8, 8);
            let mut batched = Board::new(8, 8);
            for (x, y) in [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)] {
                repeated.set(x, y, 1);
                batched.set(x, y, 1);
            }

            for _ in 0..iterations {
                repeated.update();
            }
            batched.update_many(iterations);

            assert_eq!(batched.ping.buffer, repeated.ping.buffer, "iterations: {iterations}");
            assert_eq!(batched.pong.buffer, repeated.pong.buffer, "iterations: {iterations}");
        }
    }

    fn reference_update(grid: &Grid) -> Vec<u8> {
        let mut values = Vec::with_capacity(grid.buffer.len());
        for y in 0..grid.height as i32 {
            for x in 0..grid.width as i32 {
                values.push(next_state(grid.get(x, y), grid.count_neighbors(x, y)));
            }
        }
        values
    }

    #[test]
    fn update_matches_reference_for_small_grids() {
        for (width, height) in [(1, 1), (1, 2), (2, 1), (2, 2), (3, 2), (2, 3), (3, 3)] {
            for pattern in 0..(1u64 << (width * height)) {
                let mut board = Board::new(width, height);
                for (index, value) in board.ping.buffer.iter_mut().enumerate() {
                    *value = ((pattern >> index) & 1) as u8;
                }

                for generation in 1..=12 {
                    let expected = reference_update(&board.ping);
                    board.update();
                    assert_eq!(
                        board.ping.buffer, expected,
                        "{width}x{height}, pattern: {pattern}, generation: {generation}"
                    );
                }
            }
        }
    }

    #[test]
    fn update_matches_reference_for_rectangular_grids() {
        for (width, height) in [(5, 7), (31, 17), (127, 129), (128, 128)] {
            for seed in [1, 42, 0x123456789abcdefu64] {
                let mut board = Board::new(width, height);
                let mut state = seed;
                for value in &mut board.ping.buffer {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    *value = (state >> 63) as u8;
                }

                for generation in 1..=32 {
                    let expected = reference_update(&board.ping);
                    board.update();
                    assert_eq!(
                        board.ping.buffer, expected,
                        "{width}x{height}, seed: {seed}, generation: {generation}"
                    );
                }
            }
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "manual performance measurement; run with --release --ignored --nocapture"]
    fn update_many_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;

        let width = 128;
        let height = 128;
        let iterations = 10_000;
        let mut board = Board::new(black_box(width), black_box(height));
        for (x, y) in [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)] {
            board.set(x, y, 1);
        }

        board.update_many(100);

        let start = Instant::now();
        black_box(&mut board).update_many(black_box(iterations));
        let elapsed = start.elapsed();
        black_box(&board);

        let total_ms = elapsed.as_secs_f64() * 1000.0;
        println!(
            "Rust native ({}, {}): width={width}, height={height}, iterations={iterations}, totalMs={total_ms:.6}, msPerUpdate={:.9}, debugAssertions={}",
            std::env::consts::OS,
            std::env::consts::ARCH,
            total_ms / f64::from(iterations),
            cfg!(debug_assertions),
        );
    }

    #[test]
    fn update_advances_generation() {
        let mut board = Board::new(5, 5);
        // 左右の端をまたぐ横3セルが、縦3セルと交互に変化する。
        board.ping.buffer.copy_from_slice(&[
            0, 0, 0, 0, 0,
            0, 0, 0, 0, 0,
            1, 1, 0, 0, 1,
            0, 0, 0, 0, 0,
            0, 0, 0, 0, 0,
        ]);

        let expected_generations = [
            [
                [0, 0, 0, 0, 0],
                [1, 0, 0, 0, 0],
                [1, 0, 0, 0, 0],
                [1, 0, 0, 0, 0],
                [0, 0, 0, 0, 0],
            ],
            [
                [0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0],
                [1, 1, 0, 0, 1],
                [0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0],
            ],
        ];

        for (generation, expected) in expected_generations.iter().enumerate() {
            board.update();

            for (y, row) in expected.iter().enumerate() {
                for (x, &value) in row.iter().enumerate() {
                    assert_eq!(
                        board.get(x as i32, y as i32),
                        value,
                        "generation: {}, coordinates: ({x}, {y})",
                        generation + 1
                    );
                }
            }
        }
    }
}
