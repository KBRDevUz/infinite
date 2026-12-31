# INFINITE — Tez boshlash

INFINITE — o‘rganish, ilmiy hisoblash, lokal vositalar va kichik ilovalar uchun Rust asosida yaratilgan tajribaviy dasturlash tili. Statik tekshiruvchi, bir nechta bajarish dvigateli va ilmiy standart kutubxonasi bor. Alpha versiyalar o‘zgarishi mumkin; faqat ishonchli lokal kodni bajaring. Manba fayllari uchun moslikni buzuvchi o‘zgarish: .infy asosiy, .infinite teng muqobil, .inf rad etiladi. Fayllarni qayta nomlang va inf.toml yozuvlarini yangilang. Reliz eʼlon qilinmaguncha bu ishlab chiqish nomzodi; Alpha 2.1.1 binarlari eski formatdan foydalanadi.

Bir relizdan o‘rnatuvchi va unga tegishli SHA-256 faylini yuklang. Ishga tushirishdan avval haqiqiy xeshni nazorat summasi bilan solishtiring. Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd va uninstall.exe; Linux x64/macOS Apple Silicon: ~/.local/share/infinite, infinite.sh va uninstall. Unix fayllariga chmod +x kerak bo‘lishi mumkin. Yangilash uchun ishlayotgan INFINITE dasturlarini yoping va yangi installerda boshqariladigan fayllarni almashtirishni tasdiqlang. Avtomatik yangilash: --yes --upgrade --lang uz --no-editor. Uzilib qolsa boshqa setup jarayonlarini yoping va --yes --recover --lang uz ni ishga tushiring. Begona papka va fayllar ustidan yozilmaydi. Bitta hujjat tilini tanlang; VS Code, VSCodium yoki Cursor uchun VSIX faqat rozilik bilan o‘rnatiladi. Avtomatik rejim: --yes --lang uz --no-editor. Linux native oynasi GTK3 va displeyni talab qiladi. O‘rnatuvchilar imzolanmagan, macOS notarizatsiya qilinmagan; OS xavfsizlik qoidalariga rioya qiling. Alpha.2.1.1 o‘n tildagi to‘liq qo‘llanma va yaponcha boshlang‘ich hujjatni o‘z ichiga oladi. Olib tashlashda tanlangan til saqlanadi; kengaytmani yangilash uchun alohida rozilik kerak. examples/ buyruqlarini repo yoki o‘rnatilgan vositalar ildizidan bajaring. Shaxsiy loyihalarni undan tashqarida yarating. --dir PATH bilan o‘rnatish joyini tanlang. Windows standartda foydalanuvchining Programs papkasini ishlatadi, boshqariladigan eski C:\infinite o‘rnatmasini taniydi. 8 mustaqil editor relizi: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs va Notepad++. Setup faqat rozilik berilgan, xeshi mahkamlangan paketni yuklaydi; dastlabki uchtasi VSIX CLI orqali, boshqalari qo‘lda faollashtiriladi.

| OS | Yuklab olish | Nazorat summalari |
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

inf shell xato buyruqdan keyin ham ochiq qoladi; pwd, cd, exit ishlaydi. doctor vositalarni, inspect IR optimizatsiyasini ko‘rsatadi; verify AST, raw/optimized VM va ixtiyoriy native natijani solishtiradi. debug breakpoint va step beradi; Python LSP ixtiyoriy, VSIX Marketplace’da chiqarilmagan. Alohida holat papkasi Windows %LOCALAPPDATA%\INFINITE-data, Linux $XDG_STATE_HOME/infinite yoki ~/.local/state/infinite, macOS ~/Library/Application Support/INFINITE. Kesh online/offline/refresh/off, xesh bilan tekshiriladi, executable saqlamaydi; 64 MiB/256 obyekt maqsad. Lokal hisobotlarda panic matni yashiriladi; Windows minidump faqat opt-in, maxfiy ma’lumot saqlashi mumkin. Telemetriya yo‘q, uninstall holatni saqlaydi. Faqat ataylab boshqariladigan ma’lumotni tozalang. Yangi INFINITE fayl va kengaytma belgisi, rangli sintaksis, ixtiyoriy yorug‘ va qorong‘i tema, kod namunalari. Kod ta’rifiga o‘tish, ko‘lamga mos leksik takliflar, hover, funksiya parametrlari, hujjat belgilar, loyiha tekshiruvi va aniq kompilyator buyruqlari. 8 mustaqil editor relizi: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs va Notepad++. Setup faqat rozilik berilgan, xeshi mahkamlangan paketni yuklaydi; dastlabki uchtasi VSIX CLI orqali, boshqalari qo‘lda faollashtiriladi. inf update check, inf update download EXISTING-DIRECTORY va inf menu. Yangilanish yuklanib tekshiriladi, avtomatik ishga tushmaydi; interaktiv terminalda rangli Braille animatsiyasi bor.

[Hujjatlar](GUIDE.md) · [New — Yangiliklar](NEW.md) · [Mavjud tizimlar](SYSTEMS.md)
