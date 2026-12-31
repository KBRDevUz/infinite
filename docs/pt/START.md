# INFINITE — Início rápido

INFINITE é uma linguagem experimental com ferramentas em Rust para aprendizagem, cálculo científico e pequenas aplicações locais. Tem verificação estática, vários mecanismos de execução e biblioteca científica. Versões alpha podem mudar; execute apenas código local confiável. Mudança incompatível das extensões: .infy é a principal, .infinite é equivalente e .inf é rejeitada. Renomeie os arquivos e atualize entry em inf.toml. Até a publicação, esta versão é candidata; Alpha 2.1.1 publicada usa o formato antigo.

Baixe o instalador e SHA-256 da mesma versão; confira o hash antes da execução. Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd e uninstall.exe; Linux x64/macOS Apple Silicon: ~/.local/share/infinite, infinite.sh e uninstall. Unix pode exigir chmod +x. Feche os programas INFINITE e confirme a troca dos arquivos gerenciados. Atualização silenciosa: --yes --upgrade --lang pt --no-editor. Após interrupção, feche os demais instaladores e execute --yes --recover --lang pt. Arquivos alheios não são sobrescritos. Escolha um idioma; VSIX para VS Code, VSCodium ou Cursor só com consentimento. Modo silencioso: --yes --lang pt --no-editor. GTK3 e tela para UI nativa Linux. Instaladores sem assinatura, macOS sem notarização; respeite as regras do sistema. Alpha.2.1.1 inclui dez manuais completos e guia inicial japonês. O idioma é preservado para desinstalar; atualizar a extensão requer consentimento separado. Execute examples/ a partir da raiz do repositório ou da instalação e crie projetos pessoais fora dela. Escolha a pasta com --dir PATH. Windows usa Programs do usuário por padrão e reconhece a instalação gerenciada antiga C:\infinite. Oito versões independentes para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs e Notepad++. Baixa apenas o pacote autorizado com hash fixo; os três primeiros via VSIX CLI, os outros manualmente. Candidato em desenvolvimento: abra setup ou uninstall para iniciar o assistente gráfico do INFINITE UI. Funciona offline em janela de aplicativo do Edge quando disponível no Windows, ou no navegador local. Escolha idioma, caminho e extensões opcionais, depois confirme instalação, atualização, recuperação ou remoção. As opções de automação continuam disponíveis. As versões anteriores publicadas não incluem esse instalador gráfico.

| OS | Baixar | Checksums |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-macos-arm64.command.sha256) |

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

inf shell mantém console após erro; pwd, cd, exit. doctor verifica ferramentas, inspect mostra IR, verify compara AST/raw/optimized e native opcional. debug pontos de parada e passos; Python LSP opcional, VSIX fora do Marketplace. Estado: Windows %LOCALAPPDATA%\INFINITE-data; Linux $XDG_STATE_HOME/infinite ou ~/.local/state/infinite; macOS ~/Library/Application Support/INFINITE. Cache online/offline/refresh/off com hashes exatos, meta 64 MiB/256 objetos, sem executáveis. Relatórios locais ocultam panic; minidump Windows opt-in pode incluir dados privados. Sem telemetria; desinstalação preserva estado. Novos ícones INFINITE de arquivo e extensão, destaque de sintaxe, temas claro/escuro e snippets. Navegação de definição, completamento lexical por escopo, hover, assinaturas, símbolos, verificação de projeto e comandos explícitos. Oito versões independentes para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs e Notepad++. Baixa apenas o pacote autorizado com hash fixo; os três primeiros via VSIX CLI, os outros manualmente. Use inf update check, inf update download EXISTING-DIRECTORY e inf menu. Download verificado sem execução automática; animação Braille colorida apenas no terminal interativo.

[Documentação](GUIDE.md) · [New — Novidades](NEW.md) · [Sistemas existentes](SYSTEMS.md)
