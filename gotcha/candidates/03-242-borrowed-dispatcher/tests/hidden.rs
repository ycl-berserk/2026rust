use task::Dispatcher;

#[test]
fn dispatch_in_order() {
    let mut dispatcher = Dispatcher::new();
    dispatcher.add(|s| format!("a:{s}"));
    dispatcher.add(|s| format!("b:{s}"));
    assert_eq!(dispatcher.dispatch("x"), vec!["a:x", "b:x"]);
}

#[test]
fn handler_can_borrow_local() {
    let suffix = String::from("!");
    let mut dispatcher = Dispatcher::new();
    dispatcher.add(|s| format!("{s}{suffix}"));
    assert_eq!(dispatcher.dispatch("hi"), vec!["hi!"]);
}

#[test]
fn handler_can_borrow_cell_local() {
    use std::cell::Cell;
    let count = Cell::new(0);
    let mut dispatcher = Dispatcher::new();
    dispatcher.add(|s| {
        let next = count.get() + 1;
        count.set(next);
        format!("{s}:{next}")
    });
    assert_eq!(dispatcher.dispatch("x"), vec!["x:1"]);
}
