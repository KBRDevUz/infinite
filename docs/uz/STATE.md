# Kesh, crashdumps va diagnostika

Windows dasturi C:\infinite papkasiga o‘rnatiladi. Kesh va diagnostika fayllari
esa o‘rnatish fayllaridan ajratiladi: Windows'da %LOCALAPPDATA%\INFINITE-data,
Linux'da $XDG_STATE_HOME/infinite yoki ~/.local/state/infinite, macOS'da
~/Library/Application Support/INFINITE. INFINITE_STATE_DIR orqali alohida
absolyut manzilni tanlash mumkin. Setup cache/ va crashdumps/ papkalarini yaratadi.
Uninstall ularni o‘chirmaydi.

```sh
inf paths --init
inf cache status
inf cache list
inf cache verify
inf cache prune
inf cache clear --yes
inf diagnostics status
inf diagnostics report
inf diagnostics list
inf diagnostics prune
inf diagnostics clear --yes
```

Kesh har foydalanishda mustaqil berilgan SHA-256 ni tekshiradi. Buzilgan fayl,
noto‘g‘ri xesh yoki yetishmayotgan paket oflayn rejimda ishlatilmaydi.
INFINITE_CACHE_MODE=offline tarmoqka chiqmaydi; online odatiy rejim, refresh
qayta HTTPS yuklaydi, off keshni o‘chiradi. Kesh 1 MiB obyekt, 64 MiB va
256 obyekt chegaralariga mo‘ljallangan; 30 kundan eski obyektlar prune orqali
tozalanadi. Begona fayllar hamda havolalar o‘chirilmaydi.

Crash matnida versiya, platforma, vaqt, PID va Rust panic joyi yoziladi.
Maxfiy tokenlar, muhit o‘zgaruvchilari, dastur matni va panic xabari saqlanmaydi.
INFINITE_CRASH_REPORTS=0 avtomatik hisobotni to‘xtatadi.
Windows uchun `inf diagnostics dump --consent` joriy INFINITE jarayonining
haqiqiy MiniDumpNormal xotira faylini yaratadi. Xotira fayli maxfiy ma’lumot
saqlashi mumkin; tekshirmasdan ulashmang. INFINITE_MINIDUMP=1 panic paytida
xotira snapshotiga aniq rozilik bildiradi. Linux/macOS'da hozircha matnli
hisobot va nazorat qilingan jarayon chiqish holati mavjud, OS core dump
avtomatik yaratilmaydi. Crashdumps avtomatik hech qayerga yuborilmaydi.

```sh
inf inspect examples/advanced.infy
inf verify examples/native_full.infy --native
inf supervise examples/hello.infy
inf shell
```

verify AST, IR, optimallashtirilgan IR va tanlansa native natijalarini
baytma-bayt solishtiradi. inspect haqiqiy optimizator statistikasini ko‘rsatadi.
Terminal har buyruqni alohida jarayonda bajaradi, pwd/cd/exit buyruqlari
saqlanadi. Xato sabab terminal yopilmaydi. Bu tizim xavfsiz sandbox emas.
