# INFINITE — Instalação e primeiros passos

Abra o terminal INFINITE ou adicione a pasta de instalação ao PATH. O Windows instala em C:\infinite; Linux/macOS na pasta pessoal.

Somente a documentação do idioma escolhido é instalada. A extensão VSIX compatível é opcional e exige consentimento.

## Criar e testar um projeto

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

Um erro não fecha o terminal. Digite exit para sair. build-native não exige rustc; o AOT Rust antigo exige.

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

Versão experimental. Execute apenas código local confiável. Limites de recursos não são isolamento de segurança.
