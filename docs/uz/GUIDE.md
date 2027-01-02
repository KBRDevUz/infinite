# INFINITE — Hujjatlar

INFINITE — o‘rganish, ilmiy hisoblash, lokal vositalar va kichik ilovalar uchun Rust asosida yaratilgan tajribaviy dasturlash tili. Statik tekshiruvchi, bir nechta bajarish dvigateli va ilmiy standart kutubxonasi bor. Alpha versiyalar o‘zgarishi mumkin; faqat ishonchli lokal kodni bajaring. Manba fayllari uchun moslikni buzuvchi o‘zgarish: .infy asosiy, .infinite teng muqobil, .inf rad etiladi. Fayllarni qayta nomlang va inf.toml yozuvlarini yangilang. Alpha 2.1.1 binarlari eski formatdan foydalanadi.

[Barcha relizlar](https://github.com/KBRDevUz/infinite/releases) · [GitHub’da Star](https://github.com/KBRDevUz/infinite) · [Litsenziya](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [Muammo haqida xabar berish](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — Yangiliklar — v0.1.0-alpha.2.1.8

- Windows uchun tematik sana-vaqt tanlagichi, matn yurgichi, semantik badge va animatsiya kataklari.
- 52 ta katalog namunasini haqiqiy native va veb skrinshotlar bilan solishtirish, setup va umumiy launcher tekshiruvi.
- Studio va mustaqil build uchun umumiy ixcham inline layout hamda UILibs mavzu tokenlari.
- INFINITE orqali kompilyatsiya qilinadigan alohida uilab.exe: 52 ta native UI Kit komponent guruhi va ishlaydigan namuna hodisalari.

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

### v0.1.0-alpha.2.1

- O‘rnatuvchi va olib tashlash interfeysi 11 tilda, mahalliy tasdiqlash javoblari va tushunarli manzillar bilan.
- Boshqariladigan fayllarni rozilik bilan ustidan yangilash va tuzatish, vaqtinchalik nusxa, orqaga qaytarish va uzilgan yangilashni tiklash; loyihalar va shaxsiy holat saqlanadi.
- Cursor taxalluslari takrorlanmaydi; rozilik berilgan kengaytma --force orqali yangilanadi, bajarish vaqti cheklangan va natija tarjima qilinadi.
- Yangi INFINITE fayl va kengaytma belgisi, rangli sintaksis, ixtiyoriy yorug‘ va qorong‘i tema, kod namunalari.
- Kod ta’rifiga o‘tish, ko‘lamga mos leksik takliflar, hover, funksiya parametrlari, hujjat belgilar, loyiha tekshiruvi va aniq kompilyator buyruqlari.

### v0.1.0-alpha.2.1.1

- Tekshirilgan loyiha snapshotidan build: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build artefakt hisobotini tekshiradi. Debug va direct/Rust backendlar alohida tanlanadi.
- INFINITE tilining o‘zida 8 manba kutubxonasi: buildx, validatex, algox, timex, budgetx, geometryx, layoutx va logx; jami 28 ta.
- --dir PATH bilan o‘rnatish joyini tanlang. Windows standartda foydalanuvchining Programs papkasini ishlatadi, boshqariladigan eski C:\infinite o‘rnatmasini taniydi.
- 8 mustaqil editor relizi: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs va Notepad++. Setup faqat rozilik berilgan, xeshi mahkamlangan paketni yuklaydi; dastlabki uchtasi VSIX CLI orqali, boshqalari qo‘lda faollashtiriladi.
- inf update check, inf update download EXISTING-DIRECTORY va inf menu. Yangilanish yuklanib tekshiriladi, avtomatik ishga tushmaydi; interaktiv terminalda rangli Braille animatsiyasi bor.
- Native layout chegaralar va ustma-ust chiqishni tekshiradi. Linux GTK3/displey talab qiladi. Linux namespace chegaralari kuchaytirildi, ammo auditlangan production sandbox emas. Imzo yo‘q; to‘liq unboxed optimizator va alpha.1 bilan to‘liq moslik kafolatlanmagan.

### v0.1.0-alpha.2.1.2

- Manba fayllari uchun moslikni buzuvchi o‘zgarish: .infy asosiy, .infinite teng muqobil, .inf rad etiladi. Fayllarni qayta nomlang va inf.toml yozuvlarini yangilang. Alpha 2.1.1 binarlari eski formatdan foydalanadi.
- INFINITE UI 1.2: eski HTML teglarining xavfsiz muqobillari, nativ SVG/MathML, HTML/CSS/INFINITE kod namunalari, ikki ustunli galereya, o‘lchami o‘zgaradigan yon panel, mahalliylashtirilgan kalendar, ovozli va faylli chat namunalari, litsenziyali brend ikonkalari.
- INFINITE UI 1.4–1.5: qidiriladigan 17 katalog, 50 jonli komponent namunasi, sakkiz animatsiya, o‘n tilli portal va 11 tildagi umumiy grafik setup/uninstall.
- Portal va setup uchun sakkizta editorning haqiqiy brend logosi. VSIX 0.2.4 da lokal havolalar, foydalanish joylarini belgilash, bloklarni yig‘ish, IR bajarish/tekshirish va snippetlar; boshqa 0.1.2 kengaytmalarda sintaksis va CLI integratsiyasi yaxshilandi.

### v0.1.0-alpha.2.1.3

- Windows, Linux va macOS native desktop ilovalari ixcham alohida host va saqlanadigan vidjetlardan foydalanadi; ishga tushishda rustc yoki brauzer kerak emas.
- Uchta original yuklab olinadigan demo: Kalkulyator, Block Shift va Typing Practice; INFINITE manbalari, alohida SHA-256 va native vidjet/amallar testlari bilan.
- Setup va uninstall native INFINITE UI da ishlaydi: til va manzil tanlash, aniq tasdiqlash, editor uchun rozilik; eski brauzer ustasi faqat tanlov asosida.
- 39 ta native komponent namunasi va 50 ta katalog moslik yozuvi; umumiy Rust dizayn qiymatlari mavjud web CSS kutubxonasini saqlaydi.
- Setup va uninstall til, manzil, tasdiqlash, jarayon va natijani bitta native oynada ko‘rsatadi. Progress tugagan bosqichlarni hisoblaydi; yopish boshqariladigan tranzaksiyani uzmaydi.
- Portalning mahalliylashtirilgan klaviaturali qidiruvi sahifalar, UI toifalari va 28 kutubxonani topadi. VSIX native desktop build buyrug‘i, mos editorlar esa IR vositalarini oladi.
- VM chaqiruvlari keshi va haqiqiy build bosqichlari; tashqi kompilyator jim qolganda alohida tasdiqlash oynasi, harorat sensori emas.

### v0.1.0-alpha.2.1.4

- UI katalogida kartalar mustaqil balandlikda, qulay raqam boshqaruvi, yaxshilangan header, footer va komponent qidiruvi.
- Interaktiv loyiha daraxti va ish jarayoni bosqichlari, yuklanadigan web kod va qisman native namunalar.
- Ichki holat o‘zgarsa ham ekrandagi ko‘rinish bir xil bo‘lsa, native sessiya tekshirilgan modelni qayta ishlatadi.
- Calculator, Block Shift va Typing Practice tuzatishlari; Windows x64, Linux x64 va Apple Silicon macOS uchun mustaqil demo arxivlari.
- Windows setup va uninstall konsolsiz GUI executable; yordamchi jarayonlar yashirin, bosqichlar ixcham va tarjima qilingan, scroll va chizishda elementlar o‘z joyiga qayta joylashtiriladi.

### v0.1.0-alpha.2.1.5

- UI Kit’dagi 52 ta bo‘limning barchasida native namuna bor. Mahalliy fayl tanlash, jonli soat va ichki mediani sinang. Platforma farqlari har bir namunada berilgan.
- Studio 0.3 kod va native.conf fayllarini ochadi. Tarjimon guruhlangan CSS selektorlari, forma yozuvlari va ruby izohlarini qo‘llaydi.

### v0.1.0-alpha.2.1.6

- Studio va tarjimon alohida sahifalarda ochiladi. Kod rangli ko‘rinadi, tarjimani Studio’ga o‘tkazish mumkin. Tarjimon 128 KiB matn va ichma-ich CSS selektorlarini qabul qiladi.
- Native namunalar SVG konturlari, MathML ifodalari va mahalliy panellarni chiqaradi. Tanlangan media faylini ijro etish uchun ffplay kerak.

### v0.1.0-alpha.2.1.7

- Studio Run konsol va interaktiv ilovalarni mahalliy VM orqali bajaradi. JavaScript tarjimoni for sikllari va butun sonli funksiyalarni taniydi.
- inf ui-config hodisalarni aniqlaydi. Native UI 64 ta amal, 256 ta element, sozlanadigan ranglar va soyalarni qo‘llaydi.
- use orqali kutubxona ulang. 30 ta yangi paket qo‘shildi va build ishlatilmagan funksiyalarni olib tashlaydi.

## Tez boshlash

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## O‘rnatish va olib tashlash

Bir relizdan o‘rnatuvchi va unga tegishli SHA-256 faylini yuklang. Ishga tushirishdan avval haqiqiy xeshni nazorat summasi bilan solishtiring. Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd va uninstall.exe; Linux x64/macOS Apple Silicon: ~/.local/share/infinite, infinite.sh va uninstall. Unix fayllariga chmod +x kerak bo‘lishi mumkin. Yangilash uchun ishlayotgan INFINITE dasturlarini yoping va yangi installerda boshqariladigan fayllarni almashtirishni tasdiqlang. Avtomatik yangilash: --yes --upgrade --lang uz --no-editor. Uzilib qolsa boshqa setup jarayonlarini yoping va --yes --recover --lang uz ni ishga tushiring. Begona papka va fayllar ustidan yozilmaydi. Bitta hujjat tilini tanlang; VS Code, VSCodium yoki Cursor uchun VSIX faqat rozilik bilan o‘rnatiladi. Avtomatik rejim: --yes --lang uz --no-editor. Linux native oynasi GTK3 va displeyni talab qiladi. O‘rnatuvchilar imzolanmagan, macOS notarizatsiya qilinmagan; OS xavfsizlik qoidalariga rioya qiling. Alpha.2.1.1 o‘n tildagi to‘liq qo‘llanma va yaponcha boshlang‘ich hujjatni o‘z ichiga oladi. Olib tashlashda tanlangan til saqlanadi; kengaytmani yangilash uchun alohida rozilik kerak. examples/ buyruqlarini repo yoki o‘rnatilgan vositalar ildizidan bajaring. Shaxsiy loyihalarni undan tashqarida yarating. --dir PATH bilan o‘rnatish joyini tanlang. Windows standartda foydalanuvchining Programs papkasini ishlatadi, boshqariladigan eski C:\infinite o‘rnatmasini taniydi. 8 mustaqil editor relizi: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs va Notepad++. Setup faqat rozilik berilgan, xeshi mahkamlangan paketni yuklaydi; dastlabki uchtasi VSIX CLI orqali, boshqalari qo‘lda faollashtiriladi. Alpha.2.1.3: setup yoki uninstall ochilganda brauzer emas, native INFINITE UI ishlaydi. Til, manzil va ixtiyoriy editor kengaytmalarini tanlab, amalni ko‘rib tasdiqlang. Eski brauzer: --gui --web-gui. Linux uchun GTK3 va desktop kerak. Setup va uninstall til, manzil, tasdiqlash, jarayon va natijani bitta native oynada ko‘rsatadi. Progress tugagan bosqichlarni hisoblaydi; yopish boshqariladigan tranzaksiyani uzmaydi.

| OS | Yuklab olish | Nazorat summalari |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-macos-arm64.command.sha256) |

### Windows x64

~~~sh
Get-FileHash .\infinite-windows-x64-setup.exe -Algorithm SHA256
~~~

### Linux x64

~~~sh
sha256sum infinite-linux-x64.run
chmod +x infinite-linux-x64.run
./infinite-linux-x64.run
~~~

### macOS ARM64

~~~sh
shasum -a 256 infinite-macos-arm64.command
chmod +x infinite-macos-arm64.command
./infinite-macos-arm64.command
~~~

~~~sh
inf version
inf doctor
inf shell
~~~

[INSTALL.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/INSTALL.md) · [RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## Til va ma’lumot turlari

Har bir bajariluvchi dasturda parametrsiz fn main() bitta bo‘ladi. let o‘zgarmas, let mut o‘zgaruvchan bog‘lanish; funksiyalar qaytarish turi, rekursiya, if/else va while ishlatadi. Oddiy operatorlardan keyin nuqtali vergul kerak. int — tekshiriladigan i64, float — chekli binary64, string — UTF-8, bool — mantiqiy, floats — chekli float vektor, unit — faqat qaytish turi. Oshkor konvertatsiya ishlating; bigint, decimal, rational, complex, matrix, array va nominal record ham bor. identity::&lt;int&gt;(42) kabi generiklar oshkor ixtisoslashadi; move manbani qayta qiymat berilguncha yaroqsiz qiladi. To‘liq borrow/lifetime tizimi emas. inf check kodni bajarmaydi; bajarilish xatosi baribir bo‘lishi mumkin.

~~~inf
fn area(radius: float) -> float {
    return geometry.circle_area(radius);
}

fn main() {
    let mut count: int = 1;
    while count < 4 {
        print(count);
        count = count + 1;
    }
    print(area(5.0));
}
~~~

[LANGUAGE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [GENERICS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/GENERICS.md) · [ERRORS_UZ.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/ERRORS_UZ.md)

## Dvigatellar va native kompilyatsiya

run — AST interpretatori; run-ir — tekshirilgan stek VM; run-opt — optimallashtirilgan IR. ir va ir-opt oraliq kodni chiqaradi. build-native rustc ishlatmay, konkret turlar uchun tekshirilgan qiymat ABI bilan host executable yaratadi; barcha operatsiya to‘liq unboxed emas. build-direct faqat int/bool/unit skalyar qism: Linux x64 ELF64, Windows x64 PE32+, Apple Silicon Mach-O uchun lokal SDK/linker. Eski build Rust AOT va rustc talab qiladi. .infapp kichik lokal ilova to‘plamini bildiradi. Mavjud chiqish faylini bosib yozmaydi; Windows’da .exe ishlating. Windows va Linux uchun mustaqil INFINITE UI ilovalari tekshirilgan optimallashtirilgan IR va native vidjetlarni joylaydi; har bir ilovani build qilish yoki ishga tushirishda Rust kompilyatori, Cargo, brauzer va manba fayllari talab qilinmaydi. Windows, Linux va macOS native desktop ilovalari ixcham alohida host va saqlanadigan vidjetlardan foydalanadi; ishga tushishda rustc yoki brauzer kerak emas. VM chaqiruvlari keshi va haqiqiy build bosqichlari; tashqi kompilyator jim qolganda alohida tasdiqlash oynasi, harorat sensori emas.

~~~sh
inf check examples/hello.infy
inf run examples/hello.infy
inf run-ir examples/hello.infy
inf run-opt examples/hello.infy
inf ir-opt examples/hello.infy
inf build-native examples/hello.infy -o hello-native
inf build-direct examples/direct_scalar.infy -o scalar
inf build examples/hello.infy -o hello.infapp
inf app-run hello.infapp --no-open
~~~

[DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md) · [BUILD.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/BUILD.md)

## Matematika va kutubxonalar

426 nomlangan amal: 25 namespace’da 405 aniq signatura va 21 generik array amali. stats, matrix, bigint, decimal, rational, complex, poly, signal, ode, robust, units, geometry, finance kabi kutubxonalar mavjud. int toshishi xato, float taqribiy, decimal chegaralangan masshtab va half-even yaxlitlashdan foydalanadi; rational chegaralar doirasida aniq kasr beradi. Matritsa 128×128 gacha. Ilmiy usullarda aniqlik, soha va yaqinlashish chegaralari bor; natijalarni ma’lum misollar bilan tekshiring. inf builtins va ma’lumotnomada signatura, to‘g‘ri/xato misollar berilgan.

~~~inf
fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(int.factorial(10));
    print(matrix.identity(2));
}
~~~

[STDLIB.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STDLIB.md) · [SCIENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/SCIENCE.md) · [REFERENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)

## Loyihalar va paketlar

inf new inf.toml bilan loyiha yaratadi. inf.lock bog‘liqliklarning aynan xeshlarini saqlaydi. Kutubxona funksiyasiga alias.function orqali murojaat qiling; lockni faqat ongli ravishda yangilang. 28 paket pkg list va pkg builtin orqali mavjud. Tashqi leaf paketlarda HTTPS/curl, manifest va manba uchun alohida SHA-256 pin shart; xesh muallifni tasdiqlamaydi. Markaziy registry, ixtiyoriy TOML, native install skript va avtomatik SemVer resolver yo‘q. Loyihalarni o‘rnatish papkasidan tashqarida saqlang. Tekshirilgan loyiha snapshotidan build: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build artefakt hisobotini tekshiradi. Debug va direct/Rust backendlar alohida tanlanadi. INFINITE tilining o‘zida 8 manba kutubxonasi: buildx, validatex, algox, timex, budgetx, geometryx, layoutx va logx; jami 28 ta.

~~~sh
inf new demo
inf lib list
inf lib install geomx
inf pkg builtin demo geomx
inf lock demo
inf check demo
inf run-opt demo
~~~

[PROJECTS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/PROJECTS.md)

## Desktop, web va backend

Native desktop Win32, GTK3 yoki AppKit ishlatadi; Python va HTTP talab qilmaydi. UI hodisalari tiplangan qiymatni tekshiradi, xatoda holatni qaytaradi; daraxtda matn, guruh, tugma va progress bor. Moslashuvchan joylashuv hali to‘liq widget/accessibility tizimi emas. Browser ui-serve faqat loopback va tasodifiy bearer token bilan; custom HTML/CSS/SCSS/JS ishonchli lokal kontent. web-build statik assetlarni yig‘adi. serve oshkor tipli loopback route, POST uchun environment token talab qiladi. .infapp lokal brauzer natija ko‘ruvchisi, production server yoki o‘yin dvigateli emas. Oddiy PHP hosting va Python hosting uchun adapterlar ishlab chiqilmoqda. Mavjud mahalliy backend barcha hostinglarda INFINITE ishlashini anglatmaydi.

~~~sh
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"
inf web-build examples/web/main.infy examples/web/app.css -o web-dist
inf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100
~~~

[APPLICATIONS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/APPLICATIONS.md) · [DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md)

## Dasturchi vositalari, kesh va diagnostika

inf shell xato buyruqdan keyin ham ochiq qoladi; pwd, cd, exit ishlaydi. doctor vositalarni, inspect IR optimizatsiyasini ko‘rsatadi; verify AST, raw/optimized VM va ixtiyoriy native natijani solishtiradi. debug breakpoint va step beradi; Python LSP ixtiyoriy, VSIX Marketplace’da chiqarilmagan. Alohida holat papkasi Windows %LOCALAPPDATA%\INFINITE-data, Linux $XDG_STATE_HOME/infinite yoki ~/.local/state/infinite, macOS ~/Library/Application Support/INFINITE. Kesh online/offline/refresh/off, xesh bilan tekshiriladi, executable saqlamaydi; 64 MiB/256 obyekt maqsad. Lokal hisobotlarda panic matni yashiriladi; Windows minidump faqat opt-in, maxfiy ma’lumot saqlashi mumkin. Telemetriya yo‘q, uninstall holatni saqlaydi. Faqat ataylab boshqariladigan ma’lumotni tozalang. Yangi INFINITE fayl va kengaytma belgisi, rangli sintaksis, ixtiyoriy yorug‘ va qorong‘i tema, kod namunalari. Kod ta’rifiga o‘tish, ko‘lamga mos leksik takliflar, hover, funksiya parametrlari, hujjat belgilar, loyiha tekshiruvi va aniq kompilyator buyruqlari. 8 mustaqil editor relizi: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs va Notepad++. Setup faqat rozilik berilgan, xeshi mahkamlangan paketni yuklaydi; dastlabki uchtasi VSIX CLI orqali, boshqalari qo‘lda faollashtiriladi. inf update check, inf update download EXISTING-DIRECTORY va inf menu. Yangilanish yuklanib tekshiriladi, avtomatik ishga tushmaydi; interaktiv terminalda rangli Braille animatsiyasi bor. Portalning mahalliylashtirilgan klaviaturali qidiruvi sahifalar, UI toifalari va 28 kutubxonani topadi. VSIX native desktop build buyrug‘i, mos editorlar esa IR vositalarini oladi.

~~~sh
inf paths --init
inf cache status
inf cache list
inf cache verify
inf diagnostics status
inf diagnostics list
inf inspect examples/advanced.infy
inf verify examples/native_full.infy --native
inf supervise examples/hello.infy
inf debug examples/hello.infy
~~~

| Extension | Yuklab olish | SHA-256 |
|---|---|---|
| VS Code · vsc.0.2.5 | [infinite-language.vsix](https://github.com/KBRDevUz/infinite/releases/download/vsc.0.2.5/infinite-language.vsix) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vsc.0.2.5/infinite-language.vsix.sha256) |
| Cursor · cursor.0.2.5 | [infinite-language.vsix](https://github.com/KBRDevUz/infinite/releases/download/cursor.0.2.5/infinite-language.vsix) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/cursor.0.2.5/infinite-language.vsix.sha256) |
| VSCodium · vscodium.0.2.5 | [infinite-language.vsix](https://github.com/KBRDevUz/infinite/releases/download/vscodium.0.2.5/infinite-language.vsix) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vscodium.0.2.5/infinite-language.vsix.sha256) |
| Sublime Text · sublime.0.1.3 | [Infinite.sublime-package](https://github.com/KBRDevUz/infinite/releases/download/sublime.0.1.3/Infinite.sublime-package) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/sublime.0.1.3/Infinite.sublime-package.sha256) |
| Vim · vim.0.1.3 | [infinite-vim.zip](https://github.com/KBRDevUz/infinite/releases/download/vim.0.1.3/infinite-vim.zip) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vim.0.1.3/infinite-vim.zip.sha256) |
| Neovim · nvim.0.1.3 | [infinite-neovim.zip](https://github.com/KBRDevUz/infinite/releases/download/nvim.0.1.3/infinite-neovim.zip) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/nvim.0.1.3/infinite-neovim.zip.sha256) |
| Emacs · emacs.0.1.3 | [infinite-mode.el](https://github.com/KBRDevUz/infinite/releases/download/emacs.0.1.3/infinite-mode.el) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/emacs.0.1.3/infinite-mode.el.sha256) |
| Notepad++ · notepadpp.0.1.3 | [infinite-udl.xml](https://github.com/KBRDevUz/infinite/releases/download/notepadpp.0.1.3/infinite-udl.xml) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/notepadpp.0.1.3/infinite-udl.xml.sha256) |

[DEVELOPER_TOOLS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DEVELOPER_TOOLS.md) · [STATE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STATE.md)

## Cheklovlar va xavfsizlik

Ishonchli kod, kutubxona va UI ishlating. Resurs chegarasi xavfsiz sandbox emas; native dasturlar host ruxsatlari bilan ishlaydi. FS/FFI ko‘prigi oshkor va ishonchli muhit uchun. Production ko‘p foydalanuvchili xizmat, mobile/WASM SDK va to‘liq ownership/lifetime tekshiruvi yo‘q. Native widget va editor GUI qo‘shimcha interaktiv accessibility va moslik sinoviga muhtoj. Uninstall ro‘yxatga olinmagan loyiha hamda private state’ni saqlaydi. MIT foydalanish, o‘zgartirish va tarqatishga bildirishnoma bilan ruxsat beradi; kafolat yo‘q. Native layout chegaralar va ustma-ust chiqishni tekshiradi. Linux GTK3/displey talab qiladi. Linux namespace chegaralari kuchaytirildi, ammo auditlangan production sandbox emas. Imzo yo‘q; to‘liq unboxed optimizator va alpha.1 bilan to‘liq moslik kafolatlanmagan.

~~~sh
inf cache prune
inf diagnostics prune
~~~

[RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## Relizlar tarixi

- [v0.1.0-alpha.2.1.8](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.8)
- [v0.1.0-alpha.2](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2)
- [v0.1.0-alpha.2.1](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1)
- [v0.1.0-alpha.2.1.1](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.1)
- [v0.1.0-alpha.2.1.2](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.2)
- [v0.1.0-alpha.2.1.3](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.3)
- [v0.1.0-alpha.2.1.4](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.4)
- [v0.1.0-alpha.2.1.5](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.5)
- [v0.1.0-alpha.2.1.6](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.6)
- [v0.1.0-alpha.2.1.7](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.7)

## To‘liq texnik ma’lumotnoma

[API (426)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md) · [Spec](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [MIT](https://github.com/KBRDevUz/infinite/blob/main/LICENSE)
