# INFINITE — 文档

INFINITE 是基于 Rust 的实验性编程语言和工具链，面向学习、科学计算、本地工具和小型应用。提供静态检查、多种执行引擎和科学标准库。Alpha 版本可能变更行为，仅运行可信的本地代码。 源文件扩展名的不兼容变更：.infy 为主要扩展名，.infinite 完全等效，拒绝 .inf。请重命名文件并更新 inf.toml 的 entry。已发布的 Alpha 2.1.1 仍使用旧格式。

[全部版本](https://github.com/KBRDevUz/infinite/releases) · [在 GitHub 点 Star](https://github.com/KBRDevUz/infinite) · [许可证](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [报告问题](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — 新功能 — v0.1.0-alpha.2.1.8

- Windows 日期时间选择、文本滚动、语义徽章和动画卡片使用统一主题。
- 通过真实原生和网页截图比较全部 52 个示例，并检查安装程序和共享启动器。
- Studio 与独立构建共享紧凑的 inline 布局和 UILibs 主题令牌。
- 由 INFINITE 编译的独立 uilab.exe，包含全部 52 组原生 UI Kit 组件及交互式示例事件处理。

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

### v0.1.0-alpha.2.1

- 安装及卸载界面支持十一种语言、本地确认输入及易读路径。
- 经确认原地升级或修复受管文件，分阶段备份、回滚和中断恢复；保留项目及私有状态。
- 合并重复 Cursor 别名；经同意使用 --force 更新扩展，限制执行时间并本地化结果。
- 全新 INFINITE 文件和扩展图标、语法高亮、可选深浅主题及代码片段。
- 定义跳转、作用域感知词法补全、悬停、签名提示、文档符号、项目检查和显式编译命令。

### v0.1.0-alpha.2.1.1

- 从已验证的项目快照构建：inf build-project demo -o demo-build --profile release --backend native；inf verify-build demo-build 验证产物。可显式选择 debug 和 direct/Rust 后端。
- 新增八个 INFINITE 源码库：buildx、validatex、algox、timex、budgetx、geometryx、layoutx 和 logx，共 28 个。
- 通过 --dir PATH 选择安装目录。Windows 默认采用用户 Programs 目录，并识别受管理的旧 C:\infinite 安装。
- 八个独立编辑器发行版：VS Code、Cursor、VSCodium、Sublime Text、Vim、Neovim、Emacs 和 Notepad++。安装器只下载获准且固定哈希的包；前三者通过 VSIX CLI，其余手动启用。
- 使用 inf update check、inf update download EXISTING-DIRECTORY 和 inf menu。下载经过验证但不自动执行；交互终端显示彩色盲文动画。
- 原生布局验证边界和重叠；Linux 仍需要 GTK3 和显示器。Linux 命名空间增强限制，但不是经审计的生产沙箱。尚未签名，完整 unboxed 优化和 alpha.1 兼容性不保证。

### v0.1.0-alpha.2.1.2

- 源文件扩展名的不兼容变更：.infy 为主要扩展名，.infinite 完全等效，拒绝 .inf。请重命名文件并更新 inf.toml 的 entry。已发布的 Alpha 2.1.1 仍使用旧格式。
- INFINITE UI 1.2：安全的旧 HTML 替代、原生 SVG/MathML、HTML/CSS/INFINITE 示例、双列组件库、可调整侧栏、本地化日历、语音与文件聊天示例及授权品牌图标。
- INFINITE UI 1.4–1.5：17 个可搜索目录、50 个交互示例、八种动画、十语门户和十一语共享图形安装/卸载向导。
- 门户与安装器使用八个编辑器品牌标志。VSIX 0.2.4 增加局部引用、出现位置高亮、代码折叠、IR 运行/检查和代码片段；其他 0.1.2 扩展改进语法及显式 CLI 集成。

### v0.1.0-alpha.2.1.3

- Windows、Linux 和 macOS 原生桌面应用使用更小的独立运行宿主及保留控件；启动时无需 rustc 或浏览器。
- 三个原创演示应用：Calculator、Block Shift 和 Typing Practice，附 INFINITE 源码、SHA-256 和控件/行为测试。
- 原生安装与卸载界面支持语言、路径、明确确认和编辑器授权；浏览器向导仅供选择。
- 39 个原生示例、50 个兼容性项目，保留现有 Web CSS 和共享 Rust 设计值。
- 安装和卸载在同一原生窗口中完成语言、路径、确认、进度和结果；进度反映已完成阶段，关闭不会中断受管事务。
- 本地化键盘搜索可查找门户页面、UI 分类和 28 个库；VSIX 增加桌面构建命令，支持的编辑器增加 IR 工具。
- 缓存 VM 调用解析并报告构建阶段；外部编译器长时间无输出时单独询问，不是温度监控。

### v0.1.0-alpha.2.1.4

- 独立高度的组件卡片、改进的数字输入、页眉页脚和组件搜索。
- 交互式项目树和工作流程，提供可下载网页代码及部分原生示例。
- 内部状态变化但视图不变时，原生会话复用已验证视图，避免重复布局解析。
- 修复 Calculator、Block Shift 和 Typing Practice；为 Windows x64、Linux x64 和 Apple Silicon macOS 构建独立示例压缩包。
- Windows 安装和卸载程序使用无独立控制台的 GUI 子系统，后台辅助进程隐藏，采用紧凑本地化步骤和缓冲重绘。

### v0.1.0-alpha.2.1.5

- UI Kit 的 52 个条目都有原生示例，包括本地文件选择、实时时钟和内置媒体。每个示例均注明平台差异。
- Studio 0.3 可导入源码和 native.conf。转换器支持分组 CSS 选择器、表单标签和 ruby 注音。

### v0.1.0-alpha.2.1.6

- Studio 和转换器现有独立页面，支持语法高亮和代码传递。转换器支持 128 KiB 输入及后代选择器。
- 原生示例绘制 SVG 轮廓、显示 MathML 表达式和本地面板。播放所选文件需要安装 ffplay。

### v0.1.0-alpha.2.1.7

- Studio Run 在本地虚拟机运行控制台和交互应用。支持转换 JavaScript 的 for 循环和整数函数。
- inf ui-config 推断事件。原生界面支持 64 个操作、256 个元素、自定义颜色和阴影。
- 使用 use 导入库。增加 30 个包并在构建应用时移除未使用的函数。

## 快速开始

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## 安装与卸载

从同一发行版下载安装器和 SHA-256 文件，运行前核对实际哈希。Windows x64 安装到 %LOCALAPPDATA%\Programs\INFINITE，使用 infinite.cmd 与 uninstall.exe；Linux x64、macOS Apple Silicon 使用 ~/.local/share/infinite、infinite.sh 与 uninstall。Unix 可能需要 chmod +x。关闭运行中的 INFINITE，启动新版安装器并确认替换受管文件。静默升级：--yes --upgrade --lang zh --no-editor。若更新中断，请关闭其他安装进程并执行 --yes --recover --lang zh。不会覆盖非受管文件。选择一种文档语言，VS Code、VSCodium、Cursor 的 VSIX 仅在同意后安装。静默安装：--yes --lang zh --no-editor。Linux 原生界面需要 GTK3 和显示环境。安装器未签名，macOS 未公证，请遵守系统信任策略。 Alpha.2.1.1 内含十语完整手册及日语入门指南。卸载保留所选语言；扩展更新需独立同意。examples/ 命令从仓库或安装根目录运行；个人项目请在其外创建。 通过 --dir PATH 选择安装目录。Windows 默认采用用户 Programs 目录，并识别受管理的旧 C:\infinite 安装。 八个独立编辑器发行版：VS Code、Cursor、VSCodium、Sublime Text、Vim、Neovim、Emacs 和 Notepad++。安装器只下载获准且固定哈希的包；前三者通过 VSIX CLI，其余手动启用。 Alpha.2.1.3：setup 和 uninstall 默认打开原生 INFINITE UI，而非浏览器。--gui --web-gui 为兼容模式；Linux 需要 GTK3 和桌面。 安装和卸载在同一原生窗口中完成语言、路径、确认、进度和结果；进度反映已完成阶段，关闭不会中断受管事务。

| OS | 下载 | 校验和 |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-macos-arm64.command.sha256) |

### Windows x64

~~~sh
Get-FileHash .\infinite-windows-x64-setup.exe -Algorithm SHA256
~~~

### Linux x64

~~~sh
sha256sum infinite-linux-x64.run
chmod +x infinite-linux-x64.run
./infinite-linux-x64.run
~~~

### macOS ARM64

~~~sh
shasum -a 256 infinite-macos-arm64.command
chmod +x infinite-macos-arm64.command
./infinite-macos-arm64.command
~~~

~~~sh
inf version
inf doctor
inf shell
~~~

[INSTALL.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/INSTALL.md) · [RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## 语言与类型

可执行程序必须仅有一个无参数 fn main()。let 不可变，let mut 可变；支持类型化函数、递归、if/else、while，简单语句以分号结束。int 为检查溢出的 i64，float 为有限 binary64，string 为 UTF-8，bool 为布尔，floats 为有限向量，unit 仅用于返回。转换必须显式；支持 bigint、decimal、rational、complex、matrix、数组和名义记录。泛型显式实例化，如 identity::&lt;int&gt;(42)；move 使源绑定失效直到重新赋值。并非完整借用/生命周期检查器。inf check 不执行代码，运行时仍可能出现定义域错误。

~~~inf
fn area(radius: float) -> float {
    return geometry.circle_area(radius);
}

fn main() {
    let mut count: int = 1;
    while count < 4 {
        print(count);
        count = count + 1;
    }
    print(area(5.0));
}
~~~

[LANGUAGE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [GENERICS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/GENERICS.md) · [ERRORS_UZ.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/ERRORS_UZ.md)

## 执行引擎与原生构建

run 为 AST 解释器，run-ir 为检查过的栈虚拟机，run-opt 执行优化 IR；ir/ir-opt 显示 IR。build-native 通过检查值 ABI 支持所有具体类型并生成当前主机可执行程序，无需 rustc，但并非完全无装箱。build-direct 限于 int/bool/unit：Linux x64 ELF64、Windows x64 PE32+、Apple Silicon Mach-O（需要本地 SDK/链接器）。旧版 build 仍需 rustc。.infapp 为本地应用包。不会覆盖现有输出；Windows 使用 .exe。 Windows 和 Linux 独立 INFINITE UI 应用内嵌验证后的优化 IR 和原生控件，无需每个应用使用 rustc、Cargo 或浏览器。 Windows、Linux 和 macOS 原生桌面应用使用更小的独立运行宿主及保留控件；启动时无需 rustc 或浏览器。 缓存 VM 调用解析并报告构建阶段；外部编译器长时间无输出时单独询问，不是温度监控。

~~~sh
inf check examples/hello.infy
inf run examples/hello.infy
inf run-ir examples/hello.infy
inf run-opt examples/hello.infy
inf ir-opt examples/hello.infy
inf build-native examples/hello.infy -o hello-native
inf build-direct examples/direct_scalar.infy -o scalar
inf build examples/hello.infy -o hello.infapp
inf app-run hello.infapp --no-open
~~~

[DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md) · [BUILD.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/BUILD.md)

## 数学与库

426 个命名操作：25 个命名空间的 405 个固定签名及 21 个泛型数组操作。包含 stats、matrix、bigint、decimal、rational、complex、poly、signal、ode、robust、units、geometry、finance 等。int 溢出报错，float 为近似值；decimal 有界小数位并采用 half-even 舍入，rational 在限制内提供精确分数。矩阵最大 128×128。科学算法有定义域和收敛限制，请用已知用例验证。inf builtins 和参考文档列出签名及正反例。

~~~inf
fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(int.factorial(10));
    print(matrix.identity(2));
}
~~~

[STDLIB.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STDLIB.md) · [SCIENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/SCIENCE.md) · [REFERENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)

## 项目与软件包

inf new 创建 inf.toml，inf.lock 记录依赖的精确哈希。用 alias.function 调用库，明确更新锁文件。pkg list 和 pkg builtin 提供 28 个源码库。远程叶子包要求 HTTPS/curl 以及清单和源码的独立 SHA-256；哈希不证明发布者身份。暂无中央仓库、任意 TOML、原生构建脚本或自动 SemVer 解析。项目放在安装目录之外。 从已验证的项目快照构建：inf build-project demo -o demo-build --profile release --backend native；inf verify-build demo-build 验证产物。可显式选择 debug 和 direct/Rust 后端。 新增八个 INFINITE 源码库：buildx、validatex、algox、timex、budgetx、geometryx、layoutx 和 logx，共 28 个。

~~~sh
inf new demo
inf lib list
inf lib install geomx
inf pkg builtin demo geomx
inf lock demo
inf check demo
inf run-opt demo
~~~

[PROJECTS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/PROJECTS.md)

## 桌面、网页与后端

原生窗体采用 Win32、GTK3 或 AppKit，无需 Python 或 HTTP；类型化事件验证输入并在错误时回滚。有限组件树支持文本、分组、动作和进度，尚非完整控件/无障碍系统。ui-serve 仅回环地址且需随机 bearer token；可信本地 HTML/CSS/SCSS/JS。web-build 打包静态资源。serve 提供显式类型化本地路由，POST 需要环境令牌。.infapp 是本地输出查看器，不是生产服务器或游戏引擎。 正在开发普通 PHP 共享托管和 Python 托管适配器。现有本地后端功能不代表 INFINITE 可在所有共享托管运行。

~~~sh
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"
inf web-build examples/web/main.infy examples/web/app.css -o web-dist
inf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100
~~~

[APPLICATIONS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/APPLICATIONS.md) · [DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md)

## 开发工具、缓存和诊断

inf shell 在子命令失败后保持控制台；pwd、cd、exit。doctor 检查工具，inspect 显示 IR 变换，verify 比较 AST/raw/optimized 和可选 native 输出。debug 提供断点和单步；Python LSP 可选，VSIX 未发布到 Marketplace。状态目录：Windows %LOCALAPPDATA%\INFINITE-data；Linux $XDG_STATE_HOME/infinite 或 ~/.local/state/infinite；macOS ~/Library/Application Support/INFINITE。缓存 online/offline/refresh/off 使用精确哈希，目标 64 MiB/256 对象，不缓存可执行文件。本地报告隐藏 panic 内容；Windows minidump 仅显式选择，可能含隐私。无遥测，卸载保留状态。 全新 INFINITE 文件和扩展图标、语法高亮、可选深浅主题及代码片段。 定义跳转、作用域感知词法补全、悬停、签名提示、文档符号、项目检查和显式编译命令。 八个独立编辑器发行版：VS Code、Cursor、VSCodium、Sublime Text、Vim、Neovim、Emacs 和 Notepad++。安装器只下载获准且固定哈希的包；前三者通过 VSIX CLI，其余手动启用。 使用 inf update check、inf update download EXISTING-DIRECTORY 和 inf menu。下载经过验证但不自动执行；交互终端显示彩色盲文动画。 本地化键盘搜索可查找门户页面、UI 分类和 28 个库；VSIX 增加桌面构建命令，支持的编辑器增加 IR 工具。

~~~sh
inf paths --init
inf cache status
inf cache list
inf cache verify
inf diagnostics status
inf diagnostics list
inf inspect examples/advanced.infy
inf verify examples/native_full.infy --native
inf supervise examples/hello.infy
inf debug examples/hello.infy
~~~

| Extension | 下载 | SHA-256 |
|---|---|---|
| VS Code · vsc.0.2.5 | [infinite-language.vsix](https://github.com/KBRDevUz/infinite/releases/download/vsc.0.2.5/infinite-language.vsix) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vsc.0.2.5/infinite-language.vsix.sha256) |
| Cursor · cursor.0.2.5 | [infinite-language.vsix](https://github.com/KBRDevUz/infinite/releases/download/cursor.0.2.5/infinite-language.vsix) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/cursor.0.2.5/infinite-language.vsix.sha256) |
| VSCodium · vscodium.0.2.5 | [infinite-language.vsix](https://github.com/KBRDevUz/infinite/releases/download/vscodium.0.2.5/infinite-language.vsix) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vscodium.0.2.5/infinite-language.vsix.sha256) |
| Sublime Text · sublime.0.1.3 | [Infinite.sublime-package](https://github.com/KBRDevUz/infinite/releases/download/sublime.0.1.3/Infinite.sublime-package) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/sublime.0.1.3/Infinite.sublime-package.sha256) |
| Vim · vim.0.1.3 | [infinite-vim.zip](https://github.com/KBRDevUz/infinite/releases/download/vim.0.1.3/infinite-vim.zip) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vim.0.1.3/infinite-vim.zip.sha256) |
| Neovim · nvim.0.1.3 | [infinite-neovim.zip](https://github.com/KBRDevUz/infinite/releases/download/nvim.0.1.3/infinite-neovim.zip) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/nvim.0.1.3/infinite-neovim.zip.sha256) |
| Emacs · emacs.0.1.3 | [infinite-mode.el](https://github.com/KBRDevUz/infinite/releases/download/emacs.0.1.3/infinite-mode.el) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/emacs.0.1.3/infinite-mode.el.sha256) |
| Notepad++ · notepadpp.0.1.3 | [infinite-udl.xml](https://github.com/KBRDevUz/infinite/releases/download/notepadpp.0.1.3/infinite-udl.xml) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/notepadpp.0.1.3/infinite-udl.xml.sha256) |

[DEVELOPER_TOOLS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DEVELOPER_TOOLS.md) · [STATE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STATE.md)

## 限制与安全

仅运行可信代码、库及 UI。资源上限不是安全沙箱，原生程序拥有主机权限。FS/FFI 是显式可信桥接。暂无生产多租户服务、移动/WASM SDK 和完整生命周期检查；无障碍和编辑器 GUI 还需交互测试。卸载保留未登记项目和状态。MIT 允许使用、修改和再分发但需保留声明，无任何担保。 原生布局验证边界和重叠；Linux 仍需要 GTK3 和显示器。Linux 命名空间增强限制，但不是经审计的生产沙箱。尚未签名，完整 unboxed 优化和 alpha.1 兼容性不保证。

~~~sh
inf cache prune
inf diagnostics prune
~~~

[RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## 版本历史

- [v0.1.0-alpha.2.1.8](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.8)
- [v0.1.0-alpha.2](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2)
- [v0.1.0-alpha.2.1](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1)
- [v0.1.0-alpha.2.1.1](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.1)
- [v0.1.0-alpha.2.1.2](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.2)
- [v0.1.0-alpha.2.1.3](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.3)
- [v0.1.0-alpha.2.1.4](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.4)
- [v0.1.0-alpha.2.1.5](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.5)
- [v0.1.0-alpha.2.1.6](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.6)
- [v0.1.0-alpha.2.1.7](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.7)

## 完整技术参考

[API (426)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md) · [Spec](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [MIT](https://github.com/KBRDevUz/infinite/blob/main/LICENSE)
