# INFINITE — Установка и первые шаги

Откройте терминал INFINITE или добавьте каталог установки в PATH. Windows устанавливает в C:\infinite, Linux/macOS — в домашний каталог.

Устанавливается документация только выбранного языка. Установка совместимого расширения VSIX добровольная и требует согласия.

## Создание и проверка проекта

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

Ошибка команды не закрывает терминал. Для выхода введите exit. build-native не требует rustc; старый Rust AOT требует.

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

Это экспериментальная версия. Выполняйте только доверенный локальный код. Лимиты ресурсов не являются песочницей.

```sh
inf paths --init
inf cache status
inf diagnostics status
inf verify demo --native
inf inspect demo
```

[STATE](STATE.md)
