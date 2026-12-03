//! 区间加、单点覆盖与区间最小值。
//!
//! - 建表 O(n)，额外空间 O(n)
//! - 每次 `add` / `set` / `min`：O(log(n + 1))
//!
//! 增量的累积用 `i128` 完成，因此连续增量之和超出 `i64`（例如初值 `i64::MIN`
//! 连续加两次 `i64::MAX`）也不会溢出或 panic；只要更新合法（每个实际元素都能用
//! `i64` 表示），查询结果即可安全转回 `i64`。

/// 惰性传播线段树：节点最小值 + 最小值位置 + 区间增量标记。
pub struct RangeMin {
    n: usize,
    /// `min[i]`：节点 i 所辖区间的最小值，已包含节点 i 自身的待下传增量。
    min: Vec<i128>,
    /// `arg[i]`：节点 i 所辖区间中取得最小值的最小绝对下标。
    arg: Vec<usize>,
    /// `lazy[i]`：节点 i 所辖区间上已记录、尚未下传给子节点的增量。
    lazy: Vec<i128>,
}

impl RangeMin {
    /// 建立输入数据的独立副本。
    pub fn new(values: &[i64]) -> Self {
        let n = values.len();
        if n == 0 {
            return Self {
                n: 0,
                min: Vec::new(),
                arg: Vec::new(),
                lazy: Vec::new(),
            };
        }
        let mut st = Self {
            n,
            min: vec![0i128; 4 * n],
            arg: vec![0usize; 4 * n],
            lazy: vec![0i128; 4 * n],
        };
        st.build(values, 1, 0, n);
        st
    }

    /// 对半开区间 `[start, end)` 的每个元素加上 `delta`。
    ///
    /// 区间为空、倒序或越界时返回 `false` 且不做任何修改。
    pub fn add(&mut self, start: usize, end: usize, delta: i64) -> bool {
        if start >= end || end > self.n {
            return false;
        }
        self.range_add(1, 0, self.n, start, end, delta as i128);
        true
    }

    /// 把下标 `index` 的元素覆盖为 `value`，此前累积的增量不再影响它。
    ///
    /// 越界时返回 `false` 且不做任何修改。
    pub fn set(&mut self, index: usize, value: i64) -> bool {
        if index >= self.n {
            return false;
        }
        self.point_set(1, 0, self.n, index, value as i128);
        true
    }

    /// 返回半开区间 `[start, end)` 中的最小值及其绝对下标；
    /// 多个最小值时取下标最小者。区间无效时返回 `None`。
    pub fn min(&self, start: usize, end: usize) -> Option<(i64, usize)> {
        if start >= end || end > self.n {
            return None;
        }
        self.range_min(1, 0, self.n, start, end, 0)
            .map(|(v, i)| (v as i64, i))
    }

    // ---- 内部实现 ----

    /// 自底向上构建，O(n)。
    fn build(&mut self, values: &[i64], node: usize, l: usize, r: usize) {
        if r - l == 1 {
            self.min[node] = values[l] as i128;
            self.arg[node] = l;
            return;
        }
        let mid = (l + r) / 2;
        self.build(values, node * 2, l, mid);
        self.build(values, node * 2 + 1, mid, r);
        self.pull(node);
    }

    /// 由左右儿子合并出当前节点的最小值与最小下标（相等时取左边）。
    fn pull(&mut self, node: usize) {
        let lc = node * 2;
        let rc = node * 2 + 1;
        if self.min[lc] <= self.min[rc] {
            self.min[node] = self.min[lc];
            self.arg[node] = self.arg[lc];
        } else {
            self.min[node] = self.min[rc];
            self.arg[node] = self.arg[rc];
        }
    }

    /// 把当前节点的增量标记下传给两个儿子。仅在非叶节点上调用。
    fn push(&mut self, node: usize) {
        let tag = self.lazy[node];
        if tag != 0 {
            for child in [node * 2, node * 2 + 1] {
                self.min[child] += tag;
                self.lazy[child] += tag;
            }
            self.lazy[node] = 0;
        }
    }

    /// 区间加。调用时保证 `[ql, qr) ⊆ [l, r)` 且非空。
    fn range_add(
        &mut self,
        node: usize,
        l: usize,
        r: usize,
        ql: usize,
        qr: usize,
        delta: i128,
    ) {
        if ql <= l && r <= qr {
            self.min[node] += delta;
            self.lazy[node] += delta;
            return;
        }
        self.push(node);
        let mid = (l + r) / 2;
        if ql < mid {
            self.range_add(node * 2, l, mid, ql, qr, delta);
        }
        if qr > mid {
            self.range_add(node * 2 + 1, mid, r, ql, qr, delta);
        }
        self.pull(node);
    }

    /// 单点覆盖：先下传到叶子，丢弃该点旧值与历史增量，再写入新值。
    fn point_set(&mut self, node: usize, l: usize, r: usize, index: usize, value: i128) {
        if r - l == 1 {
            self.min[node] = value;
            self.arg[node] = index;
            self.lazy[node] = 0;
            return;
        }
        self.push(node);
        let mid = (l + r) / 2;
        if index < mid {
            self.point_set(node * 2, l, mid, index, value);
        } else {
            self.point_set(node * 2 + 1, mid, r, index, value);
        }
        self.pull(node);
    }

    /// 区间最小值查询。`extra` 是祖先上尚未下传到本节点的增量之和，
    /// 因此本子树的真实最小值为 `min[node] + extra`。查询只读，无需下传。
    fn range_min(
        &self,
        node: usize,
        l: usize,
        r: usize,
        ql: usize,
        qr: usize,
        extra: i128,
    ) -> Option<(i128, usize)> {
        if ql <= l && r <= qr {
            return Some((self.min[node] + extra, self.arg[node]));
        }
        let mid = (l + r) / 2;
        let child_extra = extra + self.lazy[node];
        let left = if ql < mid {
            self.range_min(node * 2, l, mid, ql, qr, child_extra)
        } else {
            None
        };
        let right = if qr > mid {
            self.range_min(node * 2 + 1, mid, r, ql, qr, child_extra)
        } else {
            None
        };
        match (left, right) {
            (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let mut rm = RangeMin::new(&[5, 3, 3, 7]);
        assert_eq!(rm.min(0, 4), Some((3, 1)));
        assert_eq!(rm.min(2, 4), Some((3, 2)));
        assert!(rm.add(0, 4, 2));
        assert_eq!(rm.min(0, 4), Some((5, 1)));
        assert!(rm.set(2, 1));
        assert_eq!(rm.min(0, 4), Some((1, 2)));
    }

    #[test]
    fn set_discards_previous_adds() {
        let mut rm = RangeMin::new(&[10, 10]);
        assert!(rm.add(0, 2, 5));
        assert!(rm.set(0, 0));
        assert_eq!(rm.min(0, 2), Some((0, 0)));
        assert!(rm.add(0, 2, 3));
        assert_eq!(rm.min(0, 2), Some((3, 0)));
    }

    #[test]
    fn invalid_ops_change_nothing() {
        let mut rm = RangeMin::new(&[4, 4, 4]);
        assert!(!rm.add(2, 2, 100));
        assert!(!rm.add(3, 1, 100));
        assert!(!rm.add(0, 4, 100));
        assert!(!rm.set(3, 0));
        assert_eq!(rm.min(0, 3), Some((4, 0)));
        assert_eq!(rm.min(1, 1), None);
        assert_eq!(rm.min(0, 9), None);
    }

    #[test]
    fn empty_input() {
        let mut rm = RangeMin::new(&[]);
        assert_eq!(rm.min(0, 0), None);
        assert!(!rm.add(0, 0, 1));
        assert!(!rm.set(0, 1));
    }

    #[test]
    fn i128_accumulation() {
        let mut rm = RangeMin::new(&[i64::MIN]);
        assert!(rm.add(0, 1, i64::MAX));
        assert!(rm.add(0, 1, i64::MAX));
        assert_eq!(rm.min(0, 1), Some((i64::MAX - 1, 0)));
    }
}
