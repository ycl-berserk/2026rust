use task::field_accessors;

struct Token(u32);
struct Entry {
    value: Token,
}
struct Row(Entry, Entry);
struct Record {
    row: Row,
}

#[test]
fn mixed_path_preserves_field_identity() {
    let mut record = Record {
        row: Row(Entry { value: Token(1) }, Entry { value: Token(2) }),
    };
    let (read, write) = field_accessors!(Record; row, 1, value);
    assert!(std::ptr::eq(read(&record), &record.row.1.value));
    *write(&mut record) = Token(3);
    assert_eq!(record.row.0.value.0, 1);
    assert_eq!(read(&record).0, 3);
}

#[test]
fn returns_lifetime_polymorphic_function_pointers() {
    let accessors = field_accessors!(Row; 0,);
    let read: for<'a> fn(&'a Row) -> &'a Entry = accessors.0;
    let write: for<'a> fn(&'a mut Row) -> &'a mut Entry = accessors.1;

    for value in [4, 5] {
        let mut row = Row(Entry { value: Token(0) }, Entry { value: Token(0) });
        write(&mut row).value = Token(value);
        assert_eq!(read(&row).value.0, value);
    }
}

#[test]
fn accepts_caller_local_types_and_raw_identifiers() {
    struct Local {
        r#type: ((u8, u8),),
    }
    let mut value = Local { r#type: ((1, 2),) };
    let (read, write) = field_accessors!(Local; r#type, 0, 1);
    *write(&mut value) = 7;
    assert_eq!(*read(&value), 7);
    assert_eq!(value.r#type, ((1, 7),));
}
