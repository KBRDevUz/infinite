# INFINITE

## 现有系统

- 静态检查、检查算术、显式泛型、值语义及 move-flow。
- 有限 AST、栈 VM、优化 IR、Rust AOT 和小型 .infapp 包。
- 科学标准库、本地软件包、锁文件和 SHA-256 固定 HTTPS 目录。
- 本地网页资源、类型化后端、调试器、VS Code、可选 LSP 和显式主机能力。

### v0.1.0-alpha.2

- 通过检查值 ABI 实现所有具体类型的主机原生 AOT，运行时无需 Rust 编译器。
- 独立标量 ELF64、PE32+ 和 Apple Silicon Mach-O 机器码；保留 VM 与 Rust AOT。
- Win32、GTK3 和 AppKit 原生窗体，事务化类型事件及宽度自适应，无需 Python/HTTP。
- 可直接运行的安装器、单一文档语言、用户同意才安装离线 VSIX 和受管卸载。
- 持久独立进程 shell、IR 检查、AST/VM/native 输出核对及本地脱敏崩溃诊断。
- 哈希固定离线缓存和新增八个库（共 20 个）；卸载保留状态。

[New — 新功能](NEW.md) · [文档](GUIDE.md)
