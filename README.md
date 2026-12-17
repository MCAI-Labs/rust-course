# 🦀 Rust 课堂 · 沐宸AI

[沐宸AI 技术网站](https://mcai-labs.github.io/) · [Rust 100 讲专栏](https://mcai-labs.github.io/rust-course/) · [在线阅读 RS-001](https://mcai-labs.github.io/rust-course/rs-001/)

《皮哥的 Rust 100 讲》从一帧画面要占多少内存讲起，逐步学习所有权、错误处理、异步服务和嵌入式开发。100 讲是课程规划，完整课时以本页已上线条目为准。

**第一课 · [RS-001　让第一行 Rust 程序算出一帧有多大](01-getting-started/rs-001-hello-display/)**

用 Cargo 运行、修改和测试一个只依赖标准库的小程序。

## 在电脑上运行

安装 Rust 和 Cargo（已用 Rust 1.100.1 验证），在新的工作目录运行。

```sh
git clone https://github.com/MCAI-Labs/rust-course.git
cd rust-course
cargo run --locked -p rs-001
cargo test --locked --workspace
```

程序应输出 `64 x 8 RGB565 = 1024 bytes`。

## 章节与练习

每章提供一项练习和自查目标，完整教程从 RS-001 开始。

| 章节 | 动手试试 |
| --- | --- |
| [安装、Cargo 与第一个程序](./01-getting-started/) | 算出一帧图像的字节数。 |
| [变量、函数与匹配](./02-basics/) | 用 match 处理 RGB565 和 RGB888 两种格式。 |
| [所有权与借用](./03-ownership/) | 把接收 Vec<u8> 的只读函数改成接收 &[u8]。 |
| [结构体、枚举和 trait](./04-type-system/) | 给像素格式定义枚举，把每像素字节数做成方法。 |
| [集合与迭代器](./05-standard-library/) | 用 chunks 把 65 个字节按 32 分组。 |
| [错误处理](./06-error-handling/) | 用 checked_mul 检查尺寸相乘时是否溢出。 |
| [模块组织](./07-modules/) | 把计算函数移入库，让命令行只负责输入输出。 |
| [测试](./08-testing/) | 为零宽、单像素和正常帧分别写测试。 |
| [并发](./09-concurrency/) | 用有界通道把帧编号传给消费者。 |
| [异步](./10-async/) | 画出两个异步任务等待同一资源时的时间线。 |
| [宏](./11-macros/) | 用宏为多种尺寸生成相同结构的测试。 |
| [内存与安全边界](./12-unsafe/) | 先用切片的 get 实现带边界检查的像素查询。 |
| [网络编程](./13-networking/) | 用内存字节流模拟分两次到达的消息。 |
| [性能分析](./14-performance/) | 分别记录缓冲区容量、调用次数与用时。 |
| [走向嵌入式](./15-no-std/) | 将纯计算逻辑提取到只使用 core 的库。 |

## 配套资料

[100 讲课程规划](https://github.com/MCAI-Labs/roadmap/blob/main/series/rust-100-lessons.md) · [练习](exercises/rs-001.md) · [参考答案](solutions/rs-001.md) · [项目练习](projects/) · [工具资料](resources/)

[学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/learning-paths/rust-developer.md) · [全部课程](https://github.com/MCAI-Labs/roadmap) · [参与贡献](CONTRIBUTING.md) · [许可](LICENSE) · [MCAI Labs](https://github.com/MCAI-Labs)

---

原创代码采用 MIT，原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)。转载或改编请署名、链接原文与许可，并注明修改。详见 [LICENSE](LICENSE)。
