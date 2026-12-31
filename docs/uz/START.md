# INFINITE — O‘rnatish va dastlabki qadamlar

INFINITE terminalini oching yoki o‘rnatilgan papkani PATH ga qo‘shib inf buyrug‘ini ishlating. Windows faqat C:\infinite manziliga, Linux/macOS uy papkangizga o‘rnatadi.

Faqat tanlangan tildagi hujjatlar o‘rnatiladi. Editor kengaytmasi ixtiyoriy; mos VSIX uchun setup ruxsat so‘raydi.

## Loyiha yaratish va sinash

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

Xato buyruq terminalni yopmaydi. Chiqish uchun exit yozing. build-native uchun rustc talab qilinmaydi; eski Rust AOT uchun kerak.

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

Bu tajribaviy reliz. Faqat ishonchli mahalliy kodni ishga tushiring. Resurs chegaralari xavfsizlik sandboksi emas.

```sh
inf paths --init
inf cache status
inf diagnostics status
inf verify demo --native
inf inspect demo
```

[STATE](STATE.md)
