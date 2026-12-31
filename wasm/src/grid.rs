pub(crate) struct Grid {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) buffer: Vec<u8>,
}

impl Grid{
    pub(crate) fn new(width: u32, height: u32) -> Self {
        assert!(width > 0 && height > 0, "grid dimensions must be greater than zero");
        assert!(
            width <= i32::MAX as u32 && height <= i32::MAX as u32,
            "grid dimensions must not exceed i32::MAX"
        );
        let len = (width as usize) * (height as usize);
        Self {
            width,
            height,
            buffer:vec![0; len],
        }
    }
    pub(crate) fn calc_index(&self,index_x:i32,index_y:i32) -> usize {
        let width = self.width as i32;
        let height = self.height as i32;
        let x = if index_x >= 0 && index_x < width {
            index_x
        } else if index_x == -1 {
            width - 1
        } else if index_x == width {
            0
        } else {
            index_x.rem_euclid(width)
        } as usize;
        let y = if index_y >= 0 && index_y < height {
            index_y
        } else if index_y == -1 {
            height - 1
        } else if index_y == height {
            0
        } else {
            index_y.rem_euclid(height)
        } as usize;
        y * (self.width as usize) + x
    }
    pub(crate) fn get(&self,index_x:i32,index_y:i32) -> u8{
        let index = self.calc_index(index_x,index_y);
        self.buffer[index]
    }
    pub(crate) fn set(&mut self,index_x:i32,index_y:i32,value:u8) {
        let index = self.calc_index(index_x,index_y);
        self.buffer[index]=value;
    }
    pub(crate) fn count_neighbors(&self,index_x:i32,index_y:i32) -> u8{
        let mut count:u8=0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dy == 0 && dx == 0 {
                    continue;
                }
                count += self.get(index_x + dx,index_y + dy);
            }
        }
        count
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_initializes_fields() {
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
    #[should_panic(expected = "grid dimensions must not exceed i32::MAX")]
    fn new_rejects_width_above_i32_max() {
        Grid::new(i32::MAX as u32 + 1, 1);
    }

    #[test]
    #[should_panic(expected = "grid dimensions must not exceed i32::MAX")]
    fn new_rejects_height_above_i32_max() {
        Grid::new(1, i32::MAX as u32 + 1);
    }

    #[test]
    fn calc_index_wraps_coordinates() {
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
            (-2, 0, 1),
            (4, 0, 1),
            (0, -2, 0),
            (0, 3, 3),
            (-7, -5, 5),
            (8, 5, 5),
            (i32::MIN, i32::MIN, 1),
            (i32::MAX, i32::MAX, 4),
        ];

        for (x, y, expected) in cases {
            assert_eq!(grid.calc_index(x, y), expected, "coordinates: ({x}, {y})");
        }
    }

    #[test]
    fn count_neighbors_returns_live_count() {
        let mut grid = Grid::new(5, 5);
        assert_eq!(grid.count_neighbors(2, 2), 0);

        grid.buffer.copy_from_slice(&[
            1, 1, 1, 0, 0,
            1, 1, 1, 0, 0,
            1, 1, 1, 0, 0,
            0, 0, 0, 0, 0,
            0, 0, 0, 0, 0,
        ]);

        let expected = [
            [3, 5, 3, 2, 2],
            [5, 8, 5, 3, 3],
            [3, 5, 3, 2, 2],
            [2, 3, 2, 1, 1],
            [2, 3, 2, 1, 1],
        ];

        for (y, row) in expected.iter().enumerate() {
            for (x, &count) in row.iter().enumerate() {
                assert_eq!(
                    grid.count_neighbors(x as i32, y as i32),
                    count,
                    "coordinates: ({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn get_returns_cell_value() {
        let mut grid = Grid::new(2, 2);
        grid.buffer.copy_from_slice(&[0, 1, 1, 0]);

        assert_eq!(grid.get(0, 0), 0);
        assert_eq!(grid.get(1, 0), 1);
        assert_eq!(grid.get(0, 1), 1);
        assert_eq!(grid.get(1, 1), 0);
    }
    #[test]
    fn set_updates_cell_value() {
        let mut grid = Grid::new(2, 2);
        grid.buffer.copy_from_slice(&[0, 1, 1, 0]);

        assert_eq!(grid.get(0, 0), 0);
        assert_eq!(grid.get(1, 0), 1);
        assert_eq!(grid.get(0, 1), 1);
        assert_eq!(grid.get(1, 1), 0);

        grid.set(0,0,1);
        assert_eq!(grid.get(0, 0), 1);
        grid.set(1,0,0);
        assert_eq!(grid.get(1, 0), 0);
        grid.set(0,1,0);
        assert_eq!(grid.get(0, 1), 0);
        grid.set(1,1,1);
        assert_eq!(grid.get(1, 1),1);
        assert_eq!(grid.buffer, vec![1, 0, 0, 1]);

    }
}
