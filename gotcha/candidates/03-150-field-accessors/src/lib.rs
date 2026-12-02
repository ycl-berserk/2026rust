#[macro_export]
macro_rules! field_accessors {
    ($record:ty; $($field:tt),+ $(,)?) => {{
        let read: for<'a> fn(&'a $record) -> &'a _ = |record| &record$(.$field)+;
        let write: for<'a> fn(&'a mut $record) -> &'a mut _ =
            |record| &mut record$(.$field)+;
        (read, write)
    }};
}
