use std::cmp::PartialEq;

#[derive(PartialEq, Debug)]
pub struct Grid<T> {
    rows: Vec<Vec<T>>,
}

impl<T> Grid<T> {
    pub fn rows(&self) -> &[Vec<T>] {
        &self.rows
    }

    pub fn width(&self) -> isize {
        self.rows()[0].len() as isize
    }

    pub fn height(&self) -> isize {
        self.rows().len() as isize
    }
}

impl<T> Grid<T>
where
    T: PartialEq<T>,
{
    pub fn find(&self, v: &T) -> Option<(isize, isize)> {
        for y in 0..self.height() {
            for x in 0..self.width() {
                if &self.rows[y as usize][x as usize] == v {
                    return Some((x, y));
                }
            }
        }
        return None;
    }

    pub fn find_all(&self, v: &T) -> Vec<(isize, isize)> {
        let mut res = vec![];
        for y in 0..self.height() {
            for x in 0..self.width() {
                if &self.rows[y as usize][x as usize] == v {
                    res.push((x, y));
                }
            }
        }
        res
    }
}

impl<T> Grid<T>
where
    T: Copy,
{
    pub fn get(&self, x: isize, y: isize) -> Option<T> {
        if x < 0 || y < 0 {
            return None;
        }
        if x >= self.width() || y >= self.height() {
            return None;
        }
        Some(self.rows()[y as usize][x as usize])
    }

    pub fn flip_axis(&self) -> Self {
        let mut rows = Vec::with_capacity(self.rows.len());

        for x in 0..self.rows[0].len() {
            let mut row = Vec::with_capacity(self.rows[0].len());
            for line in &self.rows {
                row.push(line[x])
            }
            rows.push(row);
        }

        Self { rows }
    }

    pub fn rotate_cw(&self) -> Self {
        let mut rows = Vec::with_capacity(self.rows[0].len());
        for x in 0..self.rows[0].len() {
            let mut row = Vec::with_capacity(self.rows.len());
            for y in (0..self.rows.len()).rev() {
                row.push(self.rows[y][x]);
            }
            rows.push(row);
        }

        Self { rows }
    }

    pub fn mirror_horizontal(&self) -> Self {
        let mut rows = Vec::with_capacity(self.rows.len());
        for y in 0..self.rows.len() {
            let mut row = Vec::with_capacity(self.rows[0].len());
            for x in (0..self.rows[0].len()).rev() {
                row.push(self.rows[y][x]);
            }
            rows.push(row);
        }

        Self { rows }
    }

    pub fn mirror_vertical(&self) -> Self {
        let mut rows = Vec::with_capacity(self.rows.len());
        for y in (0..self.rows.len()).rev() {
            rows.push(self.rows[y].clone());
        }

        Self { rows }
    }
}

impl From<&str> for Grid<char> {
    fn from(value: &str) -> Self {
        Self {
            rows: value.lines().map(|l| l.chars().collect()).collect(),
        }
    }
}

impl<T> From<Vec<Vec<T>>> for Grid<T> {
    fn from(rows: Vec<Vec<T>>) -> Self {
        Self { rows }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn flip_axis() {
        let input = Grid::from(vec![vec![1, 2], vec![3, 4]]);
        let exp = Grid::from(vec![vec![1, 3], vec![2, 4]]);
        assert_eq!(exp, input.flip_axis());
    }

    #[test]
    fn rotate_cw() {
        let input = Grid::from(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
        let exp = Grid::from(vec![vec![7, 4, 1], vec![8, 5, 2], vec![9, 6, 3]]);
        assert_eq!(exp, input.rotate_cw());
    }

    #[test]
    fn rotate_cw_1x1() {
        let input = Grid::from(vec![vec![1]]);
        let exp = Grid::from(vec![vec![1]]);
        assert_eq!(exp, input.rotate_cw());
    }

    #[test]
    fn rotate_cw_2x2() {
        // 1 2      3 1
        // 3 4  ->  4 2
        let input = Grid::from(vec![vec![1, 2], vec![3, 4]]);
        let exp = Grid::from(vec![vec![3, 1], vec![4, 2]]);
        assert_eq!(exp, input.rotate_cw());
    }

    #[test]
    fn rotate_cw_4x4() {
        let input = Grid::from(vec![
            vec![1, 2, 3, 4],
            vec![5, 6, 7, 8],
            vec![9, 10, 11, 12],
            vec![13, 14, 15, 16],
        ]);
        let exp = Grid::from(vec![
            vec![13, 9, 5, 1],
            vec![14, 10, 6, 2],
            vec![15, 11, 7, 3],
            vec![16, 12, 8, 4],
        ]);
        assert_eq!(exp, input.rotate_cw());
    }

    #[test]
    fn rotate_cw_wide() {
        // 3 wide, 2 high -> 2 wide, 3 high
        // 1 2 3      4 1
        // 4 5 6  ->  5 2
        //            6 3
        let input = Grid::from(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        let exp = Grid::from(vec![vec![4, 1], vec![5, 2], vec![6, 3]]);
        let out = input.rotate_cw();
        assert_eq!(exp, out);
        assert_eq!((out.width(), out.height()), (2, 3));
    }

    #[test]
    fn rotate_cw_tall() {
        // 2 wide, 3 high -> 3 wide, 2 high
        // 1 2
        // 3 4  ->  5 3 1
        // 5 6      6 4 2
        let input = Grid::from(vec![vec![1, 2], vec![3, 4], vec![5, 6]]);
        let exp = Grid::from(vec![vec![5, 3, 1], vec![6, 4, 2]]);
        let out = input.rotate_cw();
        assert_eq!(exp, out);
        assert_eq!((out.width(), out.height()), (3, 2));
    }

    #[test]
    fn rotate_cw_single_row() {
        // 1 2 3 4  ->  single column
        let input = Grid::from(vec![vec![1, 2, 3, 4]]);
        let exp = Grid::from(vec![vec![1], vec![2], vec![3], vec![4]]);
        assert_eq!(exp, input.rotate_cw());
    }

    #[test]
    fn rotate_cw_single_column() {
        // single column -> row, read bottom to top
        let input = Grid::from(vec![vec![1], vec![2], vec![3], vec![4]]);
        let exp = Grid::from(vec![vec![4, 3, 2, 1]]);
        assert_eq!(exp, input.rotate_cw());
    }

    #[test]
    fn rotate_cw_four_times_is_identity() {
        let input = Grid::from(vec![
            vec![1, 2, 3, 4],
            vec![5, 6, 7, 8],
            vec![9, 10, 11, 12],
        ]);
        let out = input.rotate_cw().rotate_cw().rotate_cw().rotate_cw();
        assert_eq!(input, out);
    }

    #[test]
    fn rotate_cw_twice_reverses_rows_and_columns() {
        let input = Grid::from(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        let exp = Grid::from(vec![vec![6, 5, 4], vec![3, 2, 1]]);
        assert_eq!(exp, input.rotate_cw().rotate_cw());
    }

    // mirror_hz: flip left <-> right, i.e. reverse every row; row order stays
    // the same.

    #[test]
    fn mirror_hz_1x1() {
        let input = Grid::from(vec![vec![1]]);
        let exp = Grid::from(vec![vec![1]]);
        assert_eq!(exp, input.mirror_horizontal());
    }

    #[test]
    fn mirror_hz_2x2() {
        // 1 2      2 1
        // 3 4  ->  4 3
        let input = Grid::from(vec![vec![1, 2], vec![3, 4]]);
        let exp = Grid::from(vec![vec![2, 1], vec![4, 3]]);
        assert_eq!(exp, input.mirror_horizontal());
    }

    #[test]
    fn mirror_hz_3x3() {
        // middle column stays in place
        // 1 2 3      3 2 1
        // 4 5 6  ->  6 5 4
        // 7 8 9      9 8 7
        let input = Grid::from(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
        let exp = Grid::from(vec![vec![3, 2, 1], vec![6, 5, 4], vec![9, 8, 7]]);
        assert_eq!(exp, input.mirror_horizontal());
    }

    #[test]
    fn mirror_hz_wide() {
        // 4 wide, 2 high: dimensions are unchanged
        // 1 2 3 4      4 3 2 1
        // 5 6 7 8  ->  8 7 6 5
        let input = Grid::from(vec![vec![1, 2, 3, 4], vec![5, 6, 7, 8]]);
        let exp = Grid::from(vec![vec![4, 3, 2, 1], vec![8, 7, 6, 5]]);
        let out = input.mirror_horizontal();
        assert_eq!(exp, out);
        assert_eq!((out.width(), out.height()), (4, 2));
    }

    #[test]
    fn mirror_hz_tall() {
        // 2 wide, 3 high: dimensions are unchanged
        // 1 2      2 1
        // 3 4  ->  4 3
        // 5 6      6 5
        let input = Grid::from(vec![vec![1, 2], vec![3, 4], vec![5, 6]]);
        let exp = Grid::from(vec![vec![2, 1], vec![4, 3], vec![6, 5]]);
        let out = input.mirror_horizontal();
        assert_eq!(exp, out);
        assert_eq!((out.width(), out.height()), (2, 3));
    }

    #[test]
    fn mirror_hz_single_row() {
        let input = Grid::from(vec![vec![1, 2, 3, 4, 5]]);
        let exp = Grid::from(vec![vec![5, 4, 3, 2, 1]]);
        assert_eq!(exp, input.mirror_horizontal());
    }

    #[test]
    fn mirror_hz_single_column() {
        // nothing to swap: a single column is its own mirror image
        let input = Grid::from(vec![vec![1], vec![2], vec![3]]);
        let exp = Grid::from(vec![vec![1], vec![2], vec![3]]);
        assert_eq!(exp, input.mirror_horizontal());
    }

    #[test]
    fn mirror_hz_chars() {
        let input = Grid::from("ab.\n.#c");
        let exp = Grid::from(".ba\nc#.");
        assert_eq!(exp, input.mirror_horizontal());
    }

    #[test]
    fn mirror_hz_twice_is_identity() {
        let input = Grid::from(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        assert_eq!(input, input.mirror_horizontal().mirror_horizontal());
    }

    #[test]
    fn mirror_hz_does_not_modify_input() {
        let input = Grid::from(vec![vec![1, 2], vec![3, 4]]);
        let _ = input.mirror_horizontal();
        assert_eq!(Grid::from(vec![vec![1, 2], vec![3, 4]]), input);
    }

    #[test]
    fn mirror_hz_matches_flip_axis_then_rotate_cw() {
        // transposing and then rotating clockwise is the same as a left-right
        // mirror
        let input = Grid::from(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        assert_eq!(input.flip_axis().rotate_cw(), input.mirror_horizontal());
    }

    // mirror_vertical: flip top <-> bottom, i.e. reverse the row order; each
    // row stays as is.

    #[test]
    fn mirror_vertical_1x1() {
        let input = Grid::from(vec![vec![1]]);
        let exp = Grid::from(vec![vec![1]]);
        assert_eq!(exp, input.mirror_vertical());
    }

    #[test]
    fn mirror_vertical_2x2() {
        // 1 2      3 4
        // 3 4  ->  1 2
        let input = Grid::from(vec![vec![1, 2], vec![3, 4]]);
        let exp = Grid::from(vec![vec![3, 4], vec![1, 2]]);
        assert_eq!(exp, input.mirror_vertical());
    }

    #[test]
    fn mirror_vertical_3x3() {
        // middle row stays in place
        // 1 2 3      7 8 9
        // 4 5 6  ->  4 5 6
        // 7 8 9      1 2 3
        let input = Grid::from(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
        let exp = Grid::from(vec![vec![7, 8, 9], vec![4, 5, 6], vec![1, 2, 3]]);
        assert_eq!(exp, input.mirror_vertical());
    }

    #[test]
    fn mirror_vertical_wide() {
        // 4 wide, 2 high: dimensions are unchanged
        // 1 2 3 4      5 6 7 8
        // 5 6 7 8  ->  1 2 3 4
        let input = Grid::from(vec![vec![1, 2, 3, 4], vec![5, 6, 7, 8]]);
        let exp = Grid::from(vec![vec![5, 6, 7, 8], vec![1, 2, 3, 4]]);
        let out = input.mirror_vertical();
        assert_eq!(exp, out);
        assert_eq!((out.width(), out.height()), (4, 2));
    }

    #[test]
    fn mirror_vertical_tall() {
        // 2 wide, 4 high: dimensions are unchanged
        // 1 2      7 8
        // 3 4  ->  5 6
        // 5 6      3 4
        // 7 8      1 2
        let input = Grid::from(vec![vec![1, 2], vec![3, 4], vec![5, 6], vec![7, 8]]);
        let exp = Grid::from(vec![vec![7, 8], vec![5, 6], vec![3, 4], vec![1, 2]]);
        let out = input.mirror_vertical();
        assert_eq!(exp, out);
        assert_eq!((out.width(), out.height()), (2, 4));
    }

    #[test]
    fn mirror_vertical_single_row() {
        // nothing to swap: a single row is its own mirror image
        let input = Grid::from(vec![vec![1, 2, 3, 4, 5]]);
        let exp = Grid::from(vec![vec![1, 2, 3, 4, 5]]);
        assert_eq!(exp, input.mirror_vertical());
    }

    #[test]
    fn mirror_vertical_single_column() {
        let input = Grid::from(vec![vec![1], vec![2], vec![3]]);
        let exp = Grid::from(vec![vec![3], vec![2], vec![1]]);
        assert_eq!(exp, input.mirror_vertical());
    }

    #[test]
    fn mirror_vertical_chars() {
        let input = Grid::from("ab.\n.#c");
        let exp = Grid::from(".#c\nab.");
        assert_eq!(exp, input.mirror_vertical());
    }

    #[test]
    fn mirror_vertical_twice_is_identity() {
        let input = Grid::from(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        assert_eq!(input, input.mirror_vertical().mirror_vertical());
    }

    #[test]
    fn mirror_vertical_does_not_modify_input() {
        let input = Grid::from(vec![vec![1, 2], vec![3, 4]]);
        let _ = input.mirror_vertical();
        assert_eq!(Grid::from(vec![vec![1, 2], vec![3, 4]]), input);
    }

    #[test]
    fn mirror_vertical_matches_rotate_cw_then_flip_axis() {
        // rotating clockwise and then transposing is the same as a top-bottom
        // mirror
        let input = Grid::from(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        assert_eq!(input.rotate_cw().flip_axis(), input.mirror_vertical());
    }

    #[test]
    fn mirror_vertical_and_horizontal_is_rotate_180() {
        let input = Grid::from(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        let rotated = input.rotate_cw().rotate_cw();
        assert_eq!(rotated, input.mirror_vertical().mirror_horizontal());
        assert_eq!(rotated, input.mirror_horizontal().mirror_vertical());
    }
}
