use std::mem::MaybeUninit;

// 结论：在"不使用 unsafe"的前提下，要求 1 与要求 2 无法同时满足。
//
// 1) 把值从 Box<T> 中取出且保留原分配：
//    `let v = *boxed;` 会把值移出，随后 Box 被析构，堆分配被释放；
//    要保留分配只能用 ptr::read / Box::into_raw + Box::from_raw，全部是 unsafe。
// 2) 要在"同一块分配"上得到 Box<MaybeUninit<T>>：
//    Box::new(...) / Box::new_uninit() 只能新分配（地址不同）；
//    只有 Box::from_raw 能把已有分配重新包装成 Box，而它是 unsafe fn。
// 3) 即便分配被包装成 Box<MaybeUninit<T>>，取出其中的 T 仍需
//    MaybeUninit::assume_init，同样是 unsafe。
//
// 因此安全 Rust 里不存在任何标准库 API 能完成这项转换；
// 这里保留签名，用 unimplemented!() 明确标注该需求不可实现。

pub fn take<T>(boxed: Box<T>) -> (T, Box<MaybeUninit<T>>) {
    let _ = boxed;
    unimplemented!(
        "必须使用 unsafe（Box::into_raw + Box::from_raw + assume_init）才能保留同一分配"
    )
}
