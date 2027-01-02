# INFINITE — Документация

INFINITE — экспериментальный язык и инструментарий на Rust для обучения, научных расчётов, локальных утилит и небольших приложений. Включает статическую проверку, несколько движков и научную библиотеку. В alpha поведение может меняться; запускайте только доверенный локальный код. Несовместимое изменение расширений: .infy — основное, .infinite — равнозначное, .inf отклоняется. Переименуйте файлы и исправьте entry в inf.toml. выпущенная Alpha 2.1.1 использует старый формат.

[Все выпуски](https://github.com/KBRDevUz/infinite/releases) · [Star на GitHub](https://github.com/KBRDevUz/infinite) · [Лицензия](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [Сообщить об ошибке](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — Новое — v0.1.0-alpha.2.1.8

- Тематические поля даты и времени Windows, прокрутка текста, семантические бейджи и анимации.
- Сравнение 52 примеров каталога на реальных native и web снимках, проверка установщика и общего launcher.
- Studio и автономные сборки используют общий компактный inline layout и токены UILibs.
- Отдельный uilab.exe, скомпилированный INFINITE: все 52 группы нативных компонентов UI Kit и интерактивные обработчики примеров.

## Существующие системы

- Статическая проверка, проверяемая арифметика, явные дженерики, семантика значений и move-flow.
- Ограниченный AST, стековая VM, оптимизированный IR, старый Rust AOT и небольшие .infapp.
- Научная библиотека, локальные пакеты, lockfile, HTTPS-каталоги с хэшами.
- Локальные web-ресурсы и типизированные backend-маршруты, debugger, VS Code, LSP и явные host-возможности.

### v0.1.0-alpha.2

- Host-native AOT для всех конкретных типов через проверяемый ABI без компилятора Rust при запуске.
- Независимый скалярный ELF64, PE32+ и Apple Silicon Mach-O; VM и Rust AOT сохранены.
- Native-формы Win32, GTK3 и AppKit, типизированные транзакции, адаптация ширины без Python/HTTP.
- Запускаемые установщики, один язык документации, offline VSIX с согласия, управляемое удаление.
- Устойчивый shell с отдельными процессами, инспекция IR, сравнение AST/VM/native и локальная crash-диагностика.
- Хэш-пинованный offline-кэш, восемь новых библиотек (20 всего), сохранение состояния после удаления.

### v0.1.0-alpha.2.1

- Интерфейс установки и удаления на 11 языках, локальные ответы подтверждения и читаемые пути.
- Явное обновление и восстановление управляемых файлов на месте, резервная копия, откат и восстановление прерванной операции; проекты и личные данные сохраняются.
- Псевдонимы Cursor не дублируются; обновление расширения с разрешения использует --force, ограниченное время и локализованный результат.
- Новые значки файла и расширения INFINITE, подсветка синтаксиса, светлая и тёмная темы, сниппеты.
- Переход к определению, лексические подсказки с учётом области, hover, сигнатуры, символы документа, проверка проектов и явные команды компилятора.

### v0.1.0-alpha.2.1.1

- Сборка проверенного снимка: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build проверяет артефакт. Профиль debug и direct/Rust выбираются явно.
- Восемь библиотек на INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx и logx; всего 28.
- Каталог установки выбирается через --dir PATH. Windows по умолчанию использует пользовательскую папку Programs и распознаёт управляемую старую установку C:\infinite.
- Восемь отдельных релизов редакторов: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs, Notepad++. Установщик скачивает только одобренный пакет с закреплённым хэшем; первые три через VSIX CLI, остальные активируются вручную.
- inf update check, inf update download EXISTING-DIRECTORY и inf menu. Загрузка проверяется без автоматического запуска; цветная анимация Брайля только в интерактивном терминале.
- Проверяются границы и перекрытия интерфейса; Linux требует GTK3/дисплей. Изоляция Linux с дополнительными лимитами не является проверенной промышленной песочницей. Подписи нет, полная unboxed-оптимизация и совместимость alpha.1 не гарантированы.

### v0.1.0-alpha.2.1.2

- Несовместимое изменение расширений: .infy — основное, .infinite — равнозначное, .inf отклоняется. Переименуйте файлы и исправьте entry в inf.toml. выпущенная Alpha 2.1.1 использует старый формат.
- INFINITE UI 1.2: безопасные аналоги старых HTML-тегов, SVG/MathML, примеры HTML/CSS/INFINITE, двухколоночная галерея, изменяемая панель, локализованный календарь, голосовой чат с файлами и лицензированные брендовые иконки.
- INFINITE UI 1.4–1.5: 17 каталогов с поиском, 50 интерактивных примеров, восемь анимаций, портал на десяти языках и общий графический установщик/удаление на 11 языках.
- Восемь логотипов редакторов в портале и установщике. VSIX 0.2.4: локальные ссылки, подсветка вхождений, свёртка блоков, запуск/инспекция IR и сниппеты; расширения 0.1.2 улучшают синтаксис и явную интеграцию CLI.

### v0.1.0-alpha.2.1.3

- Нативные приложения Windows, Linux и macOS используют компактный отдельный host и сохраняемые виджеты; при запуске не нужны rustc или браузер.
- Три оригинальных приложения: Calculator, Block Shift и Typing Practice, исходники INFINITE, SHA-256 и тесты виджетов и поведения.
- Нативные setup и uninstall с выбором языка и пути, явным подтверждением и согласием на расширения; браузерный мастер доступен отдельно.
- 39 нативных примеров и 50 записей совместимости; общие Rust-токены сохраняют веб-CSS.
- Установка и удаление проходят в одном окне: язык, путь, подтверждение, прогресс и результат. Прогресс отражает выполненные этапы; закрытие не прерывает управляемую транзакцию.
- Локализованный поиск портала с клавиатурой находит страницы, категории UI и 28 библиотек. VSIX получил сборку desktop, поддерживаемые редакторы — команды IR.
- Кэш разрешения вызовов VM и отчёт о завершённых этапах сборки; отдельное подтверждение при длительном молчании компилятора, а не датчик температуры.

### v0.1.0-alpha.2.1.4

- Независимая высота карточек, удобный ввод чисел, улучшенные шапка, подвал и поиск компонентов.
- Интерактивное дерево проекта и этапы процесса; скачиваемый веб-код и частичные нативные примеры.
- Нативная сессия повторно использует проверенное представление, если внутреннее состояние меняется без изменения интерфейса.
- Исправления Calculator, Block Shift и Typing Practice; автономные архивы для Windows x64, Linux x64 и Apple Silicon macOS.
- Установщик и деинсталлятор Windows используют GUI-подсистему без отдельной консоли, скрытые вспомогательные процессы, компактные локализованные этапы и буферизованную перерисовку виджетов.

### v0.1.0-alpha.2.1.5

- Все 52 раздела UI Kit получили нативные примеры, включая выбор файла, часы и встроенные медиа. Различия платформ указаны в примерах.
- Studio 0.3 открывает код и native.conf. Конвертер поддерживает группы CSS-селекторов, подписи полей и аннотации ruby.

### v0.1.0-alpha.2.1.6

- Studio и переводчик получили отдельные страницы, подсветку синтаксиса и передачу кода. Переводчик принимает 128 КиБ и селекторы потомков.
- Нативные примеры выводят контуры SVG, выражения MathML и локальные панели. Для выбранных файлов нужен ffplay.

### v0.1.0-alpha.2.1.7

- Studio Run запускает консольные и интерактивные приложения в локальной ВМ. Переводчик поддерживает циклы for и целочисленные функции JavaScript.
- inf ui-config определяет события. Доступны 64 действия, 256 элементов, цвета и тени.
- Импорт через use, 30 новых пакетов и исключение неиспользуемых функций при сборке.

## Быстрый старт

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## Установка и удаление

Скачайте установщик и SHA-256 из одного выпуска. Сравните хэш файла с контрольной суммой перед запуском. Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd и uninstall.exe; Linux x64 и macOS Apple Silicon: ~/.local/share/infinite, infinite.sh и uninstall. Для Unix может понадобиться chmod +x. Закройте работающие программы INFINITE и подтвердите замену управляемых файлов новым установщиком. Обновление без диалога: --yes --upgrade --lang ru --no-editor. При прерывании закройте другие процессы установки и запустите --yes --recover --lang ru. Чужие папки и файлы не перезаписываются. Выберите один язык документации; VSIX для VS Code, VSCodium или Cursor устанавливается только с согласия. Тихий режим: --yes --lang ru --no-editor. Для Linux-форм нужны GTK3 и дисплей. Установщики не подписаны, macOS без нотариализации; соблюдайте политику ОС. Alpha.2.1.1 включает полные руководства на десяти языках и японское введение. Язык сохраняется для удаления; обновление расширения требует отдельного согласия. Команды examples/ запускайте из корня репозитория или установленного инструментария, проекты создавайте вне него. Каталог установки выбирается через --dir PATH. Windows по умолчанию использует пользовательскую папку Programs и распознаёт управляемую старую установку C:\infinite. Восемь отдельных релизов редакторов: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs, Notepad++. Установщик скачивает только одобренный пакет с закреплённым хэшем; первые три через VSIX CLI, остальные активируются вручную. Alpha.2.1.3: setup и uninstall открывают нативный INFINITE UI, не браузер. --gui --web-gui — режим совместимости; Linux требует GTK3 и экран. Установка и удаление проходят в одном окне: язык, путь, подтверждение, прогресс и результат. Прогресс отражает выполненные этапы; закрытие не прерывает управляемую транзакцию.

| OS | Скачать | Контрольные суммы |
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

## Язык и типы

В исполняемой программе ровно одна fn main() без параметров. let неизменяем, let mut изменяем; функции, рекурсия, if/else, while и точка с запятой для простых инструкций. int — проверяемый i64, float — конечный binary64, string — UTF-8, bool — логический, floats — вектор, unit — только возврат. Преобразования явные. Есть bigint, decimal, rational, complex, matrix, массивы и номинальные записи. Дженерики специализируются явно: identity::&lt;int&gt;(42); move делает исходную привязку недоступной до присваивания. Это не полный borrow/lifetime checker. inf check не исполняет код; ошибки области допустимых значений возникают при выполнении.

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

## Движки и машинный код

run — эталонный AST-интерпретатор, run-ir — проверенная стековая VM, run-opt — оптимизированный IR; ir/ir-opt показывают представление. build-native создаёт исполняемый файл для текущей платформы с ABI проверяемых значений всех конкретных типов без rustc, но не полностью unboxed. build-direct — независимое скалярное подмножество int/bool/unit: ELF64 Linux x64, PE32+ Windows x64, Mach-O Apple Silicon с локальным SDK/linker. Старый build требует rustc. Выход .infapp — локальный пакет приложения. Существующий результат не перезаписывается; на Windows нужен .exe. Самостоятельные приложения INFINITE UI для Windows и Linux содержат проверенный оптимизированный IR и нативные виджеты; сборка и запуск не требуют rustc, Cargo или браузера. Нативные приложения Windows, Linux и macOS используют компактный отдельный host и сохраняемые виджеты; при запуске не нужны rustc или браузер. Кэш разрешения вызовов VM и отчёт о завершённых этапах сборки; отдельное подтверждение при длительном молчании компилятора, а не датчик температуры.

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

## Математика и библиотеки

426 операций: 405 фиксированных сигнатур в 25 пространствах имён и 21 обобщённая операция массивов. stats, matrix, bigint, decimal, rational, complex, poly, signal, ode, robust, units, geometry, finance и другие. Переполнение int — ошибка, float приближённый; decimal имеет ограниченный масштаб и округление half-even, rational — точные дроби в пределах лимитов. Матрицы до 128×128. Научные алгоритмы ограничены областью и сходимостью; проверяйте известные случаи. inf builtins и справочник содержат сигнатуры и положительные/отрицательные примеры.

~~~inf
fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(int.factorial(10));
    print(matrix.identity(2));
}
~~~

[STDLIB.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STDLIB.md) · [SCIENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/SCIENCE.md) · [REFERENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)

## Проекты и пакеты

inf new создаёт inf.toml; inf.lock хранит точные отпечатки зависимостей. Вызов через alias.function; обновляйте lock осознанно. 28 встроенных исходных библиотек доступны через pkg list и pkg builtin. Удалённые leaf-пакеты требуют HTTPS/curl и отдельные SHA-256 манифеста и кода; хэш не удостоверяет автора. Нет центрального реестра, произвольного TOML, native-скриптов или автоматического SemVer. Храните проекты вне каталога установки. Сборка проверенного снимка: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build проверяет артефакт. Профиль debug и direct/Rust выбираются явно. Восемь библиотек на INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx и logx; всего 28.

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

## Desktop, web и backend

Native-формы используют Win32, GTK3 или AppKit без Python и HTTP. Типизированные события проверяют ввод и откатывают состояние при ошибке; ограниченное дерево поддерживает текст, группы, действия и прогресс. Адаптация ширины не равна полной системе виджетов/доступности. ui-serve только loopback с случайным bearer-токеном; HTML/CSS/SCSS/JS — доверенные локальные ресурсы. web-build собирает статику. serve обслуживает явные типизированные локальные маршруты, POST требует токен окружения. .infapp — локальный просмотрщик вывода, не production-сервер или игровой движок. Разрабатываются адаптеры обычного PHP-хостинга и Python-хостинга. Локальные возможности backend не означают работу INFINITE на любом хостинге.

~~~sh
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"
inf web-build examples/web/main.infy examples/web/app.css -o web-dist
inf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100
~~~

[APPLICATIONS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/APPLICATIONS.md) · [DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md)

## Инструменты, кэш и диагностика

inf shell не закрывается при ошибке дочерней команды; pwd, cd, exit. doctor проверяет инструменты, inspect показывает преобразования IR, verify сравнивает AST/raw/optimized и при необходимости native. debug — точки останова и шаги; Python LSP опционален, VSIX не опубликован в Marketplace. Состояние отдельно: Windows %LOCALAPPDATA%\INFINITE-data, Linux $XDG_STATE_HOME/infinite или ~/.local/state/infinite, macOS ~/Library/Application Support/INFINITE. Режимы кэша online/offline/refresh/off проверяют точные хэши; цели 64 MiB/256 объектов, без исполняемого кэша. Локальные отчёты скрывают текст panic; Windows minidump — только opt-in, может содержать частные данные. Нет телеметрии; удаление сохраняет состояние. Очищайте данные осознанно. Новые значки файла и расширения INFINITE, подсветка синтаксиса, светлая и тёмная темы, сниппеты. Переход к определению, лексические подсказки с учётом области, hover, сигнатуры, символы документа, проверка проектов и явные команды компилятора. Восемь отдельных релизов редакторов: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs, Notepad++. Установщик скачивает только одобренный пакет с закреплённым хэшем; первые три через VSIX CLI, остальные активируются вручную. inf update check, inf update download EXISTING-DIRECTORY и inf menu. Загрузка проверяется без автоматического запуска; цветная анимация Брайля только в интерактивном терминале. Локализованный поиск портала с клавиатурой находит страницы, категории UI и 28 библиотек. VSIX получил сборку desktop, поддерживаемые редакторы — команды IR.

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

| Extension | Скачать | SHA-256 |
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

## Ограничения и безопасность

Запускайте только доверенный код, библиотеки и UI. Ограничения ресурсов не являются песочницей; native работает с правами хоста. FS/FFI — явные доверенные мосты. Нет production-мультиарендного сервера, mobile/WASM SDK или полного lifetime-checker. Нужны дальнейшие интерактивные проверки доступности и внешних редакторов. Uninstall сохраняет незарегистрированные проекты и состояние. MIT разрешает использование, изменение и распространение с уведомлением, без гарантий. Проверяются границы и перекрытия интерфейса; Linux требует GTK3/дисплей. Изоляция Linux с дополнительными лимитами не является проверенной промышленной песочницей. Подписи нет, полная unboxed-оптимизация и совместимость alpha.1 не гарантированы.

~~~sh
inf cache prune
inf diagnostics prune
~~~

[RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## История выпусков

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

## Полный технический справочник

[API (426)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md) · [Spec](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [MIT](https://github.com/KBRDevUz/infinite/blob/main/LICENSE)
