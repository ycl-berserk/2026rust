//! 区间加、单点覆盖与区间最小值查询。
//!
//! 所有区间均为半开区间 `[start, end)`。
//! 建树 O(n)，额外空间 O(n)，每次更新/查询 O(log(n + 1))。

/// 维护一份 `i64` 数组的独立副本，支持：
///
/// * `add(start, end, delta)`：给 `[start, end)` 内每个元素加上 `delta`；
/// * `set(index, value)`：把 `index` 处元素覆盖为 `value`，
///   此前累计到该下标的增量不再影响新值；
/// * `min(start, end)`：返回区间最小值及其绝对下标，
///   最小值相同时取下标最小者。
///
/// 内部使用 `i128` 保存节点最小值与惰性增量，
/// 因此连续增量累加超出 `i64` 范围时也不会溢出或 panic。
#[derive(Clone, Debug)]
pub struct RangeMin {
    n: usize,
    /// 节点所辖区间的真实最小值（已包含本节点的 `lazy`）。
    min: Vec<i128>,
    /// 尚未下传给子节点的增量。
    lazy: Vec<i128>,
    /// 节点所辖区间内取得 `min` 的最左绝对下标。
    idx: Vec<usize>,
}

impl RangeMin {
    /// 建立 `values` 的独立副本（空输入允许）。
    pub fn new(values: &[i64]) -> Self {
        let n = values.len();
        let mut tree = RangeMin {
            n,
            min: Vec::new(),
            lazy: Vec::new(),
            idx: Vec::new(),
        };
        if n == 0 {
            return tree;
        }
        // 4n 个节点足够覆盖任意形状的二叉递归区间树。
        let cap = 4 * n;
        tree.min = vec![0; cap];
        tree.lazy = vec![0; cap];
        tree.idx = vec![0; cap];
        tree.build(1, 0, n, values);
        tree
    }

    /// 给 `[start, end)` 内每个元素加上 `delta`。
    ///
    /// 区间为空、倒序或越界时返回 `false`，且不修改任何值。
    pub fn add(&mut self, start: usize, end: usize, delta: i64) -> bool {
        if !Self::valid_range(self.n, start, end) {
            return false;
        }
        self.add_range(1, 0, self.n, start, end, i128::from(delta));
        true
    }

    /// 把下标 `index` 处的元素覆盖为 `value`。
    ///
    /// 下标越界时返回 `false`，且不修改任何值。
    pub fn set(&mut self, index: usize, value: i64) -> bool {
        if index >= self.n {
            return false;
        }
        self.set_point(1, 0, self.n, index, i128::from(value));
        true
    }

    /// 返回 `[start, end)` 内最小值及其绝对下标（最小值相同时取下标最小者）。
    ///
    /// 区间为空、倒序或越界时返回 `None`。
    pub fn min(&self, start: usize, end: usize) -> Option<(i64, usize)> {
        if !Self::valid_range(self.n, start, end) {
            return None;
        }
        self.query(1, 0, self.n, start, end, 0)
            .map(|(v, i)| (to_i64(v), i))
    }

    #[inline]
    fn valid_range(n: usize, start: usize, end: usize) -> bool {
        start < end && end <= n
    }

    fn build(&mut self, node: usize, l: usize, r: usize, values: &[i64]) {
        if r - l == 1 {
            self.min[node] = i128::from(values[l]);
            self.idx[node] = l;
            return;
        }
        let mid = l + (r - l) / 2;
        self.build(node * 2, l, mid, values);
        self.build(node * 2 + 1, mid, r, values);
        self.pull(node);
    }

    /// 用子节点信息更新当前节点（要求 `lazy[node] == 0`）。
    #[inline]
    fn pull(&mut self, node: usize) {
        let lc = node * 2;
        let rc = node * 2 + 1;
        // 左子区间下标更小，故取 `<=` 可保证并列时选最左下标。
        if self.min[lc] <= self.min[rc] {
            self.min[node] = self.min[lc];
            self.idx[node] = self.idx[lc];
        } else {
            self.min[node] = self.min[rc];
            self.idx[node] = self.idx[rc];
        }
    }

    /// 把当前节点的惰性增量下传给两个子节点。
    #[inline]
    fn push(&mut self, node: usize) {
        let d = self.lazy[node];
        if d != 0 {
            let lc = node * 2;
            let rc = node * 2 + 1;
            self.min[lc] += d;
            self.lazy[lc] += d;
            self.min[rc] += d;
            self.lazy[rc] += d;
            self.lazy[node] = 0;
        }
    }

    fn add_range(&mut self, node: usize, l: usize, r: usize, ql: usize, qr: usize, delta: i128) {
        if qr <= l || r <= ql {
            return;
        }
        if ql <= l && r <= qr {
            self.min[node] += delta;
            self.lazy[node] += delta;
            return;
        }
        self.push(node);
        let mid = l + (r - l) / 2;
        self.add_range(node * 2, l, mid, ql, qr, delta);
        self.add_range(node * 2 + 1, mid, r, ql, qr, delta);
        self.pull(node);
    }

    fn set_point(&mut self, node: usize, l: usize, r: usize, index: usize, value: i128) {
        if r - l == 1 {
            self.min[node] = value;
            self.lazy[node] = 0;
            return;
        }
        self.push(node);
        let mid = l + (r - l) / 2;
        if index < mid {
            self.set_point(node * 2, l, mid, index, value);
        } else {
            self.set_point(node * 2 + 1, mid, r, index, value);
        }
        self.pull(node);
    }

    /// `acc` 为所有祖先节点尚未下传增量之和，
    /// 该子树真实值 = `min[node] + acc`。
    fn query(
        &self,
        node: usize,
        l: usize,
        r: usize,
        ql: usize,
        qr: usize,
        acc: i128,
    ) -> Option<(i128, usize)> {
        if qr <= l || r <= ql {
            return None;
        }
        if ql <= l && r <= qr {
            return Some((self.min[node] + acc, self.idx[node]));
        }
        let mid = l + (r - l) / 2;
        let next_acc = acc + self.lazy[node];
        let left = self.query(node * 2, l, mid, ql, qr, next_acc);
        let right = self.query(node * 2 + 1, mid, r, ql, qr, next_acc);
        match (left, right) {
            (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }
}

/// 有效状态下结果必然可表示为 `i64`；此处仅作防御性的饱和转换，绝不 panic。
#[inline]
fn to_i64(v: i128) -> i64 {
    if v > i128::from(i64::MAX) {
        i64::MAX
    } else if v < i128::from(i64::MIN) {
        i64::MIN
    } else {
        v as i64
    }
}
