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

[New — 新功能](NEW.md) · [文档](GUIDE.md)
