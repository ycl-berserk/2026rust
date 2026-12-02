#[derive(Clone, Copy, Default)]
struct Node {
    best: (i128, usize),
    pending: i128,
}

pub struct RangeMin {
    len: usize,
    nodes: Vec<Node>,
}

impl RangeMin {
    pub fn new(values: &[i64]) -> Self {
        let len = values.len();
        let mut tree = Self {
            len,
            nodes: vec![Node::default(); len * 4],
        };
        if len > 0 {
            tree.build(1, 0, len, values);
        }
        tree
    }

    pub fn add(&mut self, start: usize, end: usize, delta: i64) -> bool {
        if start >= end || end > self.len {
            return false;
        }
        self.add_range(1, 0, self.len, start, end, i128::from(delta));
        true
    }

    pub fn set(&mut self, index: usize, value: i64) -> bool {
        if index >= self.len {
            return false;
        }
        self.set_point(1, 0, self.len, index, i128::from(value));
        true
    }

    pub fn min(&self, start: usize, end: usize) -> Option<(i64, usize)> {
        if start >= end || end > self.len {
            return None;
        }
        self.query(1, 0, self.len, start, end, 0)
            .map(|(value, index)| (value as i64, index))
    }

    fn build(&mut self, node: usize, left: usize, right: usize, values: &[i64]) {
        if right - left == 1 {
            self.nodes[node].best = (i128::from(values[left]), left);
            return;
        }
        let middle = left + (right - left) / 2;
        self.build(node * 2, left, middle, values);
        self.build(node * 2 + 1, middle, right, values);
        self.refresh(node);
    }

    fn refresh(&mut self, node: usize) {
        self.nodes[node].best = self.nodes[node * 2].best.min(self.nodes[node * 2 + 1].best);
    }

    fn apply(&mut self, node: usize, delta: i128) {
        self.nodes[node].best.0 += delta;
        self.nodes[node].pending += delta;
    }

    fn push(&mut self, node: usize) {
        let delta = std::mem::take(&mut self.nodes[node].pending);
        self.apply(node * 2, delta);
        self.apply(node * 2 + 1, delta);
    }

    fn add_range(
        &mut self,
        node: usize,
        left: usize,
        right: usize,
        start: usize,
        end: usize,
        delta: i128,
    ) {
        if right <= start || end <= left {
            return;
        }
        if start <= left && right <= end {
            self.apply(node, delta);
            return;
        }
        self.push(node);
        let middle = left + (right - left) / 2;
        self.add_range(node * 2, left, middle, start, end, delta);
        self.add_range(node * 2 + 1, middle, right, start, end, delta);
        self.refresh(node);
    }

    fn set_point(&mut self, node: usize, left: usize, right: usize, index: usize, value: i128) {
        if right - left == 1 {
            self.nodes[node] = Node {
                best: (value, index),
                pending: 0,
            };
            return;
        }
        self.push(node);
        let middle = left + (right - left) / 2;
        if index < middle {
            self.set_point(node * 2, left, middle, index, value);
        } else {
            self.set_point(node * 2 + 1, middle, right, index, value);
        }
        self.refresh(node);
    }

    fn query(
        &self,
        node: usize,
        left: usize,
        right: usize,
        start: usize,
        end: usize,
        inherited: i128,
    ) -> Option<(i128, usize)> {
        if right <= start || end <= left {
            return None;
        }
        let current = self.nodes[node];
        if start <= left && right <= end {
            return Some((current.best.0 + inherited, current.best.1));
        }
        let middle = left + (right - left) / 2;
        let inherited = inherited + current.pending;
        [
            self.query(node * 2, left, middle, start, end, inherited),
            self.query(node * 2 + 1, middle, right, start, end, inherited),
        ]
        .into_iter()
        .flatten()
        .min()
    }
}
