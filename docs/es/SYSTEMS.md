# INFINITE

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

[New — Novedades](NEW.md) · [Documentación](GUIDE.md)
