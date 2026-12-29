use std::{
    iter,
    ops::{
        Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, Sub, SubAssign,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Vector<T, const N: usize>([T; N]);

pub type Vec2<T> = Vector<T, 2>;
pub type Vec3<T> = Vector<T, 3>;

impl<T: Copy> Vector<T, 2> {
    pub fn x(&self) -> T {
        self.0[0]
    }
    pub fn y(&self) -> T {
        self.0[1]
    }
    pub fn x_mut(&mut self) -> &mut T {
        &mut self.0[0]
    }
    pub fn y_mut(&mut self) -> &mut T {
        &mut self.0[1]
    }
}

impl<T: Copy> Vector<T, 3> {
    pub fn x(&self) -> T {
        self.0[0]
    }
    pub fn y(&self) -> T {
        self.0[1]
    }
    pub fn z(&self) -> T {
        self.0[2]
    }
    pub fn x_mut(&mut self) -> &mut T {
        &mut self.0[0]
    }
    pub fn y_mut(&mut self) -> &mut T {
        &mut self.0[1]
    }
    pub fn z_mut(&mut self) -> &mut T {
        &mut self.0[2]
    }
}
pub trait Num:
    Copy
    + Default
    + PartialOrd
    + std::fmt::Debug
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + Neg<Output = Self>
    + iter::Sum
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
{
}
impl<T> Num for T where
    T: Copy
        + Default
        + PartialOrd
        + std::fmt::Debug
        + Add<Output = T>
        + Sub<Output = T>
        + Mul<Output = T>
        + Div<Output = T>
        + Neg<Output = T>
        + Rem<Output = T>
        + iter::Sum
        + iter::Product
        + AddAssign
        + SubAssign
        + MulAssign
        + DivAssign
{
}

// for Vectors that don't require Math operations
impl<const N: usize, T> Vector<T, N> {
    pub fn get<U: TryInto<usize>>(&self, i: U) -> Option<&T> {
        let i = i.try_into().ok()?;
        self.0.get(i)
    }

    pub fn get_mut<U: TryInto<usize>>(&mut self, i: U) -> Option<&mut T> {
        let i = i.try_into().ok()?;
        self.0.get_mut(i)
    }

    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Vector<U, N> {
        Vector(self.0.map(f))
    }

    pub fn cast<U>(self) -> Vector<U, N>
    where
        T: Into<U>,
    {
        self.map(Into::into)
    }

    pub fn try_cast<U>(self) -> Option<Vector<U, N>>
    where
        T: TryInto<U>,
    {
        let converted: [Option<U>; N] = self.0.map(|x| x.try_into().ok());
        if converted.iter().any(Option::is_none) {
            return None;
        }
        Some(Vector(converted.map(Option::unwrap)))
    }
}
// for Vectors that require Math operations
impl<const N: usize, T: Num> Vector<T, N> {
    pub fn squared_distance(&self, other: &Vector<T, N>) -> T {
        self.0
            .iter()
            .zip(&other.0)
            .map(|(&lhs, &rhs)| {
                let d = lhs - rhs;
                d * d
            })
            .sum()
    }
    pub fn dot(&self, other: &Vector<T, N>) -> T {
        self.0
            .iter()
            .zip(&other.0)
            .map(|(lhs, rhs)| *lhs * *rhs)
            .sum()
    }
}

impl<const N: usize, T: Add<Output = T> + Copy> Add for Vector<T, N> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Vector(std::array::from_fn(|i| self[i] + rhs[i]))
    }
}

impl<const N: usize, T: AddAssign + Copy> AddAssign for Vector<T, N> {
    fn add_assign(&mut self, rhs: Self) {
        for (a, b) in self.0.iter_mut().zip(rhs.0) {
            *a += b
        }
    }
}

impl<const N: usize, T: Sub<Output = T> + Copy> Sub for Vector<T, N> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Vector(std::array::from_fn(|i| self[i] - rhs[i]))
    }
}

impl<const N: usize, T: SubAssign + Copy> SubAssign for Vector<T, N> {
    fn sub_assign(&mut self, rhs: Self) {
        for (a, b) in self.0.iter_mut().zip(rhs.0) {
            *a -= b
        }
    }
}
// -a
impl<const N: usize, T: Neg<Output = T> + Copy> Neg for Vector<T, N> {
    type Output = Self;
    fn neg(self) -> Self {
        Vector(self.0.map(|x| -x))
    }
}

// a * 3 (scaling by a number: note the right-hand side is T, not Self)
impl<const N: usize, T: Mul<Output = T> + Copy> Mul<T> for Vector<T, N> {
    type Output = Self;
    fn mul(self, k: T) -> Self {
        Vector(self.0.map(|x| x * k))
    }
}

impl<const N: usize, T: Div<Output = T> + Copy> Div<T> for Vector<T, N> {
    type Output = Self;
    fn div(self, k: T) -> Self {
        Vector(self.0.map(|x| x / k))
    }
}

impl<const N: usize> Vector<usize, N> {
    pub fn checked_add_signed(mut self, rhs: Vector<isize, N>) -> Option<Self> {
        for (l, r) in self.0.iter_mut().zip(rhs.0) {
            *l = l.checked_add_signed(r)?
        }
        Some(self)
    }
    pub fn checked_add(mut self, rhs: Self) -> Option<Self> {
        for (l, r) in self.0.iter_mut().zip(rhs.0) {
            *l = l.checked_add(r)?
        }
        Some(self)
    }
    pub fn checked_sub_signed(mut self, rhs: Vector<isize, N>) -> Option<Self> {
        for (l, r) in self.0.iter_mut().zip(rhs.0) {
            *l = l.checked_sub_signed(r)?
        }
        Some(self)
    }
    pub fn checked_sub(mut self, rhs: Self) -> Option<Self> {
        for (l, r) in self.0.iter_mut().zip(rhs.0) {
            *l = l.checked_sub(r)?
        }
        Some(self)
    }
}

impl<T: Default, const N: usize> Default for Vector<T, N> {
    fn default() -> Self {
        Vector(std::array::from_fn(|_| T::default()))
    }
}
impl<const N: usize, T> From<[T; N]> for Vector<T, N> {
    fn from(a: [T; N]) -> Self {
        Vector(a)
    }
}

impl<const N: usize, T, U: TryInto<usize>> Index<U> for Vector<T, N> {
    type Output = T;
    fn index(&self, x: U) -> &T {
        self.get(x).expect("grid index out of bounds")
    }
}

impl<const N: usize, T, U: TryInto<usize>> IndexMut<U> for Vector<T, N> {
    fn index_mut(&mut self, x: U) -> &mut T {
        self.get_mut(x).expect("grid index out of bounds")
    }
}

impl<T> Vec2<T> {
    pub const fn new(x: T, y: T) -> Self {
        Vector([x, y])
    }
}

//for those that require math
impl<T: Num> Vec2<T> {
    pub fn cross(&self, other: Vec2<T>) -> T {
        self.x() * other.y() - self.y() * other.x()
    }
}

impl<T> Vec3<T> {
    pub const fn new(x: T, y: T, z: T) -> Self {
        Vector([x, y, z])
    }
}

//for those that require math
impl<T: Num> Vec3<T> {
    pub fn cross(&self, other: Vec3<T>) -> Vec3<T> {
        Vec3::new(
            self.y() * other.z() - self.z() * other.y(),
            self.z() * other.x() - self.x() * other.z(),
            self.x() * other.y() - self.y() * other.x(),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Intersection<T> {
    None,
    Point(Vec2<T>),
    Segment(Vec2<T>, Vec2<T>),
}

pub fn intersect_at<T: Num + Ord>(p: &[Vec2<T>; 2], q: &[Vec2<T>; 2]) -> Intersection<T> {
    let zero = T::default();
    let r = p[1] - p[0];
    let s = q[1] - q[0];

    let denom = r.cross(s);
    let u_num = (q[0] - p[0]).cross(r);
    let t_num = (q[0] - p[0]).cross(s);

    //collinear
    if denom == zero {
        // parallel lines
        if u_num != zero {
            return Intersection::None;
        }

        //overlapping
        let rr = r.dot(&r);
        let a = (q[0] - p[0]).dot(&r);
        let b = a + s.dot(&r);
        let lo = a.min(b).max(zero);
        let hi = a.max(b).min(rr);
        if lo < hi {
            let s0 = p[0] + (r * lo) / rr;
            let s1 = p[0] + (r * hi) / rr;
            return Intersection::Segment(s0, s1);
        }
    }

    {
        let (denom, t_num, u_num) = if denom < zero {
            (-denom, -t_num, -u_num)
        } else {
            (denom, t_num, u_num)
        };

        if !(zero..=denom).contains(&t_num) || !(zero..=denom).contains(&u_num) {
            return Intersection::None;
        }
    }
    let point = p[0] + (r * t_num) / denom;
    return Intersection::Point(point);
}

pub fn intersect<T: Num + Ord>(p: &[Vec2<T>; 2], q: &[Vec2<T>; 2]) -> bool {
    match intersect_at(p, q) {
        Intersection::None => false,
        Intersection::Point(_) | Intersection::Segment(_, _) => true,
    }
}
