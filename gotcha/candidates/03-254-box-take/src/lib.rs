pub fn take<T>(boxed: Box<T>) -> (T, Box<std::mem::MaybeUninit<T>>) {
    Box::take(boxed)
}
