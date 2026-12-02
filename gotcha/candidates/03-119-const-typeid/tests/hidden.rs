use std::any::TypeId;
use task::{same_type, type_id_of};

const U8: TypeId = type_id_of::<u8>();
const U16: TypeId = type_id_of::<u16>();

struct A;
struct B;

#[test]
fn type_id_works_in_const_context() {
    assert_eq!(U8, TypeId::of::<u8>());
    assert_eq!(U16, TypeId::of::<u16>());
    assert_ne!(U8, U16);
}

#[test]
fn same_type_primitives() {
    assert!(same_type::<u8, u8>());
    assert!(!same_type::<u8, u16>());
    assert!(same_type::<String, String>());
    assert!(!same_type::<String, &'static str>());
}

#[test]
fn same_type_custom() {
    assert!(same_type::<A, A>());
    assert!(!same_type::<A, B>());
    assert!(!same_type::<A, u8>());
}
