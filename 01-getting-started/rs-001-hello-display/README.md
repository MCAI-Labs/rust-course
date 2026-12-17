# RS-001 · 让第一行 Rust 程序算出一帧有多大

皮哥 · 沐宸AI · Rust 100 讲 / 入门

**摘要**　64 × 8 个 RGB565 像素紧密排列时占 1024 字节。用 Rust 的 `checked_mul` 和 `Option` 算一帧有多大，顺便学会区分「结果为零」和「结果装不下」。

**English summary**　A tightly packed 64 × 8 RGB565 frame takes 1,024 bytes. Use Rust’s checked multiplication to tell a valid zero-byte result from a size that exceeds the range of a 32-bit unsigned integer.

## 01 · 512 字节够放一帧吗？

你手里有一块 512 字节的缓冲区。屏幕宽 64 个点、高 8 行，乘起来正好是 512。能装下吗？

先把单位写在每个数字旁边。64 × 8 得到 **512 个像素**。RGB565 用 5 位红、6 位绿、5 位蓝，每个像素占 16 位，也就是 2 字节。512 字节只能放 256 个像素，刚好 4 行。

这一课做两件事。先用程序算出整帧的字节数，再让程序遇到超大尺寸时明确报告失败。

## 02 · 跟着三行 Rust 读返回值

```rust
fn frame_bytes(width: u32, height: u32) -> Option<u32> {
    width.checked_mul(height)?.checked_mul(2)
}
```

| 在哪里读 | 要看什么 |
| --- | --- |
| [尺寸计算，第 1–3 行](https://github.com/MCAI-Labs/rust-course/blob/d6f931089a98708508df79c4b881e1704829c0f3/01-getting-started/rs-001-hello-display/src/main.rs#L1-L3) | `u32` 只能容纳 0 到 4,294,967,295。先算像素数，再乘每像素字节数。 |
| [入口，第 5–12 行](https://github.com/MCAI-Labs/rust-course/blob/d6f931089a98708508df79c4b881e1704829c0f3/01-getting-started/rs-001-hello-display/src/main.rs#L5-L12) | `let` 给尺寸命名，`match` 分别处理 `Some(n)` 和 `None`。 |
| [本课程序与测试](src/main.rs) | 搜索 `width_and_last_representable_frame`，比较刚好能表示和刚好溢出的两个相邻宽度。 |

第一次乘法成功，`?` 就取出像素数，交给第二次乘法。第一次溢出，函数直接返回 `None`。第二次的结果已经是 `Option<u32>`，可以直接返回。试着把 0 和 8 代进去，两个乘法都成功，所以得到 `Some(0)`。

## 03 · 跑一次，再多加一列

在装有 Git、Rust 和 Cargo 的电脑上操作。本次用 macOS、Rust 1.100.1 验证。首次使用可能要下载工具链。选一个没有同名子目录的位置，已有仓库可直接从[仓库根目录](../../README.md)运行最后两行。

```sh
git clone --depth 1 https://github.com/MCAI-Labs/rust-course.git
cd rust-course
cargo run --locked -p rs-001
cargo test --locked --workspace
```

程序会打印一行。

```text
64 x 8 RGB565 = 1024 bytes
```

先别改代码。多一列意味着每行多一个像素，8 行一共多 16 字节。打开 [src/main.rs](src/main.rs)，只把 `let width = 64;` 改成 `let width = 65;`，保存后再跑同一条 `cargo run` 命令。做完练习把这一行改回原值。

## 04 · 核对数字和失败分支

本机原版 **3 项测试全部通过**。在单独副本中把宽度改为 65，编译运行得到 `65 x 8 RGB565 = 1040 bytes`。

| 输入（宽 × 高） | 预期 | 实测 | 依据 |
| --- | --- | --- | --- |
| 64 × 8 | 1024 字节 | `Some(1024)` | `counts_bytes_instead_of_pixels` |
| 0 × 8 | 空画面 | `Some(0)` | 同上 |
| 65 × 8 | 1040 字节 | `Some(1040)` | `width_and_last_representable_frame` |
| 2,147,483,647 × 1 | 最大可表示的 RGB565 字节数 | `Some(4294967294)` | 同上 |
| 2,147,483,648 × 1 | 乘 2 溢出 | `None` | 同上 |
| `u32::MAX` × 2 | 像素数溢出 | `None` | `detects_overflow_in_both_steps` |

函数只做整数运算。即便算出 4,294,967,294，也没有分配这么多内存。

## FAQ · 常见问题

### 为什么不能直接乘两次？

合法输入可以直接算出结果，但调用方还需要判断超大输入是否溢出。[checked_mul](https://doc.rust-lang.org/std/primitive.u32.html#method.checked_mul) 把失败写进返回值，调用方可以用 `match` 明确处理。

### 宽度为零算成功，设备就支持吗？

这里只计算字节数。设备是否接受零宽区域，要看驱动对尺寸的约束。

### 真机申请 1024 字节一定够吗？

只有行紧密排列、单帧、无额外开销时才够。若驱动规定每行占用固定步长，要按步长乘高度计算。双缓冲还要计入第二帧。

### 为什么修改宽度后测试仍通过？

测试直接调用 `frame_bytes`，输入由断言指定。改动 `main` 的演示值后，用 `cargo run` 看输出，用 `cargo test` 验证函数。

### Cargo 提示找不到 Cargo.toml 怎么办？

进入克隆出来的 `rust-course` 根目录，确认能看到 `Cargo.toml` 和 `Cargo.lock`，再运行命令。

## 练习与参考解法

如果 65 × 8 的画面换成每像素 3 字节的 RGB888，多占多少字节？试着完成[参数化练习](../../exercises/rs-001.md)。

<details>
<summary>查看参考解法</summary>

按公式推算，65 × 8 × 3 = 1560 字节，比 RGB565 多 520 字节。现有示例固定乘 2。要支持 RGB888，可增加每像素字节数参数，继续用受检乘法。见[参考答案](../../solutions/rs-001.md)。

</details>

## 下一步

整帧占 1024 字节，如果只剩 64 字节暂存空间，怎样把图画完？接着读 [ER-001 · 智慧屏省下 48 字节，要多写几次？](https://github.com/MCAI-Labs/embedded-rust/tree/main/09-graphics/er-001-screen-refresh)。

[Rust 课堂](../../README.md) · [学习导航](https://github.com/MCAI-Labs/roadmap) · [通用课程模板](https://github.com/MCAI-Labs/roadmap/blob/main/templates/lesson.md)

沐宸AI · 皮哥及贡献者。原创教程采用 CC BY 4.0，原创代码采用 MIT，第三方源码沿用上游许可。详见[许可说明](../../LICENSE)。
