# INFINITE — Início rápido

INFINITE é uma linguagem experimental com ferramentas em Rust para aprendizagem, cálculo científico e pequenas aplicações locais. Tem verificação estática, vários mecanismos de execução e biblioteca científica. Versões alpha podem mudar; execute apenas código local confiável.

Baixe o instalador e SHA-256 da mesma versão; confira o hash antes da execução. Windows x64: C:\infinite, infinite.cmd e uninstall.exe; Linux x64/macOS Apple Silicon: ~/.local/share/infinite, infinite.sh e uninstall. Unix pode exigir chmod +x. Remova a versão gerenciada anterior primeiro. Escolha um idioma; VSIX para VS Code, VSCodium ou Cursor só com consentimento. Modo silencioso: --yes --lang pt --no-editor. GTK3 e tela para UI nativa Linux. Instaladores sem assinatura, macOS sem notarização; respeite as regras do sistema. Os instaladores alpha.2 publicados contêm os guias iniciais anteriores; os manuais em dez idiomas estão online e entram nos builds seguintes. Execute examples/ a partir da raiz do repositório ou da instalação e crie projetos pessoais fora dela.

| OS | Baixar | Checksums |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-macos-arm64.command.sha256) |

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

inf shell mantém console após erro; pwd, cd, exit. doctor verifica ferramentas, inspect mostra IR, verify compara AST/raw/optimized e native opcional. debug pontos de parada e passos; Python LSP opcional, VSIX fora do Marketplace. Estado: Windows %LOCALAPPDATA%\INFINITE-data; Linux $XDG_STATE_HOME/infinite ou ~/.local/state/infinite; macOS ~/Library/Application Support/INFINITE. Cache online/offline/refresh/off com hashes exatos, meta 64 MiB/256 objetos, sem executáveis. Relatórios locais ocultam panic; minidump Windows opt-in pode incluir dados privados. Sem telemetria; desinstalação preserva estado.

[Documentação](GUIDE.md) · [New — Novidades](NEW.md) · [Sistemas existentes](SYSTEMS.md)
