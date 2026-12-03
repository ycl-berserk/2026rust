use std::rc::Rc;

pub fn map_rc<T, U>(value: Rc<T>, f: impl FnOnce(&T) -> U) -> Rc<U> {
    Rc::map(value, f)
}
