use std::cell::RefCell;
use std::rc::Rc;

pub struct Node {
    pub value: i32,
    pub children: Vec<Rc<RefCell<Node>>>,
}

pub fn increment_tree(root: &Rc<RefCell<Node>>) {
    let children = {
        let mut node = root.borrow_mut();
        node.value += 1;
        node.children.clone()
    };
    for child in children {
        increment_tree(&child);
    }
}
