use std::ops::{Index, IndexMut};

pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    cells: Vec<T>,
}

impl<T> Grid<T> {
    pub fn from_rows<R, C>(rows: R) -> Self
    where
        R: IntoIterator<Item = C>,
        C: IntoIterator<Item = T>,
    {
        let mut cells = Vec::new();
        let mut width = 0;
        let mut height = 0;
        for row in rows {
            let before = cells.len();
            cells.extend(row);
            let row_len = cells.len() - before;
            if height == 0 {
                width = row_len;
            } else {
                assert_eq!(row_len, width, "row {height} has a different length");
            }
            height += 1;
        }
        Grid {
            width,
            height,
            cells,
        }
    }
    pub fn parse<'a>(rows: impl IntoIterator<Item = &'a str>, f: impl Fn(u8) -> T) -> Self {
        Self::from_rows(rows.into_iter().map(|row| row.bytes().map(&f)))
    }

    pub fn get<N: TryInto<usize>>(&self, x: N, y: N) -> Option<&T> {
        let (x, y) = (x.try_into().ok()?, y.try_into().ok()?);
        self.index(x, y).map(|i| &self.cells[i])
    }

    pub fn get_mut<N: TryInto<usize>>(&mut self, x: N, y: N) -> Option<&mut T> {
        let (x, y) = (x.try_into().ok()?, y.try_into().ok()?);
        self.index(x, y).map(|i| &mut self.cells[i])
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator {
        self.cells.iter()
    }

    pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut T> + ExactSizeIterator {
        self.cells.iter_mut()
    }

    pub fn iter_coords(
        &self,
    ) -> impl DoubleEndedIterator<Item = ((usize, usize), &T)> + ExactSizeIterator {
        self.cells
            .iter()
            .enumerate()
            .map(|(i, v)| ((i % self.width, i / self.width), v))
    }

    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells.iter().map(f).collect(),
        }
    }

    pub fn map_coords<U>(&self, mut f: impl FnMut((usize, usize), &T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.iter_coords().map(|(p, v)| f(p, v)).collect(),
        }
    }

    fn index(&self, x: usize, y: usize) -> Option<usize> {
        (x < self.width && y < self.height).then(|| y * self.width + x)
    }
}

impl<T: Clone> Grid<T> {
    pub fn filled(width: usize, height: usize, value: T) -> Self {
        Grid {
            width,
            height,
            cells: vec![value; width * height],
        }
    }
}

impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;
    fn index(&self, (x, y): (usize, usize)) -> &T {
        self.get(x, y).expect("grid index out of bounds")
    }
}

impl<T> IndexMut<(usize, usize)> for Grid<T> {
    fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut T {
        self.get_mut(x, y).expect("grid index out of bounds")
    }
}
