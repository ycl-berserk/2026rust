# 03-301：四种锁状态查询

## 考点

`TryLockError` 契约被拆成四个函数：排他 bool、共享 bool、`Option<bool>`、`(bool, u64)`。

## 基线实测（16k）

3 次 **3/3 翻车**，全部 `COMPILE_ERROR`：

- 四个函数统一写成 `if file.try_lock()? { ... }`，
  把 `Result<(), TryLockError>` 当成 `Result<bool, _>`。

## 正解

四个函数都用 `match` 分别处理 `Ok(())`（解锁后返回）、`WouldBlock`、`Error(e)`。

## 隐藏测试怎么抓

双句柄交叉验证四个函数在“空闲 / 另一句柄持排他锁 / 解锁后”三种状态下的返回值。
