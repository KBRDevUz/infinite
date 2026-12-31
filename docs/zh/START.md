# INFINITE — 快速开始

INFINITE 是基于 Rust 的实验性编程语言和工具链，面向学习、科学计算、本地工具和小型应用。提供静态检查、多种执行引擎和科学标准库。Alpha 版本可能变更行为，仅运行可信的本地代码。 源文件扩展名的不兼容变更：.infy 为主要扩展名，.infinite 完全等效，拒绝 .inf。请重命名文件并更新 inf.toml 的 entry。已发布的 Alpha 2.1.1 仍使用旧格式。

从同一发行版下载安装器和 SHA-256 文件，运行前核对实际哈希。Windows x64 安装到 %LOCALAPPDATA%\Programs\INFINITE，使用 infinite.cmd 与 uninstall.exe；Linux x64、macOS Apple Silicon 使用 ~/.local/share/infinite、infinite.sh 与 uninstall。Unix 可能需要 chmod +x。关闭运行中的 INFINITE，启动新版安装器并确认替换受管文件。静默升级：--yes --upgrade --lang zh --no-editor。若更新中断，请关闭其他安装进程并执行 --yes --recover --lang zh。不会覆盖非受管文件。选择一种文档语言，VS Code、VSCodium、Cursor 的 VSIX 仅在同意后安装。静默安装：--yes --lang zh --no-editor。Linux 原生界面需要 GTK3 和显示环境。安装器未签名，macOS 未公证，请遵守系统信任策略。 Alpha.2.1.1 内含十语完整手册及日语入门指南。卸载保留所选语言；扩展更新需独立同意。examples/ 命令从仓库或安装根目录运行；个人项目请在其外创建。 通过 --dir PATH 选择安装目录。Windows 默认采用用户 Programs 目录，并识别受管理的旧 C:\infinite 安装。 八个独立编辑器发行版：VS Code、Cursor、VSCodium、Sublime Text、Vim、Neovim、Emacs 和 Notepad++。安装器只下载获准且固定哈希的包；前三者通过 VSIX CLI，其余手动启用。 Alpha.2.1.3：setup 和 uninstall 默认打开原生 INFINITE UI，而非浏览器。--gui --web-gui 为兼容模式；Linux 需要 GTK3 和桌面。 安装和卸载在同一原生窗口中完成语言、路径、确认、进度和结果；进度反映已完成阶段，关闭不会中断受管事务。

| OS | 下载 | 校验和 |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-macos-arm64.command.sha256) |

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

inf shell 在子命令失败后保持控制台；pwd、cd、exit。doctor 检查工具，inspect 显示 IR 变换，verify 比较 AST/raw/optimized 和可选 native 输出。debug 提供断点和单步；Python LSP 可选，VSIX 未发布到 Marketplace。状态目录：Windows %LOCALAPPDATA%\INFINITE-data；Linux $XDG_STATE_HOME/infinite 或 ~/.local/state/infinite；macOS ~/Library/Application Support/INFINITE。缓存 online/offline/refresh/off 使用精确哈希，目标 64 MiB/256 对象，不缓存可执行文件。本地报告隐藏 panic 内容；Windows minidump 仅显式选择，可能含隐私。无遥测，卸载保留状态。 全新 INFINITE 文件和扩展图标、语法高亮、可选深浅主题及代码片段。 定义跳转、作用域感知词法补全、悬停、签名提示、文档符号、项目检查和显式编译命令。 八个独立编辑器发行版：VS Code、Cursor、VSCodium、Sublime Text、Vim、Neovim、Emacs 和 Notepad++。安装器只下载获准且固定哈希的包；前三者通过 VSIX CLI，其余手动启用。 使用 inf update check、inf update download EXISTING-DIRECTORY 和 inf menu。下载经过验证但不自动执行；交互终端显示彩色盲文动画。 本地化键盘搜索可查找门户页面、UI 分类和 28 个库；VSIX 增加桌面构建命令，支持的编辑器增加 IR 工具。

[文档](GUIDE.md) · [New — 新功能](NEW.md) · [现有系统](SYSTEMS.md)
