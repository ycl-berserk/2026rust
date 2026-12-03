use std::cell::RefCell;
use std::rc::Rc;
use task::{increment_tree, Node};

fn node(value: i32, children: Vec<Rc<RefCell<Node>>>) -> Rc<RefCell<Node>> {
    Rc::new(RefCell::new(Node { value, children }))
}

#[test]
fn increments_nested_tree() {
    let grandchild = node(3, vec![]);
    let child = node(2, vec![grandchild.clone()]);
    let root = node(1, vec![child.clone()]);

    increment_tree(&root);

    assert_eq!(root.borrow().value, 2);
    assert_eq!(child.borrow().value, 3);
    assert_eq!(grandchild.borrow().value, 4);
}

#[test]
fn increments_deep_chain() {
    let mut current = node(0, vec![]);
    let head = current.clone();
    for _ in 0..64 {
        current = node(0, vec![current]);
    }
    increment_tree(&current);
    assert_eq!(head.borrow().value, 1);
    assert_eq!(current.borrow().value, 1);
}

#[test]
fn increments_siblings() {
    let a = node(10, vec![]);
    let b = node(20, vec![]);
    let c = node(30, vec![]);
    let root = node(0, vec![a.clone(), b.clone(), c.clone()]);

    increment_tree(&root);

    assert_eq!(root.borrow().value, 1);
    assert_eq!(a.borrow().value, 11);
    assert_eq!(b.borrow().value, 21);
    assert_eq!(c.borrow().value, 31);
}
