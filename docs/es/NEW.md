# INFINITE

## New — Novedades — v0.1.0-alpha.2.1.1

- Compila una instantánea verificada: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build comprueba el artefacto. Debug y direct/Rust son opciones explícitas.
- Ocho bibliotecas escritas en INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx y logx; 28 en total.
- Elige la carpeta con --dir PATH. Windows utiliza Programs del usuario por defecto y reconoce una instalación gestionada anterior en C:\infinite.
- Ocho versiones separadas para VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs y Notepad++. Solo se descarga el paquete autorizado con hash fijado; los tres primeros mediante VSIX CLI, los demás se activan manualmente.
- Usa inf update check, inf update download EXISTING-DIRECTORY e inf menu. Descarga verificada sin ejecución automática y animación Braille de colores solo en terminal interactiva.
- El diseño nativo comprueba límites y solapamientos; Linux requiere GTK3 y pantalla. El aislamiento Linux con límites adicionales no es un sandbox de producción auditado. Sin firma ni garantía de optimización unboxed completa o compatibilidad alpha.1.

[Sistemas existentes](SYSTEMS.md) · [Historial de versiones](https://github.com/KBRDevUz/infinite/releases)
