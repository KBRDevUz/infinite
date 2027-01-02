# INFINITE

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

[New — Novidades](NEW.md) · [Documentação](GUIDE.md)
