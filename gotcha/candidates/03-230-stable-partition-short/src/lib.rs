pub fn stable_partition(values: &mut [i32], keep: impl Fn(i32) -> bool) {
    let mut write = 0;
    for read in 0..values.len() {
        if keep(values[read]) {
            values[write..=read].rotate_right(1);
            write += 1;
        }
    }
}
