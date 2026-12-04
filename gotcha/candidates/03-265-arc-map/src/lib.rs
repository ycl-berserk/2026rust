use std::sync::Arc;

pub fn map_arc<T, U>(value: Arc<T>, f: impl FnOnce(&T) -> U) -> Arc<U> {
    Arc::map(value, f)
}
