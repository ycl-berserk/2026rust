pub fn non_null_ref<T>(value: &T) -> std::ptr::NonNull<T> {
    std::ptr::NonNull::from(value)
}
