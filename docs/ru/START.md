# INFINITE — Быстрый старт

INFINITE — экспериментальный язык и инструментарий на Rust для обучения, научных расчётов, локальных утилит и небольших приложений. Включает статическую проверку, несколько движков и научную библиотеку. В alpha поведение может меняться; запускайте только доверенный локальный код. Несовместимое изменение расширений: .infy — основное, .infinite — равнозначное, .inf отклоняется. Переименуйте файлы и исправьте entry в inf.toml. выпущенная Alpha 2.1.1 использует старый формат.

Скачайте установщик и SHA-256 из одного выпуска. Сравните хэш файла с контрольной суммой перед запуском. Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd и uninstall.exe; Linux x64 и macOS Apple Silicon: ~/.local/share/infinite, infinite.sh и uninstall. Для Unix может понадобиться chmod +x. Закройте работающие программы INFINITE и подтвердите замену управляемых файлов новым установщиком. Обновление без диалога: --yes --upgrade --lang ru --no-editor. При прерывании закройте другие процессы установки и запустите --yes --recover --lang ru. Чужие папки и файлы не перезаписываются. Выберите один язык документации; VSIX для VS Code, VSCodium или Cursor устанавливается только с согласия. Тихий режим: --yes --lang ru --no-editor. Для Linux-форм нужны GTK3 и дисплей. Установщики не подписаны, macOS без нотариализации; соблюдайте политику ОС. Alpha.2.1.1 включает полные руководства на десяти языках и японское введение. Язык сохраняется для удаления; обновление расширения требует отдельного согласия. Команды examples/ запускайте из корня репозитория или установленного инструментария, проекты создавайте вне него. Каталог установки выбирается через --dir PATH. Windows по умолчанию использует пользовательскую папку Programs и распознаёт управляемую старую установку C:\infinite. Восемь отдельных релизов редакторов: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs, Notepad++. Установщик скачивает только одобренный пакет с закреплённым хэшем; первые три через VSIX CLI, остальные активируются вручную. Alpha.2.1.3: setup и uninstall открывают нативный INFINITE UI, не браузер. --gui --web-gui — режим совместимости; Linux требует GTK3 и экран.

| OS | Скачать | Контрольные суммы |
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

inf shell не закрывается при ошибке дочерней команды; pwd, cd, exit. doctor проверяет инструменты, inspect показывает преобразования IR, verify сравнивает AST/raw/optimized и при необходимости native. debug — точки останова и шаги; Python LSP опционален, VSIX не опубликован в Marketplace. Состояние отдельно: Windows %LOCALAPPDATA%\INFINITE-data, Linux $XDG_STATE_HOME/infinite или ~/.local/state/infinite, macOS ~/Library/Application Support/INFINITE. Режимы кэша online/offline/refresh/off проверяют точные хэши; цели 64 MiB/256 объектов, без исполняемого кэша. Локальные отчёты скрывают текст panic; Windows minidump — только opt-in, может содержать частные данные. Нет телеметрии; удаление сохраняет состояние. Очищайте данные осознанно. Новые значки файла и расширения INFINITE, подсветка синтаксиса, светлая и тёмная темы, сниппеты. Переход к определению, лексические подсказки с учётом области, hover, сигнатуры, символы документа, проверка проектов и явные команды компилятора. Восемь отдельных релизов редакторов: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs, Notepad++. Установщик скачивает только одобренный пакет с закреплённым хэшем; первые три через VSIX CLI, остальные активируются вручную. inf update check, inf update download EXISTING-DIRECTORY и inf menu. Загрузка проверяется без автоматического запуска; цветная анимация Брайля только в интерактивном терминале.

[Документация](GUIDE.md) · [New — Новое](NEW.md) · [Существующие системы](SYSTEMS.md)
