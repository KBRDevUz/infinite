# INFINITE

## New — 新功能 — v0.1.0-alpha.2.1.1

- 从已验证的项目快照构建：inf build-project demo -o demo-build --profile release --backend native；inf verify-build demo-build 验证产物。可显式选择 debug 和 direct/Rust 后端。
- 新增八个 INFINITE 源码库：buildx、validatex、algox、timex、budgetx、geometryx、layoutx 和 logx，共 28 个。
- 通过 --dir PATH 选择安装目录。Windows 默认采用用户 Programs 目录，并识别受管理的旧 C:\infinite 安装。
- 八个独立编辑器发行版：VS Code、Cursor、VSCodium、Sublime Text、Vim、Neovim、Emacs 和 Notepad++。安装器只下载获准且固定哈希的包；前三者通过 VSIX CLI，其余手动启用。
- 使用 inf update check、inf update download EXISTING-DIRECTORY 和 inf menu。下载经过验证但不自动执行；交互终端显示彩色盲文动画。
- 原生布局验证边界和重叠；Linux 仍需要 GTK3 和显示器。Linux 命名空间增强限制，但不是经审计的生产沙箱。尚未签名，完整 unboxed 优化和 alpha.1 兼容性不保证。

[现有系统](SYSTEMS.md) · [版本历史](https://github.com/KBRDevUz/infinite/releases)
