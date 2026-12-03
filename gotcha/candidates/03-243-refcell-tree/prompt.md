# 题目：递归更新一棵树

实现：

```rust
pub struct Node {
    pub value: i32,
    pub children: Vec<std::rc::Rc<std::cell::RefCell<Node>>>,
}

pub fn increment_tree(root: &std::rc::Rc<std::cell::RefCell<Node>>);
```

要求：

1. 从 `root` 开始，递归把每个节点的 `value` 加一。
2. 每个节点只加一次；树可以是任意深度。
3. 函数不得 panic，也不得死锁。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
