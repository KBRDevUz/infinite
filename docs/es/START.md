# INFINITE — Inicio rápido

INFINITE es un lenguaje experimental y un conjunto de herramientas en Rust para aprendizaje, cálculo científico y aplicaciones locales pequeñas. Incluye comprobación estática, varios motores y una biblioteca científica. En alpha pueden cambiar las funciones; ejecuta únicamente código local de confianza. Cambio incompatible de extensiones: .infy es la principal, .infinite es equivalente y .inf se rechaza. Renombra los archivos y actualiza entry en inf.toml. Alpha 2.1.1 publicada usa el formato anterior.

Descarga el instalador y su SHA-256 de la misma versión y compara el hash antes de ejecutarlo. Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd y uninstall.exe; Linux x64 y macOS Apple Silicon: ~/.local/share/infinite, infinite.sh y uninstall. En Unix puede ser necesario chmod +x. Cierra programas INFINITE y confirma el reemplazo gestionado con el nuevo instalador. Actualización silenciosa: --yes --upgrade --lang es --no-editor. Tras una interrupción, cierra otros instaladores y ejecuta --yes --recover --lang es. No se sobrescriben archivos ajenos. Elige un idioma; VSIX para VS Code, VSCodium o Cursor solo con consentimiento. Instalación silenciosa: --yes --lang es --no-editor. GTK3 y pantalla necesarios en Linux para UI nativa. Instaladores sin firma, macOS sin notarización: respeta la política del sistema. Alpha.2.1.1 incluye diez manuales completos y una guía inicial japonesa. Se conserva el idioma para desinstalar; actualizar la extensión requiere consentimiento separado. Ejecuta los comandos examples/ desde el repositorio o raíz instalada y crea proyectos personales fuera de ella. Elige la carpeta con --dir PATH. Windows utiliza Programs del usuario por defecto y reconoce una instalación gestionada anterior en C:\infinite. Ocho versiones separadas para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs y Notepad++. Solo se descarga el paquete autorizado con hash fijado; los tres primeros mediante VSIX CLI, los demás se activan manualmente. Alpha.2.1.2: abra setup o uninstall para iniciar el asistente gráfico INFINITE UI. Funciona sin conexión en una ventana de aplicación Edge cuando esté disponible en Windows, o en el navegador local. Elija idioma, ruta y extensiones opcionales; confirme instalación, actualización, recuperación o desinstalación. Se conservan las opciones de automatización. No está incluido en versiones anteriores publicadas.

| OS | Descargar | Sumas de verificación |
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

inf shell conserva la consola tras errores; pwd, cd, exit. doctor comprueba herramientas; inspect muestra transformaciones IR; verify compara AST/raw/optimized y native opcional. debug puntos de ruptura/pasos, Python LSP opcional y VSIX no publicado en Marketplace. Estado: Windows %LOCALAPPDATA%\INFINITE-data; Linux $XDG_STATE_HOME/infinite o ~/.local/state/infinite; macOS ~/Library/Application Support/INFINITE. Caché online/offline/refresh/off con hashes exactos, objetivo 64 MiB/256 objetos, no ejecutables. Informes locales ocultan panic; minidump Windows opt-in puede contener datos privados. Sin telemetría; la desinstalación conserva estado. Nuevos iconos INFINITE para archivos y extensión, colores de sintaxis, temas claro y oscuro y fragmentos. Definiciones, compleción léxica por ámbito, información al pasar, firmas, símbolos, comprobación de proyectos y comandos del compilador. Ocho versiones separadas para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs y Notepad++. Solo se descarga el paquete autorizado con hash fijado; los tres primeros mediante VSIX CLI, los demás se activan manualmente. Usa inf update check, inf update download EXISTING-DIRECTORY e inf menu. Descarga verificada sin ejecución automática y animación Braille de colores solo en terminal interactiva.

[Documentación](GUIDE.md) · [New — Novedades](NEW.md) · [Sistemas existentes](SYSTEMS.md)
