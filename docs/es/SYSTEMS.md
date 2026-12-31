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

[New — Novedades](NEW.md) · [Documentación](GUIDE.md)
