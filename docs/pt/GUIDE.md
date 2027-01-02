# INFINITE — Documentação

INFINITE é uma linguagem experimental com ferramentas em Rust para aprendizagem, cálculo científico e pequenas aplicações locais. Tem verificação estática, vários mecanismos de execução e biblioteca científica. Versões alpha podem mudar; execute apenas código local confiável. Mudança incompatível das extensões: .infy é a principal, .infinite é equivalente e .inf é rejeitada. Renomeie os arquivos e atualize entry em inf.toml. Alpha 2.1.1 publicada usa o formato antigo.

[Todas as versões](https://github.com/KBRDevUz/infinite/releases) · [Star no GitHub](https://github.com/KBRDevUz/infinite) · [Licença](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [Relatar problema](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — Novidades — v0.1.0-alpha.2.1.8

- Seleção de data e hora do Windows, rolagem de texto, badges semânticos e animações com tema.
- Comparação dos 52 exemplos por capturas nativas e web, revisão do instalador e lançador compartilhado.
- Studio e builds autônomos compartilham o layout inline compacto e tokens UILibs.
- uilab.exe independente compilado pelo INFINITE, com os 52 grupos de componentes nativos do UI Kit e exemplos interativos.

## Sistemas existentes

- Verificação estática, aritmética verificada, genéricos explícitos, semântica de valor e move-flow.
- AST limitado, VM de pilha, IR otimizado, Rust AOT e pequenos pacotes .infapp.
- Biblioteca científica, pacotes locais, lockfiles e catálogos HTTPS com hash.
- Ativos web locais, backend tipado, debugger, VS Code, LSP e capacidades explícitas.

### v0.1.0-alpha.2

- AOT nativo do host para todos os tipos concretos via ABI verificada, sem compilador Rust na execução.
- Código escalar independente ELF64, PE32+ e Mach-O Apple Silicon; VM e Rust AOT preservados.
- Formulários Win32, GTK3 e AppKit com eventos transacionais e largura adaptável sem Python/HTTP.
- Instaladores executáveis, um idioma, VSIX offline com consentimento e remoção gerenciada.
- Shell persistente com processos separados, inspeção IR, comparação AST/VM/native e diagnóstico local redigido.
- Cache offline com hashes fixados e oito novas bibliotecas (20 no total); estado preservado.

### v0.1.0-alpha.2.1

- Interface de instalação e desinstalação em onze idiomas, confirmações locais e caminhos legíveis.
- Atualização e reparo no local explícitos dos arquivos gerenciados, backup, reversão e recuperação de interrupção; projetos e estado privado preservados.
- Aliases do Cursor sem duplicação; atualização consentida da extensão com --force, tempo limitado e resultados traduzidos.
- Novos ícones INFINITE de arquivo e extensão, destaque de sintaxe, temas claro/escuro e snippets.
- Navegação de definição, completamento lexical por escopo, hover, assinaturas, símbolos, verificação de projeto e comandos explícitos.

### v0.1.0-alpha.2.1.1

- Compile um snapshot verificado: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build verifica o artefato. Debug e direct/Rust são explícitos.
- Oito bibliotecas em INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx e logx; 28 no total.
- Escolha a pasta com --dir PATH. Windows usa Programs do usuário por padrão e reconhece a instalação gerenciada antiga C:\infinite.
- Oito versões independentes para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs e Notepad++. Baixa apenas o pacote autorizado com hash fixo; os três primeiros via VSIX CLI, os outros manualmente.
- Use inf update check, inf update download EXISTING-DIRECTORY e inf menu. Download verificado sem execução automática; animação Braille colorida apenas no terminal interativo.
- O layout nativo verifica limites e sobreposições; Linux precisa de GTK3 e tela. Isolamento Linux reforçado não é sandbox de produção auditado. Sem assinatura nem garantia de otimização unboxed completa ou compatibilidade alpha.1.

### v0.1.0-alpha.2.1.2

- Mudança incompatível das extensões: .infy é a principal, .infinite é equivalente e .inf é rejeitada. Renomeie os arquivos e atualize entry em inf.toml. Alpha 2.1.1 publicada usa o formato antigo.
- INFINITE UI 1.2: substitutos seguros de HTML antigo, SVG/MathML nativos, exemplos HTML/CSS/INFINITE, galeria em duas colunas, barra lateral ajustável, calendário localizado, chat de voz e arquivos e ícones de marca licenciados.
- INFINITE UI 1.4–1.5: 17 catálogos pesquisáveis, 50 exemplos interativos, oito animações, portal em dez idiomas e instalador/desinstalador gráfico em onze idiomas.
- Oito logos de editores no portal e instalador. VSIX 0.2.4 adiciona referências locais, destaque, recolhimento de blocos, execução/inspeção IR e snippets; demais extensões 0.1.2 melhoram sintaxe e integração CLI explícita.

### v0.1.0-alpha.2.1.3

- Aplicativos nativos Windows, Linux e macOS usam host menor dedicado e controles persistentes, sem rustc ou navegador ao iniciar.
- Três demos originais: Calculator, Block Shift e Typing Practice, com fontes INFINITE, SHA-256 e testes de controles/comportamento.
- Instalação e remoção nativas com idioma, caminho, confirmação explícita e consentimento de editor; assistente web opcional.
- 39 exemplos nativos e 50 registros de compatibilidade; CSS web preservado com valores Rust compartilhados.
- Instalação e remoção mantêm uma janela para idioma, caminho, revisão, progresso e resultado; fechar não interrompe transação gerenciada.
- A busca localizada do portal encontra páginas, categorias UI e 28 bibliotecas. VSIX adiciona build desktop e editores compatíveis ferramentas IR.
- Cache de chamadas VM e etapas de build reais; confirmação separada quando o compilador externo fica silencioso, não monitor térmico.

### v0.1.0-alpha.2.1.4

- Cartões de altura independente, controles numéricos melhorados, cabeçalho, rodapé e busca de componentes.
- Árvore de projeto e fluxo interativos com código web para baixar e exemplos nativos parciais.
- A sessão nativa reutiliza a visão validada quando o estado interno muda sem alterar a interface.
- Correções em Calculator, Block Shift e Typing Practice; arquivos autônomos para Windows x64, Linux x64 e macOS Apple Silicon.
- O instalador e desinstalador Windows usam o subsistema gráfico sem console separado, processos auxiliares ocultos, etapas localizadas compactas e repintura com buffer.

### v0.1.0-alpha.2.1.5

- As 52 entradas do UI Kit incluem exemplos nativos com seleção de arquivo, relógio e mídia local. Cada exemplo aponta diferenças entre plataformas.
- O Studio 0.3 importa código e native.conf. O conversor aceita seletores CSS agrupados, rótulos de formulário e anotações ruby.

### v0.1.0-alpha.2.1.6

- Studio e o tradutor têm páginas próprias, destaque de sintaxe e transferência de código. O tradutor aceita 128 KiB e seletores descendentes.
- Os exemplos nativos exibem contornos SVG, expressões MathML e painéis locais. A reprodução dos arquivos escolhidos exige ffplay.

### v0.1.0-alpha.2.1.7

- Studio Run executa aplicativos interativos e de console em uma VM local. Traduza laços for e funções inteiras de JavaScript.
- inf ui-config identifica eventos. A interface oferece 64 ações, 256 elementos, cores e sombras.
- Importe com use. São 30 novos pacotes e a compilação remove funções sem uso.

## Início rápido

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## Instalação e remoção

Baixe o instalador e SHA-256 da mesma versão; confira o hash antes da execução. Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd e uninstall.exe; Linux x64/macOS Apple Silicon: ~/.local/share/infinite, infinite.sh e uninstall. Unix pode exigir chmod +x. Feche os programas INFINITE e confirme a troca dos arquivos gerenciados. Atualização silenciosa: --yes --upgrade --lang pt --no-editor. Após interrupção, feche os demais instaladores e execute --yes --recover --lang pt. Arquivos alheios não são sobrescritos. Escolha um idioma; VSIX para VS Code, VSCodium ou Cursor só com consentimento. Modo silencioso: --yes --lang pt --no-editor. GTK3 e tela para UI nativa Linux. Instaladores sem assinatura, macOS sem notarização; respeite as regras do sistema. Alpha.2.1.1 inclui dez manuais completos e guia inicial japonês. O idioma é preservado para desinstalar; atualizar a extensão requer consentimento separado. Execute examples/ a partir da raiz do repositório ou da instalação e crie projetos pessoais fora dela. Escolha a pasta com --dir PATH. Windows usa Programs do usuário por padrão e reconhece a instalação gerenciada antiga C:\infinite. Oito versões independentes para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs e Notepad++. Baixa apenas o pacote autorizado com hash fixo; os três primeiros via VSIX CLI, os outros manualmente. Alpha.2.1.3: setup e uninstall abrem INFINITE UI nativa, não navegador. --gui --web-gui é compatibilidade; Linux requer GTK3 e desktop. Instalação e remoção mantêm uma janela para idioma, caminho, revisão, progresso e resultado; fechar não interrompe transação gerenciada.

| OS | Baixar | Checksums |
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

## Linguagem e tipos

Um programa executável tem uma única fn main() sem parâmetros. let imutável, let mut mutável; funções tipadas, recursão, if/else, while e ponto e vírgula. int i64 verificado, float binary64 finito, string UTF-8, bool lógico, floats vetor, unit apenas retorno. Conversões explícitas; bigint, decimal, rational, complex, matrix, arrays e registros nominais. Genéricos explícitos identity::&lt;int&gt;(42); move invalida a origem até nova atribuição. Não é verificador completo de empréstimos/lifetimes. inf check não executa; erros de domínio podem ocorrer.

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

## Motores e compilação nativa

run AST, run-ir VM de pilha verificada, run-opt IR otimizado; ir/ir-opt exibem IR. build-native gera executável do host com ABI de valores verificados para todos os tipos concretos, sem rustc; não totalmente unboxed. build-direct limita int/bool/unit: ELF64 Linux x64, PE32+ Windows x64 e Mach-O Apple Silicon com SDK/linker local. build antigo exige rustc. .infapp é pacote local; não sobrescreve a saída. Use .exe no Windows. Aplicativos INFINITE UI independentes para Windows e Linux com IR otimizado verificado e controles nativos, sem rustc, Cargo ou navegador por aplicativo. Aplicativos nativos Windows, Linux e macOS usam host menor dedicado e controles persistentes, sem rustc ou navegador ao iniciar. Cache de chamadas VM e etapas de build reais; confirmação separada quando o compilador externo fica silencioso, não monitor térmico.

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

## Matemática e bibliotecas

426 operações: 405 assinaturas em 25 namespaces e 21 operações genéricas de arrays. stats, matrix, bigint, decimal, rational, complex, poly, signal, ode, robust, units, geometry, finance. Overflow de int é erro, float aproximado; decimal escala limitada e arredondamento half-even; rational frações exatas dentro dos limites. Matrizes até 128×128. Métodos científicos têm limites de domínio/convergência; valide casos conhecidos. inf builtins e a referência oferecem assinaturas e exemplos válidos/inválidos.

~~~inf
fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(int.factorial(10));
    print(matrix.identity(2));
}
~~~

[STDLIB.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STDLIB.md) · [SCIENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/SCIENCE.md) · [REFERENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)

## Projetos e pacotes

inf new cria inf.toml; inf.lock fixa hashes exatos de dependências. Use alias.function; atualize lock deliberadamente. 28 bibliotecas-fonte via pkg list/pkg builtin. Pacotes remotos folha precisam HTTPS/curl e SHA-256 separados de manifesto/fonte; hash não autentica autor. Sem registro central, TOML arbitrário, scripts nativos ou resolução SemVer automática. Guarde projetos fora da instalação. Compile um snapshot verificado: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build verifica o artefato. Debug e direct/Rust são explícitos. Oito bibliotecas em INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx e logx; 28 no total.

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

## Desktop, web e backend

Formulários nativos Win32, GTK3 ou AppKit sem Python/HTTP. Eventos tipados validam entrada e revertem estado em erro; árvore limitada com texto, grupos, ações e progresso. Ainda não é sistema completo de widgets/acessibilidade. ui-serve apenas loopback com bearer token aleatório; HTML/CSS/SCSS/JS local confiável. web-build empacota estáticos. serve rotas locais tipadas explícitas, POST exige token de ambiente. .infapp é visualizador local de saída, não servidor de produção ou motor de jogos. Adaptadores para hospedagem compartilhada PHP e hospedagem Python estão em desenvolvimento. O backend local não garante que INFINITE funcione em todas as hospedagens.

~~~sh
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"
inf web-build examples/web/main.infy examples/web/app.css -o web-dist
inf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100
~~~

[APPLICATIONS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/APPLICATIONS.md) · [DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md)

## Ferramentas, cache e diagnóstico

inf shell mantém console após erro; pwd, cd, exit. doctor verifica ferramentas, inspect mostra IR, verify compara AST/raw/optimized e native opcional. debug pontos de parada e passos; Python LSP opcional, VSIX fora do Marketplace. Estado: Windows %LOCALAPPDATA%\INFINITE-data; Linux $XDG_STATE_HOME/infinite ou ~/.local/state/infinite; macOS ~/Library/Application Support/INFINITE. Cache online/offline/refresh/off com hashes exatos, meta 64 MiB/256 objetos, sem executáveis. Relatórios locais ocultam panic; minidump Windows opt-in pode incluir dados privados. Sem telemetria; desinstalação preserva estado. Novos ícones INFINITE de arquivo e extensão, destaque de sintaxe, temas claro/escuro e snippets. Navegação de definição, completamento lexical por escopo, hover, assinaturas, símbolos, verificação de projeto e comandos explícitos. Oito versões independentes para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs e Notepad++. Baixa apenas o pacote autorizado com hash fixo; os três primeiros via VSIX CLI, os outros manualmente. Use inf update check, inf update download EXISTING-DIRECTORY e inf menu. Download verificado sem execução automática; animação Braille colorida apenas no terminal interativo. A busca localizada do portal encontra páginas, categorias UI e 28 bibliotecas. VSIX adiciona build desktop e editores compatíveis ferramentas IR.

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

| Extension | Baixar | SHA-256 |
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

## Limites e segurança

Use código, bibliotecas e UI confiáveis. Limites de recursos não são sandbox; nativo tem privilégios do host. FS/FFI explícito para host confiável. Sem servidor multiusuário de produção, SDK móvel/WASM ou lifetime checker completo. Acessibilidade e GUI de editores precisam testes interativos adicionais. Desinstalação mantém projetos não registrados e estado. MIT permite uso, modificação e redistribuição com aviso, sem garantia. O layout nativo verifica limites e sobreposições; Linux precisa de GTK3 e tela. Isolamento Linux reforçado não é sandbox de produção auditado. Sem assinatura nem garantia de otimização unboxed completa ou compatibilidade alpha.1.

~~~sh
inf cache prune
inf diagnostics prune
~~~

[RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## Histórico de versões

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

## Referência técnica completa

[API (426)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md) · [Spec](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [MIT](https://github.com/KBRDevUz/infinite/blob/main/LICENSE)
