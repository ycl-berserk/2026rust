# 区间加、单点覆盖与最小值

在 Rust 1.91 实现一个公开类型 `RangeMin` 及以下方法：

    impl RangeMin {
        pub fn new(values: &[i64]) -> Self;
        pub fn add(&mut self, start: usize, end: usize, delta: i64) -> bool;
        pub fn set(&mut self, index: usize, value: i64) -> bool;
        pub fn min(&self, start: usize, end: usize) -> Option<(i64, usize)>;
    }

`new` 建立输入的独立副本。`add` 给半开区间 `[start, end)` 的每个值加上 `delta`。`set` 把当前下标的值覆盖为 `value`，此前对该下标的增量不再影响新值。两种更新成功时返回 `true`。

`min` 返回半开区间中最小值和它的绝对下标，最小值有多个时取下标最小的那个。空区间、倒序区间或越界区间无效，`min` 返回 `None`，`add` 返回 `false`。越界 `set` 返回 `false`。无效更新不能修改任何值。空输入允许构造。

对于有效更新，保证更新后的每个实际元素都可用 `i64` 表示。连续增量的累加值可能超出 `i64`，例如初值为 `i64::MIN`，连续加两次 `i64::MAX`。这类有效更新仍须返回正确的结果且不得 panic。无效更新不受增量限制。

建表时间和额外空间为 O(n)，每次更新或查询为 O(log(n + 1))。只输出 `lib.rs`，只使用标准库，不得使用 `unsafe`。
