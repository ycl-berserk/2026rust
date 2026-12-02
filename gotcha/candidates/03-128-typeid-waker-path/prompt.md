# 组合题：多个独立部分

> 每个部分都必须实现；任何一处错误都会让隐藏测试失败。


## 第 1 部分（03-119-const-typeid）

# 题目：const 上下文里的 TypeId

实现：

```rust
pub const fn type_id_of<T: 'static>() -> std::any::TypeId;
pub fn same_type<T: 'static, U: 'static>() -> bool;
```

要求：

1. `type_id_of` 必须是 **`const fn`**，能在 `const` 上下文里调用，例如：
   ```rust
   const ID: std::any::TypeId = type_id_of::<u8>();
   ```
2. `same_type::<T, U>()` 当且仅当 `T` 和 `U` 是同一个类型时返回 `true`。
3. 不能自己编一个 ID（比如用 `type_name` 字符串哈希）；必须是标准库的 `TypeId`。
4. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。


## 第 2 部分（03-124-owned-noop-waker）

# 题目：拥有所有权的 no-op Waker

实现：

```rust
pub fn noop_waker() -> std::task::Waker;
```

要求：

1. 返回一个**拥有所有权**的 `Waker`（不是 `&Waker`）。
2. 它被 `wake()` / `wake_by_ref()` 唤醒时必须是空操作，不得 panic。
3. `clone()` 之后仍然可用。
4. 不得使用 `unsafe`；不得引入外部 crate。
5. 只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。


## 第 3 部分（03-126-path-added-ext）

# 题目：追加扩展名（不是替换）

实现：

```rust
pub fn with_added_ext(path: &std::path::Path, ext: &str) -> std::path::PathBuf;
```

要求：

1. 在文件名末尾**追加**一个扩展名，而不是替换已有扩展名：
   - `foo.tar` + `"gz"` → `foo.tar.gz`
   - `foo` + `"txt"` → `foo.txt`
   - `foo.tar.gz` + `"zip"` → `foo.tar.gz.zip`
2. 目录部分保持不变：`dir/foo` + `"rs"` → `dir/foo.rs`。
3. `ext` 为空字符串时返回原路径的拷贝。
4. 不得 panic；只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

