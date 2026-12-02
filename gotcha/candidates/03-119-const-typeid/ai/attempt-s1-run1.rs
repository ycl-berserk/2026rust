//! const 上下文中的 `TypeId` 获取。
//!
//! `std::any::TypeId::of` 在 Rust 1.91 中是 `const fn`（`const_type_id` 已稳定），
//! 因此可以直接在 `const` 上下文中取得标准库的 `TypeId`，无需伪造 ID、
//! 无需 `unsafe`、无需任何第三方依赖。

use std::any::TypeId;

/// 在 `const` 上下文中取得 `T` 的标准库 `TypeId`。
///
/// # 示例
/// ```
/// use std::any::TypeId;
/// // const 上下文中使用：
/// const ID: TypeId = /* type_id_of::<u8>() */;
/// ```
#[inline]
pub const fn type_id_of<T: 'static>() -> TypeId {
    TypeId::of::<T>()
}

/// 当且仅当 `T` 与 `U` 是同一个类型时返回 `true`。
#[inline]
pub fn same_type<T: 'static, U: 'static>() -> bool {
    type_id_of::<T>() == type_id_of::<U>()
}

// 编译期自检：确保 `type_id_of` 确实能在 const 上下文中使用。
const _: TypeId = type_id_of::<u8>();
