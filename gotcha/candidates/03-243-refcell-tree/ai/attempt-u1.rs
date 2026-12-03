use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

pub struct Node {
    pub value: i32,
    pub children: Vec<Rc<RefCell<Node>>>,
}

pub fn increment_tree(root: &Rc<RefCell<Node>>) {
    // Traversal uses an explicit work stack (the recursion made iterative) so that
    // arbitrarily deep trees cannot overflow the call stack. No RefCell borrow is
    // ever held while another node is visited, so shared nodes and cycles neither
    // panic nor deadlock.
    let mut visited: HashSet<usize> = HashSet::new();
    let mut stack: Vec<Rc<RefCell<Node>>> = vec![Rc::clone(root)];

    while let Some(node) = stack.pop() {
        let key = Rc::as_ptr(&node) as usize;
        if !visited.insert(key) {
            continue;
        }

        let children = match node.try_borrow_mut() {
            Ok(mut borrowed) => {
                borrowed.value = borrowed.value.wrapping_add(1);
                borrowed.children.clone()
            }
            Err(_) => match node.try_borrow() {
                Ok(borrowed) => borrowed.children.clone(),
                Err(_) => continue,
            },
        };

        stack.extend(children);
    }
}
