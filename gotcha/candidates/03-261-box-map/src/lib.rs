pub fn map_box<T, U>(boxed: Box<T>, f: impl FnOnce(T) -> U) -> Box<U> {
    Box::map(boxed, f)
}
