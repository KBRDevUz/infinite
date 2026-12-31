# INFINITE — インストールと初めての操作

INFINITE ターミナルを開くか、インストール先を PATH に追加して inf を実行します。Windows は C:\infinite、Linux/macOS はホームディレクトリにインストールします。

選択した言語のドキュメントだけをインストールします。対応エディターの VSIX 拡張は任意で、事前に確認します。

## プロジェクトの作成とテスト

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

コマンドが失敗してもターミナルは閉じません。exit で終了します。build-native には rustc は不要ですが、旧 Rust AOT には必要です。

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

実験的なプレリリースです。信頼できるローカルコードのみ実行してください。リソース制限はセキュリティサンドボックスではありません。
