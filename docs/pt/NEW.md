# INFINITE

## New — Novidades — v0.1.0-alpha.2.1.1

- Compile um snapshot verificado: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build verifica o artefato. Debug e direct/Rust são explícitos.
- Oito bibliotecas em INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx e logx; 28 no total.
- Escolha a pasta com --dir PATH. Windows usa Programs do usuário por padrão e reconhece a instalação gerenciada antiga C:\infinite.
- Oito versões independentes para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs e Notepad++. Baixa apenas o pacote autorizado com hash fixo; os três primeiros via VSIX CLI, os outros manualmente.
- Use inf update check, inf update download EXISTING-DIRECTORY e inf menu. Download verificado sem execução automática; animação Braille colorida apenas no terminal interativo.
- O layout nativo verifica limites e sobreposições; Linux precisa de GTK3 e tela. Isolamento Linux reforçado não é sandbox de produção auditado. Sem assinatura nem garantia de otimização unboxed completa ou compatibilidade alpha.1.

[Sistemas existentes](SYSTEMS.md) · [Histórico de versões](https://github.com/KBRDevUz/infinite/releases)
