pub fn stable_partition(values: &mut [i32], keep: impl Fn(i32) -> bool) {
    let n = values.len();
    if n < 2 {
        return;
    }

    // 自底向上归并：每一轮把相邻的两个“内部已划分好”的块合并。
    // 合并 = 用一次 rotate 把左块的 keep==false 段与右块的 keep==true 段交换位置，
    // rotate 是稳定置换，因此两组内部相对顺序不变。
    // 每个块中 true 的个数通过重新扫描得到，故额外空间严格 O(1)。
    let mut block = 1usize;
    while block < n {
        let step = block.saturating_mul(2);
        let mut i = 0usize;
        while i < n {
            let left_end = n.min(i.saturating_add(block));
            let right_end = n.min(i.saturating_add(step));

            let mut kept_left = 0usize;
            for &v in &values[i..left_end] {
                if keep(v) {
                    kept_left += 1;
                }
            }

            let mut kept_right = 0usize;
            for &v in &values[left_end..right_end] {
                if keep(v) {
                    kept_right += 1;
                }
            }

            // 左块中需要后移的元素个数 = 左块长度 - 左块中 true 的个数
            let moved = (left_end - i) - kept_left;
            if moved > 0 && kept_right > 0 {
                let start = i + kept_left;
                let end = left_end + kept_right;
                // 区间长度 = moved + kept_right，故 moved <= 长度，rotate_left 不会 panic
                values[start..end].rotate_left(moved);
            }

            i = i.saturating_add(step);
        }
        block = step;
    }
}
