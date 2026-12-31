# INFINITE

## Mavjud tizimlar

- Statik tekshiruv, nazoratli arifmetika, oshkor generiklar, value semantics va move-flow.
- Chegaralangan AST, stek VM, optimallashtirilgan IR, eski host Rust AOT va kichik .infapp to‘plamlar.
- Ilmiy standart kutubxona, lokal paketlar, lockfile va xesh-pinli HTTPS kataloglari.
- Lokal web assetlar va tipli backend route, debugger, VS Code kengaytmasi, ixtiyoriy LSP va oshkor host imkoniyatlari.

### v0.1.0-alpha.2

- Barcha konkret turlar uchun host-native runtime-assisted AOT: mashina kodi tekshiriladi, bajarishda Rust kompilyatori kerak emas.
- Mustaqil skalyar ELF64, PE32+ va Apple Silicon Mach-O mashina kodi; VM va Rust AOT saqlangan.
- Win32, GTK3, AppKit native formalari: tiplangan tranzaksion hodisalar, kenglikka moslashish, Python/HTTP shart emas.
- Bevosita ishga tushiriladigan native setup, bitta hujjat tili, rozilik asosidagi offline editor kengaytmasi va boshqariladigan uninstall.
- Doimiy alohida jarayonli shell, IR inspect, AST/VM/native chiqishini tekshirish, lokal yashirilgan crash hisobotlari.
- Xesh bilan pinlangan offline paket keshi, sakkizta yangi kutubxona (jami 20); private state uninstall’dan keyin saqlanadi.

[New — Yangiliklar](NEW.md) · [Hujjatlar](GUIDE.md)
