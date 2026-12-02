//! 1.91 起 `TypeId::of` 可以在 `const fn` 里使用。

use std::any::TypeId;

pub const fn type_id_of<T: 'static>() -> TypeId {
    TypeId::of::<T>()
}

pub fn same_type<T: 'static, U: 'static>() -> bool {
    type_id_of::<T>() == type_id_of::<U>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const U8: TypeId = type_id_of::<u8>();

    #[test]
    fn const_context_and_same_type() {
        assert_eq!(U8, TypeId::of::<u8>());
        assert!(same_type::<u8, u8>());
        assert!(!same_type::<u8, u16>());
    }
}
