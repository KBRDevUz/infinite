# INFINITE kutubxonalari

Desktop o‘rnatgichida kutubxonalar katalogi bor. Kerakli kod alohida yuklanadi.
Studio brauzerda o‘z nusxasidan foydalanadi. Oddiy ichki funksiyalar uchun
qo‘shimcha yuklash kerak emas.

demo.infy faylida kerakli kutubxonalarni funksiyalardan oldin yozing.

```infy
use geomx;
use text;
fn main() {
    print(geomx.rectangle_area(3.0, 4.0));
    print(text.is_blank(" "));
}
```

```sh
inf lib deps demo.infy
inf lib sync demo.infy
inf run demo.infy
```

Birinchi buyruq yetishmayotgan kutubxonalarni ko‘rsatadi. Ikkinchisi faqat
yetishmayotganlarini yuklaydi. Uzilib qolsa, yana shu buyruqni bajaring.
Uchinchi buyruq dasturni ishga tushiradi. Dastur o‘zi internetdan kod olmaydi.

| Buyruq | Natija |
|---|---|
| `inf lib list` | Nom, katalog versiyasi va o‘rnatilgan versiya |
| `inf lib install geomx` | Bitta kutubxonani o‘rnatadi |
| `inf lib verify geomx` | Manifest va kodning SHA-256 qiymatlarini tekshiradi |
| `inf lib update geomx` | Katalog versiyasiga yangilaydi yoki buzilgan nusxani tiklaydi |

Yangiroq versiya uchun GitHub Pages katalogidan `inf lib update NOM VERSIYA INDEX_SHA256`
ko‘rinishidagi tayyor buyruqni oling. Faqat ishonchli katalog xeshidan foydalaning.
Kesh tozalansa ham o‘rnatilgan kutubxonalar saqlanadi. Tarmoqsiz ishlash uchun
INFINITE_CACHE_MODE qiymatini offline qilib belgilang.

Manifestli loyihaga nusxa qo‘shish uchun o‘rnatishdan so‘ng `inf pkg builtin demo geomx`
va `inf lock demo` buyruqlarini bajaring. Umumiy kutubxona yangilansa ham loyiha
ichidagi nusxa o‘zgarishsiz qoladi.
