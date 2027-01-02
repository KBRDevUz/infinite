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

[New — Yangiliklar](NEW.md) · [Hujjatlar](GUIDE.md)
