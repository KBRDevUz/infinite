# INFINITE — Tez boshlash

INFINITE — o‘rganish, ilmiy hisoblash, lokal vositalar va kichik ilovalar uchun Rust asosida yaratilgan tajribaviy dasturlash tili. Statik tekshiruvchi, bir nechta bajarish dvigateli va ilmiy standart kutubxonasi bor. Alpha versiyalar o‘zgarishi mumkin; faqat ishonchli lokal kodni bajaring.

Bir relizdan o‘rnatuvchi va unga tegishli SHA-256 faylini yuklang. Ishga tushirishdan avval haqiqiy xeshni nazorat summasi bilan solishtiring. Windows x64: C:\infinite, infinite.cmd va uninstall.exe; Linux x64/macOS Apple Silicon: ~/.local/share/infinite, infinite.sh va uninstall. Unix fayllariga chmod +x kerak bo‘lishi mumkin. Yangisini o‘rnatishdan oldin avvalgi boshqariladigan versiyani olib tashlang. Bitta hujjat tilini tanlang; VS Code, VSCodium yoki Cursor uchun VSIX faqat rozilik bilan o‘rnatiladi. Avtomatik rejim: --yes --lang uz --no-editor. Linux native oynasi GTK3 va displeyni talab qiladi. O‘rnatuvchilar imzolanmagan, macOS notarizatsiya qilinmagan; OS xavfsizlik qoidalariga rioya qiling. Chop etilgan alpha.2 o‘rnatuvchilarida avvalgi boshlang‘ich yo‘riqnomalar bor; kengaytirilgan o‘n tilli qo‘llanmalar onlayn va keyingi installer buildlarida. examples/ buyruqlarini repo yoki o‘rnatilgan vositalar ildizidan bajaring. Shaxsiy loyihalarni undan tashqarida yarating.

| OS | Yuklab olish | Nazorat summalari |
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

inf shell xato buyruqdan keyin ham ochiq qoladi; pwd, cd, exit ishlaydi. doctor vositalarni, inspect IR optimizatsiyasini ko‘rsatadi; verify AST, raw/optimized VM va ixtiyoriy native natijani solishtiradi. debug breakpoint va step beradi; Python LSP ixtiyoriy, VSIX Marketplace’da chiqarilmagan. Alohida holat papkasi Windows %LOCALAPPDATA%\INFINITE-data, Linux $XDG_STATE_HOME/infinite yoki ~/.local/state/infinite, macOS ~/Library/Application Support/INFINITE. Kesh online/offline/refresh/off, xesh bilan tekshiriladi, executable saqlamaydi; 64 MiB/256 obyekt maqsad. Lokal hisobotlarda panic matni yashiriladi; Windows minidump faqat opt-in, maxfiy ma’lumot saqlashi mumkin. Telemetriya yo‘q, uninstall holatni saqlaydi. Faqat ataylab boshqariladigan ma’lumotni tozalang.

[Hujjatlar](GUIDE.md) · [New — Yangiliklar](NEW.md) · [Mavjud tizimlar](SYSTEMS.md)
