# INFINITE ∞

**Original tiplangan til. Manba kodidan native dasturgacha yagona vositalar.**

INFINITE — o‘rganish, ilmiy hisoblash, lokal vositalar va kichik ilovalar uchun Rust asosida yaratilgan tajribaviy dasturlash tili. Statik tekshiruvchi, bir nechta bajarish dvigateli va ilmiy standart kutubxonasi bor. Alpha versiyalar o‘zgarishi mumkin; faqat ishonchli lokal kodni bajaring.

**v0.1.0-alpha.2 · Barqaror reliz emas**

[![ Yuklab olish Windows x64 ](https://img.shields.io/badge/Windows%20x64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-windows-x64-setup.exe)
[![ Yuklab olish Linux x64 ](https://img.shields.io/badge/Linux%20x64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-linux-x64.run)
[![ Yuklab olish macOS ARM64 ](https://img.shields.io/badge/macOS%20ARM64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-macos-arm64.command)

| OS | Yuklab olish | Nazorat summalari |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-macos-arm64.command.sha256) |

[Barcha relizlar](https://github.com/KBRDevUz/infinite/releases) · [GitHub’da Star](https://github.com/KBRDevUz/infinite) · [Litsenziya](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [Muammo haqida xabar berish](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — Yangiliklar — v0.1.0-alpha.2

- Barcha konkret turlar uchun host-native runtime-assisted AOT: mashina kodi tekshiriladi, bajarishda Rust kompilyatori kerak emas.
- Mustaqil skalyar ELF64, PE32+ va Apple Silicon Mach-O mashina kodi; VM va Rust AOT saqlangan.
- Win32, GTK3, AppKit native formalari: tiplangan tranzaksion hodisalar, kenglikka moslashish, Python/HTTP shart emas.
- Bevosita ishga tushiriladigan native setup, bitta hujjat tili, rozilik asosidagi offline editor kengaytmasi va boshqariladigan uninstall.
- Doimiy alohida jarayonli shell, IR inspect, AST/VM/native chiqishini tekshirish, lokal yashirilgan crash hisobotlari.
- Xesh bilan pinlangan offline paket keshi, sakkizta yangi kutubxona (jami 20); private state uninstall’dan keyin saqlanadi.

## Mavjud tizimlar

- Statik tekshiruv, nazoratli arifmetika, oshkor generiklar, value semantics va move-flow.
- Chegaralangan AST, stek VM, optimallashtirilgan IR, eski host Rust AOT va kichik .infapp to‘plamlar.
- Ilmiy standart kutubxona, lokal paketlar, lockfile va xesh-pinli HTTPS kataloglari.
- Lokal web assetlar va tipli backend route, debugger, VS Code kengaytmasi, ixtiyoriy LSP va oshkor host imkoniyatlari.

## Tez boshlash

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## Hujjatlar

- [Tez boshlash](START.md)
- [Hujjatlar — O‘rnatish va olib tashlash / Til va ma’lumot turlari / Dvigatellar va native kompilyatsiya](GUIDE.md)
- [New — Yangiliklar](NEW.md)
- [Mavjud tizimlar](SYSTEMS.md)
- [To‘liq texnik ma’lumotnoma (English, 426 API)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)
- [Relizlar tarixi](https://github.com/KBRDevUz/infinite/releases)

## Litsenziya

[MIT License](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) © 2026 KBRDevUz and INFINITE contributors.
