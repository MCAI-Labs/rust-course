# RS-001 · 让第一行 Rust 程序算出一帧有多大

屏幕上一行 64 个点，一共 8 行。把它写成 Rust 表达式，先算 `64 * 8`，得到的是像素数。RGB565 用 5、6、5 位分别存红、绿、蓝，合计 16 位，也就是每个像素 2 字节。

所以整帧需要 1024 字节。这里假设各行紧密排列，未计入对齐填充。

## 运行

在[仓库根目录](../../README.md)执行，首次使用请先按首页说明准备工具链。

```sh
cargo run --locked -p rs-001
cargo test --locked --workspace
```

预期输出

```text
64 x 8 RGB565 = 1024 bytes
```

## 对照源码

打开 [src/main.rs](src/main.rs)。`let` 给宽和高起名字，`frame_bytes` 接收两个无符号整数。试着只改宽度再运行一次，观察输出中哪个数字随之变化。

为什么不直接写 `width * height * 2`？如果结果超出 `u32` 能表示的范围，`checked_mul` 会返回 `None`。第一个问号让函数在第一次乘法溢出时提前返回。最后用 `match` 分开处理正常值和溢出。

**练习**　把宽度改成 65，先在纸上算出结果，再看[练习](../../exercises/rs-001.md)和[参考答案](../../solutions/rs-001.md)。

**接着做**　如果只给你 64 字节的暂存区呢？到 [ER-001](https://github.com/MCAI-Labs/embedded-rust/tree/main/09-graphics/er-001-screen-refresh) 看分批写入。
