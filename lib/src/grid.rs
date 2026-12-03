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

    pub fn flip(grid: &[Vec<T>]) -> Self {
        let mut rows = vec![];

        for x in 0..grid[0].len() {
            let mut row = vec![];
            for line in grid {
                row.push(line[x])
            }
            rows.push(row);
        }

        Self { rows }
    }
}

impl<S> From<S> for Grid<char>
where
    S: AsRef<str>,
{
    fn from(value: S) -> Self {
        Self {
            rows: value
                .as_ref()
                .lines()
                .map(|l| l.chars().collect())
                .collect(),
        }
    }
}
