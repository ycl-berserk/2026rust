use std::ptr::NonNull;

pub fn non_null_ref<T>(value: &T) -> NonNull<T> {
    NonNull::from_ref(value)
}
