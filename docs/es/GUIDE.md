# INFINITE — Documentación

INFINITE es un lenguaje experimental y un conjunto de herramientas en Rust para aprendizaje, cálculo científico y aplicaciones locales pequeñas. Incluye comprobación estática, varios motores y una biblioteca científica. En alpha pueden cambiar las funciones; ejecuta únicamente código local de confianza. Cambio incompatible de extensiones: .infy es la principal, .infinite es equivalente y .inf se rechaza. Renombra los archivos y actualiza entry en inf.toml. Alpha 2.1.1 publicada usa el formato anterior.

[Todas las versiones](https://github.com/KBRDevUz/infinite/releases) · [Star en GitHub](https://github.com/KBRDevUz/infinite) · [Licencia](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [Informar de un problema](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — Novedades — v0.1.0-alpha.2.1.8

- Selección de fecha y hora de Windows, desplazamiento de texto, insignias semánticas y animaciones con tema.
- Comparación de 52 ejemplos mediante capturas nativas y web, revisión del instalador y lanzador compartido.
- Studio y las compilaciones independientes comparten el diseño inline compacto y los temas UILibs.
- uilab.exe independiente compilado por INFINITE, con los 52 grupos de componentes nativos del UI Kit y ejemplos interactivos.

## Sistemas existentes

- Comprobación estática, aritmética comprobada, genéricos explícitos y move-flow.
- AST acotado, VM de pila, IR optimizado, Rust AOT y paquetes .infapp.
- Biblioteca científica, paquetes locales, lockfiles y catálogos HTTPS fijados por hash.
- Recursos web locales, backend tipado, debugger, VS Code, LSP y capacidades explícitas.

### v0.1.0-alpha.2

- AOT nativo del host para todos los tipos concretos con ABI comprobada, sin compilador Rust en ejecución.
- Código escalar ELF64, PE32+ y Mach-O Apple Silicon independiente; VM y AOT Rust se conservan.
- Formularios Win32, GTK3 y AppKit, eventos transaccionales y adaptación de ancho sin Python/HTTP.
- Instaladores ejecutables, un idioma de documentación, VSIX offline con consentimiento y desinstalación gestionada.
- Shell persistente por procesos, inspección IR, comparación AST/VM/native y diagnósticos locales redactados.
- Caché offline con hashes fijados y ocho bibliotecas nuevas (20 en total); estado conservado al desinstalar.

### v0.1.0-alpha.2.1

- Instalación y desinstalación en once idiomas, con respuestas de confirmación locales y rutas legibles.
- Actualización y reparación in situ explícitas de archivos gestionados, respaldo, reversión y recuperación de interrupciones; conserva proyectos y estado privado.
- Se deduplican alias de Cursor; actualizaciones de extensión consentidas con --force, plazo limitado y resultados traducidos.
- Nuevos iconos INFINITE para archivos y extensión, colores de sintaxis, temas claro y oscuro y fragmentos.
- Definiciones, compleción léxica por ámbito, información al pasar, firmas, símbolos, comprobación de proyectos y comandos del compilador.

### v0.1.0-alpha.2.1.1

- Compila una instantánea verificada: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build comprueba el artefacto. Debug y direct/Rust son opciones explícitas.
- Ocho bibliotecas escritas en INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx y logx; 28 en total.
- Elige la carpeta con --dir PATH. Windows utiliza Programs del usuario por defecto y reconoce una instalación gestionada anterior en C:\infinite.
- Ocho versiones separadas para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs y Notepad++. Solo se descarga el paquete autorizado con hash fijado; los tres primeros mediante VSIX CLI, los demás se activan manualmente.
- Usa inf update check, inf update download EXISTING-DIRECTORY e inf menu. Descarga verificada sin ejecución automática y animación Braille de colores solo en terminal interactiva.
- El diseño nativo comprueba límites y solapamientos; Linux requiere GTK3 y pantalla. El aislamiento Linux con límites adicionales no es un sandbox de producción auditado. Sin firma ni garantía de optimización unboxed completa o compatibilidad alpha.1.

### v0.1.0-alpha.2.1.2

- Cambio incompatible de extensiones: .infy es la principal, .infinite es equivalente y .inf se rechaza. Renombra los archivos y actualiza entry en inf.toml. Alpha 2.1.1 publicada usa el formato anterior.
- INFINITE UI 1.2: sustitutos seguros de HTML antiguo, SVG/MathML nativos, ejemplos HTML/CSS/INFINITE, galería de dos columnas, barra lateral ajustable, calendario localizado, chat de voz y archivos e iconos de marca con licencia.
- INFINITE UI 1.4–1.5: 17 catálogos con búsqueda, 50 ejemplos interactivos, ocho animaciones, portal en diez idiomas y asistente gráfico compartido en once idiomas.
- Ocho logotipos de editores en el portal y el instalador. VSIX 0.2.4 añade referencias locales, resaltado, plegado, ejecución/inspección IR y fragmentos; las demás extensiones 0.1.2 mejoran sintaxis e integración CLI explícita.

### v0.1.0-alpha.2.1.3

- Las aplicaciones nativas de Windows, Linux y macOS usan un host dedicado más pequeño y controles persistentes, sin rustc o navegador al iniciar.
- Tres demos originales: Calculator, Block Shift y Typing Practice, con fuentes INFINITE, SHA-256 y pruebas de controles y comportamiento.
- Instalación y desinstalación nativas con idioma, ruta, confirmación y consentimiento de extensiones; asistente web opcional.
- 39 ejemplos nativos y 50 registros de compatibilidad; CSS web conservado con valores de diseño Rust.
- Instalación y desinstalación mantienen una ventana para idioma, ruta, revisión, progreso y resultado; cerrar no interrumpe la transacción gestionada.
- La búsqueda localizada del portal encuentra páginas, categorías UI y 28 bibliotecas. VSIX añade compilación de escritorio y los editores compatibles herramientas IR.
- Caché de llamadas VM e informes por etapas completadas; confirmación separada si el compilador externo no emite salida, no un monitor térmico.

### v0.1.0-alpha.2.1.4

- Tarjetas de altura independiente, controles numéricos mejorados, cabecera, pie y búsqueda de componentes.
- Árbol de proyecto y flujo interactivos con código web descargable y ejemplos nativos parciales.
- Las sesiones nativas reutilizan la vista validada si el estado cambia sin modificar la interfaz.
- Correcciones de Calculator, Block Shift y Typing Practice; archivos autónomos para Windows x64, Linux x64 y macOS Apple Silicon.
- El instalador y desinstalador de Windows usan el subsistema gráfico sin consola independiente, procesos auxiliares ocultos, etapas localizadas compactas y repintado con búfer.

### v0.1.0-alpha.2.1.5

- Los 52 elementos de UI Kit incluyen ejemplos nativos con selección de archivos, reloj y multimedia local. Cada ejemplo indica las diferencias entre plataformas.
- Studio 0.3 importa código y native.conf. El conversor admite selectores CSS agrupados, etiquetas de formulario y anotaciones ruby.

### v0.1.0-alpha.2.1.6

- Studio y el traductor tienen páginas separadas, resaltado de sintaxis y transferencia de código. Se admiten 128 KiB y selectores descendientes.
- Los ejemplos nativos muestran contornos SVG, expresiones MathML y paneles locales. Los archivos seleccionados requieren ffplay.

### v0.1.0-alpha.2.1.7

- Studio Run ejecuta aplicaciones interactivas y de consola en una máquina virtual local. Traduce ciclos for y funciones enteras de JavaScript.
- inf ui-config detecta eventos. La interfaz admite 64 acciones, 256 elementos, colores y sombras.
- Importa con use. Se añaden 30 paquetes y se eliminan las funciones sin uso al compilar aplicaciones.

## Inicio rápido

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## Instalación y desinstalación

Descarga el instalador y su SHA-256 de la misma versión y compara el hash antes de ejecutarlo. Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd y uninstall.exe; Linux x64 y macOS Apple Silicon: ~/.local/share/infinite, infinite.sh y uninstall. En Unix puede ser necesario chmod +x. Cierra programas INFINITE y confirma el reemplazo gestionado con el nuevo instalador. Actualización silenciosa: --yes --upgrade --lang es --no-editor. Tras una interrupción, cierra otros instaladores y ejecuta --yes --recover --lang es. No se sobrescriben archivos ajenos. Elige un idioma; VSIX para VS Code, VSCodium o Cursor solo con consentimiento. Instalación silenciosa: --yes --lang es --no-editor. GTK3 y pantalla necesarios en Linux para UI nativa. Instaladores sin firma, macOS sin notarización: respeta la política del sistema. Alpha.2.1.1 incluye diez manuales completos y una guía inicial japonesa. Se conserva el idioma para desinstalar; actualizar la extensión requiere consentimiento separado. Ejecuta los comandos examples/ desde el repositorio o raíz instalada y crea proyectos personales fuera de ella. Elige la carpeta con --dir PATH. Windows utiliza Programs del usuario por defecto y reconoce una instalación gestionada anterior en C:\infinite. Ocho versiones separadas para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs y Notepad++. Solo se descarga el paquete autorizado con hash fijado; los tres primeros mediante VSIX CLI, los demás se activan manualmente. Alpha.2.1.3: setup y uninstall abren INFINITE UI nativa, no el navegador. --gui --web-gui es modo compatible; Linux requiere GTK3 y escritorio. Instalación y desinstalación mantienen una ventana para idioma, ruta, revisión, progreso y resultado; cerrar no interrumpe la transacción gestionada.

| OS | Descargar | Sumas de verificación |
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

## Lenguaje y tipos

Un programa ejecutable tiene una única fn main() sin parámetros. let es inmutable, let mut mutable; funciones con tipos, recursión, if/else, while y punto y coma. int es i64 comprobado, float binary64 finito, string UTF-8, bool lógico, floats vector, unit solo retorno. Conversiones explícitas; bigint, decimal, rational, complex, matrix, arrays y registros nominales. Genéricos explícitos identity::&lt;int&gt;(42); move invalida el origen hasta reasignarlo. No es un verificador completo de préstamos/vidas. inf check no ejecuta; aún pueden ocurrir errores de dominio.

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

## Motores y compilación nativa

run usa AST, run-ir la VM de pila comprobada, run-opt IR optimizado; ir/ir-opt muestran IR. build-native crea un ejecutable del host mediante ABI de valores comprobados para todos los tipos concretos, sin rustc; no es código totalmente unboxed. build-direct limita int/bool/unit: ELF64 Linux x64, PE32+ Windows x64, Mach-O Apple Silicon con SDK/linker local. build clásico requiere rustc. .infapp es un paquete local; no se sobrescribe el destino. Usa .exe en Windows. Aplicaciones INFINITE UI independientes para Windows y Linux con IR optimizado verificado y controles nativos, sin rustc, Cargo ni navegador por aplicación. Las aplicaciones nativas de Windows, Linux y macOS usan un host dedicado más pequeño y controles persistentes, sin rustc o navegador al iniciar. Caché de llamadas VM e informes por etapas completadas; confirmación separada si el compilador externo no emite salida, no un monitor térmico.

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

## Matemáticas y bibliotecas

426 operaciones: 405 firmas en 25 espacios de nombres y 21 operaciones genéricas de arrays. stats, matrix, bigint, decimal, rational, complex, poly, signal, ode, robust, units, geometry, finance. El desbordamiento int falla, float es aproximado, decimal usa escala limitada y redondeo half-even; rational da fracciones exactas dentro de límites. Matrices hasta 128×128. Los métodos científicos tienen límites de dominio y convergencia: valida con casos conocidos. inf builtins y la referencia contienen firmas y ejemplos válidos e inválidos.

~~~inf
fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(int.factorial(10));
    print(matrix.identity(2));
}
~~~

[STDLIB.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STDLIB.md) · [SCIENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/SCIENCE.md) · [REFERENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)

## Proyectos y paquetes

inf new crea inf.toml; inf.lock registra hashes exactos de dependencias. Llama a alias.function y actualiza lock conscientemente. 28 bibliotecas de código fuente con pkg list y pkg builtin. Paquetes remotos hoja requieren HTTPS/curl y SHA-256 separados para manifiesto y fuente; el hash no autentica al autor. Sin registro central, TOML arbitrario, scripts nativos ni resolución SemVer automática. Conserva tus proyectos fuera de la instalación. Compila una instantánea verificada: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build comprueba el artefacto. Debug y direct/Rust son opciones explícitas. Ocho bibliotecas escritas en INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx y logx; 28 en total.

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

## Escritorio, web y backend

Formularios nativos Win32, GTK3 o AppKit sin Python ni HTTP. Eventos tipados validan entradas y revierten el estado al fallar; árbol limitado con grupos, texto, acciones y progreso. No es un sistema completo de widgets/accesibilidad. ui-serve solo loopback y token bearer aleatorio; HTML/CSS/SCSS/JS local de confianza. web-build empaqueta recursos estáticos. serve rutas locales tipadas explícitas; POST exige token de entorno. .infapp es visor local de resultados, no servidor de producción ni motor de juegos. Se están desarrollando adaptadores para alojamiento compartido PHP y alojamiento Python. El backend local no garantiza que INFINITE funcione en todos los alojamientos.

~~~sh
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"
inf web-build examples/web/main.infy examples/web/app.css -o web-dist
inf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100
~~~

[APPLICATIONS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/APPLICATIONS.md) · [DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md)

## Herramientas, caché y diagnóstico

inf shell conserva la consola tras errores; pwd, cd, exit. doctor comprueba herramientas; inspect muestra transformaciones IR; verify compara AST/raw/optimized y native opcional. debug puntos de ruptura/pasos, Python LSP opcional y VSIX no publicado en Marketplace. Estado: Windows %LOCALAPPDATA%\INFINITE-data; Linux $XDG_STATE_HOME/infinite o ~/.local/state/infinite; macOS ~/Library/Application Support/INFINITE. Caché online/offline/refresh/off con hashes exactos, objetivo 64 MiB/256 objetos, no ejecutables. Informes locales ocultan panic; minidump Windows opt-in puede contener datos privados. Sin telemetría; la desinstalación conserva estado. Nuevos iconos INFINITE para archivos y extensión, colores de sintaxis, temas claro y oscuro y fragmentos. Definiciones, compleción léxica por ámbito, información al pasar, firmas, símbolos, comprobación de proyectos y comandos del compilador. Ocho versiones separadas para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs y Notepad++. Solo se descarga el paquete autorizado con hash fijado; los tres primeros mediante VSIX CLI, los demás se activan manualmente. Usa inf update check, inf update download EXISTING-DIRECTORY e inf menu. Descarga verificada sin ejecución automática y animación Braille de colores solo en terminal interactiva. La búsqueda localizada del portal encuentra páginas, categorías UI y 28 bibliotecas. VSIX añade compilación de escritorio y los editores compatibles herramientas IR.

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

| Extension | Descargar | SHA-256 |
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

## Límites y seguridad

Solo código, bibliotecas y UI de confianza. Límites de recursos no son sandbox; nativo usa permisos del host. FS/FFI explícito para entornos de confianza. Sin servidor multiusuario de producción, SDK móvil/WASM ni comprobador completo de vidas. Accesibilidad y GUI de editores requieren más pruebas interactivas. Desinstalar preserva proyectos no registrados y estado. MIT permite uso, modificación y distribución con aviso, sin garantía. El diseño nativo comprueba límites y solapamientos; Linux requiere GTK3 y pantalla. El aislamiento Linux con límites adicionales no es un sandbox de producción auditado. Sin firma ni garantía de optimización unboxed completa o compatibilidad alpha.1.

~~~sh
inf cache prune
inf diagnostics prune
~~~

[RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## Historial de versiones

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

## Referencia técnica completa

[API (426)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md) · [Spec](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [MIT](https://github.com/KBRDevUz/infinite/blob/main/LICENSE)
