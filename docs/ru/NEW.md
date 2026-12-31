# INFINITE

## New — Новое — v0.1.0-alpha.2.1.1

- Сборка проверенного снимка: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build проверяет артефакт. Профиль debug и direct/Rust выбираются явно.
- Восемь библиотек на INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx и logx; всего 28.
- Каталог установки выбирается через --dir PATH. Windows по умолчанию использует пользовательскую папку Programs и распознаёт управляемую старую установку C:\infinite.
- Восемь отдельных релизов редакторов: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs, Notepad++. Установщик скачивает только одобренный пакет с закреплённым хэшем; первые три через VSIX CLI, остальные активируются вручную.
- inf update check, inf update download EXISTING-DIRECTORY и inf menu. Загрузка проверяется без автоматического запуска; цветная анимация Брайля только в интерактивном терминале.
- Проверяются границы и перекрытия интерфейса; Linux требует GTK3/дисплей. Изоляция Linux с дополнительными лимитами не является проверенной промышленной песочницей. Подписи нет, полная unboxed-оптимизация и совместимость alpha.1 не гарантированы.

[Существующие системы](SYSTEMS.md) · [История выпусков](https://github.com/KBRDevUz/infinite/releases)
