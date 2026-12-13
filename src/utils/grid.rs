use crate::utils::point::Point;
use std::ops::{Index, IndexMut};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Grid<T> {
    pub width: i64,
    pub height: i64,
    pub values: Vec<T>,
}

impl Grid<u8> {
    #[inline]
    pub fn parse(input: &str) -> Self {
        let raw: Vec<_> = input.lines().map(str::as_bytes).collect();
        let width = raw[0].len() as i64;
        let height = raw.len() as i64;
        let mut values = Vec::with_capacity((width * height) as usize);
        raw.iter().for_each(|slice| values.extend_from_slice(slice));
        Grid {
            width,
            height,
            values,
        }
    }

    pub fn print(&self, focus: Option<Point>) {
        for y in 0..self.height {
            for x in 0..self.width {
                let point = Point::new(x, y);

                if let Some(focus) = focus
                    && focus == point
                {
                    print!("@");
                    continue;
                }
                print!("{}", self[point] as char);
            }
            println!();
        }
        println!();
    }
}

impl<T: Clone> Grid<T> {
    pub fn new(width: i64, height: i64, seed: T) -> Self {
        let values = vec![seed; (width * height) as usize];

        Grid {
            width,
            height,
            values,
        }
    }

    pub fn rotate_clockwise(&self) -> Self {
        let mut values = Vec::with_capacity(self.values.len());
        for x in 0..self.width {
            for y in (0..self.height).rev() {
                values.push(self[Point::new(x, y)].clone());
            }
        }

        Grid {
            width: self.height,
            height: self.width,
            values,
        }
    }

    pub fn flip_horizontal(&self) -> Self {
        let mut values = Vec::with_capacity(self.values.len());
        for y in 0..self.height {
            for x in (0..self.width).rev() {
                values.push(self[Point::new(x, y)].clone());
            }
        }

        Grid {
            width: self.width,
            height: self.height,
            values,
        }
    }

    // Lazy
    pub fn flip_vertical(&self) -> Self {
        self.rotate_clockwise().rotate_clockwise().flip_horizontal()
    }

    pub fn in_bounds(&self, p: &Point) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
    }

    #[inline]
    pub fn orthogonal_neighbors(&self, point: Point) -> Vec<Point> {
        point
            .orthogonal_neighbors()
            .into_iter()
            .filter(|p| self.in_bounds(p))
            .collect()
    }
}

impl<T: PartialEq> Grid<T> {
    pub fn find(&self, value: &T) -> Option<Point> {
        if let Some(i) = self.values.iter().position(|v| v == value) {
            Some(Point::new(i as i64 % self.width, i as i64 / self.width))
        } else {
            None
        }
    }
}

impl<T> Grid<T> {
    pub fn points(&self) -> impl Iterator<Item = Point> {
        (0..self.values.len())
            .map(|i| Point::new(i as i64 % self.width, i as i64 / self.width))
            .into_iter()
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    #[inline]
    fn index(&self, index: Point) -> &Self::Output {
        &self.values[(self.width * index.y + index.x) as usize]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.values[(self.width * index.y + index.x) as usize]
    }
}
