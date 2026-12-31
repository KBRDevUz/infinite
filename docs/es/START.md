# INFINITE — Instalación y primeros pasos

Abra la terminal INFINITE o añada la carpeta de instalación a PATH. Windows instala en C:\infinite; Linux/macOS en su carpeta personal.

Se instala documentación solo en el idioma elegido. La extensión VSIX compatible es opcional y requiere permiso.

## Crear y probar un proyecto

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

Un error no cierra la terminal. Escriba exit para salir. build-native no requiere rustc; el AOT anterior sí.

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

Versión experimental. Ejecute únicamente código local de confianza. Los límites de recursos no son un aislamiento de seguridad.
