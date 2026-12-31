# Кеш и локальная диагностика сбоев

Установка Windows остаётся в C:\infinite. Изменяемые данные хранятся отдельно:
%LOCALAPPDATA%\INFINITE-data; Linux — $XDG_STATE_HOME/infinite либо
~/.local/state/infinite; macOS — ~/Library/Application Support/INFINITE.
INFINITE_STATE_DIR позволяет выбрать абсолютный каталог. Установщик создаёт
cache/ и crashdumps/, а удаление программы сохраняет их.

```sh
inf paths --init
inf cache status
inf cache list
inf cache verify
inf cache prune
inf cache clear --yes
inf diagnostics status
inf diagnostics report
inf diagnostics list
inf diagnostics prune
inf diagnostics clear --yes
```

Каждый объект кеша проверяется по независимо указанному SHA-256.
INFINITE_CACHE_MODE=offline запрещает сетевую загрузку и отвергает отсутствующие
или повреждённые объекты. online — обычный режим, refresh — повторный запрос
HTTPS, off — без кеша. Ограничения: 1 МиБ на объект, целевые 64 МиБ и 256
объектов, очистка старше 30 дней. Неизвестные файлы и ссылки сохраняются.

Локальный текстовый отчёт Rust panic содержит версию, платформу, время, PID и
место сбоя, но не исходный текст, аргументы, переменные окружения, токены
или содержимое сообщения panic. INFINITE_CRASH_REPORTS=0 отключает автоматические
отчёты. Только Windows: `inf diagnostics dump --consent` создаёт настоящий
MiniDumpNormal текущего процесса. Дамп может содержать конфиденциальную память;
не передавайте его без проверки. INFINITE_MINIDUMP=1 явно разрешает снимок
при Rust panic. На Linux/macOS сохраняются текстовые отчёты и статус аварийного
дочернего процесса; автоматический OS core dump не реализован. Отчёты не
отправляются по сети.

```sh
inf inspect examples/advanced.infy
inf verify examples/native_full.infy --native
inf supervise examples/hello.infy
inf shell
```

verify сравнивает точный вывод AST, IR, оптимизированного IR и при необходимости
нативного образа; inspect выводит реальные счётчики оптимизатора. Команды оболочки
выполняются в отдельных процессах; pwd, cd и exit остаются в родительской оболочке.
Это доверенная локальная разработка, не песочница.
