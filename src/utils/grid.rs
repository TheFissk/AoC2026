use std::{
    iter::FusedIterator,
    ops::{Index, IndexMut},
    writeln,
};

use crate::utils::Vec2;

pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    cells: Vec<T>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GridCell<'a, T> {
    pub pos: Vec2<usize>,
    pub value: &'a T,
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
    pub fn parse<'a>(
        rows: impl IntoIterator<Item = &'a str>,
        mut f: impl FnMut(char) -> T,
    ) -> Self {
        Self::from_rows(
            rows.into_iter()
                .map(|row| row.chars().map(&mut f).collect::<Vec<T>>()),
        )
    }

    pub fn parse_cells<'a>(
        rows: impl IntoIterator<Item = &'a str>,
        mut f: impl FnMut(Vec2<usize>, char) -> T,
    ) -> Self {
        Self::from_rows(rows.into_iter().enumerate().map(|(y, row)| {
            row.chars()
                .enumerate()
                .map(|(x, c)| f(Vec2::new(x, y), c))
                .collect::<Vec<T>>()
        }))
    }

    pub fn get<N: TryInto<usize>>(&self, x: N, y: N) -> Option<&T> {
        let (x, y) = (x.try_into().ok()?, y.try_into().ok()?);
        self.index(x, y).map(|i| &self.cells[i])
    }

    pub fn get_mut<N: TryInto<usize>>(&mut self, x: N, y: N) -> Option<&mut T> {
        let (x, y) = (x.try_into().ok()?, y.try_into().ok()?);
        self.index(x, y).map(|i| &mut self.cells[i])
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.cells.iter()
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.cells.iter_mut()
    }

    pub fn map<'a, U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells.iter().map(f).collect(),
        }
    }

    pub fn cells<'a>(
        &'a self,
    ) -> impl DoubleEndedIterator<Item = GridCell<'a, T>> + ExactSizeIterator + FusedIterator + Clone
    {
        self.cells.iter().enumerate().map(|(i, v)| GridCell {
            pos: self.from_index(i).unwrap_or_else(|| unreachable!()),
            value: v,
        })
    }

    pub fn map_cells<'a, U>(&'a self, mut f: impl FnMut(GridCell<'a, T>) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells().map(|grid_cell| f(grid_cell)).collect(),
        }
    }

    fn index(&self, x: usize, y: usize) -> Option<usize> {
        (x < self.width && y < self.height).then(|| y * self.width + x)
    }

    fn from_index(&self, i: usize) -> Option<Vec2<usize>> {
        (i < self.cells.len()).then(|| Vec2::new(i % self.width, i / self.width))
    }
}

impl<'a, T> IntoIterator for &'a Grid<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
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

impl<T: std::fmt::Display> std::fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                write!(f, "{}", self[(x, y)])?;
            }
            if y <= self.height {
                writeln!(f)?
            }
        }
        Ok(())
    }
}
