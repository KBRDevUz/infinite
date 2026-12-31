# INFINITE — Inicio rápido

INFINITE es un lenguaje experimental y un conjunto de herramientas en Rust para aprendizaje, cálculo científico y aplicaciones locales pequeñas. Incluye comprobación estática, varios motores y una biblioteca científica. En alpha pueden cambiar las funciones; ejecuta únicamente código local de confianza.

Descarga el instalador y su SHA-256 de la misma versión y compara el hash antes de ejecutarlo. Windows x64: C:\infinite, infinite.cmd y uninstall.exe; Linux x64 y macOS Apple Silicon: ~/.local/share/infinite, infinite.sh y uninstall. En Unix puede ser necesario chmod +x. Desinstala primero la versión gestionada anterior. Elige un idioma; VSIX para VS Code, VSCodium o Cursor solo con consentimiento. Instalación silenciosa: --yes --lang es --no-editor. GTK3 y pantalla necesarios en Linux para UI nativa. Instaladores sin firma, macOS sin notarización: respeta la política del sistema. Los instaladores alpha.2 publicados contienen las guías iniciales; los manuales ampliados en diez idiomas están en línea y se incorporan a builds posteriores. Ejecuta los comandos examples/ desde el repositorio o raíz instalada y crea proyectos personales fuera de ella.

| OS | Descargar | Sumas de verificación |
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

inf shell conserva la consola tras errores; pwd, cd, exit. doctor comprueba herramientas; inspect muestra transformaciones IR; verify compara AST/raw/optimized y native opcional. debug puntos de ruptura/pasos, Python LSP opcional y VSIX no publicado en Marketplace. Estado: Windows %LOCALAPPDATA%\INFINITE-data; Linux $XDG_STATE_HOME/infinite o ~/.local/state/infinite; macOS ~/Library/Application Support/INFINITE. Caché online/offline/refresh/off con hashes exactos, objetivo 64 MiB/256 objetos, no ejecutables. Informes locales ocultan panic; minidump Windows opt-in puede contener datos privados. Sin telemetría; la desinstalación conserva estado.

[Documentación](GUIDE.md) · [New — Novedades](NEW.md) · [Sistemas existentes](SYSTEMS.md)
