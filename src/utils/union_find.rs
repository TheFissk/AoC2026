use crate::utils::{Vec2, vector::Num};

pub struct UnionFind<T: Num> {
    parent: Vec<usize>,
    offset: Vec<Vec2<T>>,
}

impl<T: Num> UnionFind<T> {
    pub fn find(&mut self, idx: usize) -> (usize, Vec2<T>) {
        let parent = self.parent[idx];
        if parent == idx {
            return (idx, self.offset[idx]);
        }
        let (root, p_off) = self.find(parent);
        self.parent[idx] = root;
        self.offset[idx] = self.offset[idx] + p_off;
        (root, self.offset[idx])
    }

    //returns true if there is a merge
    pub fn union(&mut self, a: usize, b: usize, offset: Vec2<T>) -> bool {
        let (root_a, offset_a) = self.find(a);
        let (root_b, offset_b) = self.find(b);
        if root_a == root_b {
            assert!(offset_a + offset == offset_b);
            return false;
        }
        self.parent[root_a] = root_b;
        self.offset[root_a] = offset_b - offset_a - offset;
        true
    }
}
