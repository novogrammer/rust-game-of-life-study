pub(crate) struct Grid {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) buffer: Vec<u8>,

}

impl Grid{
    pub(crate) fn new(width: u32, height: u32) -> Self {
        assert!(width > 0 && height > 0, "grid dimensions must be greater than zero");
        let len = (width as usize) * (height as usize);
        Self {
            width,
            height,
            buffer:vec![0; len],
        }
    }
    pub(crate) fn calc_index(&self,index_x:i64,index_y:i64) -> usize {
        let x=index_x.rem_euclid(self.width as i64) as usize;
        let y=index_y.rem_euclid(self.height as i64) as usize;
        y * (self.width as usize) + x
    }
    pub(crate) fn get(&self,index_x:i64,index_y:i64) -> u8{
        let index = self.calc_index(index_x,index_y);
        self.buffer[index]
    }
    pub(crate) fn set(&mut self,index_x:i64,index_y:i64,value:u8) {
        let index = self.calc_index(index_x,index_y);
        self.buffer[index]=value;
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
            (-7, -5, 5),
            (8, 5, 5),
        ];

        for (x, y, expected) in cases {
            assert_eq!(grid.calc_index(x, y), expected, "coordinates: ({x}, {y})");
        }
    }

    #[test]
    fn get_returns_cell_value() {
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
