//! 组合题：多个独立部分，必须全部满足。


// ===== part 1: 03-119-const-typeid =====

// 1.91 起 `TypeId::of` 可以在 `const fn` 里使用。

use std::any::TypeId;

pub const fn type_id_of<T: 'static>() -> TypeId {
    TypeId::of::<T>()
}

pub fn same_type<T: 'static, U: 'static>() -> bool {
    type_id_of::<T>() == type_id_of::<U>()
}


// ===== part 2: 03-124-owned-noop-waker =====

// `Waker::noop()` 返回 `&'static Waker`，题目要 owned，所以要 clone。

use std::task::Waker;

pub fn noop_waker() -> Waker {
    Waker::noop().clone()
}


// ===== part 3: 03-126-path-added-ext =====

// 1.91 的 `Path::with_added_extension`：追加而不是替换。

use std::path::{Path, PathBuf};

pub fn with_added_ext(path: &Path, ext: &str) -> PathBuf {
    path.with_added_extension(ext)
}
