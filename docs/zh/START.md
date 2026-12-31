# INFINITE — 安装与入门

打开 INFINITE 终端，或将安装目录加入 PATH 后运行 inf。Windows 安装在 C:\infinite，Linux/macOS 安装在用户主目录。

只安装选定语言的文档。兼容编辑器的 VSIX 扩展是可选的，安装前会征求同意。

## 创建和测试项目

```sh
inf version
inf new demo
inf check demo
inf run demo
inf run-ir demo
inf run-opt demo
inf build-native demo -o demo-native
inf pkg list
inf pkg builtin demo geomx
inf lock demo
```

命令出错不会关闭交互终端。输入 exit 退出。build-native 不需要 rustc；旧版 Rust AOT 需要。

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

这是实验性预发行版。只运行受信任的本地代码。资源限制并非安全沙箱。
