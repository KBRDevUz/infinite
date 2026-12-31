# INFINITE ∞

**لغة أصلية ذات أنواع محددة. من الشفرة المصدرية إلى التنفيذ الأصلي.**

INFINITE لغة برمجة وأدوات تجريبية مبنية بلغة Rust للتعلّم والحساب العلمي والأدوات والتطبيقات المحلية الصغيرة. تتضمن فحصاً ساكناً ومحركات تنفيذ متعددة ومكتبة علمية. قد تتغير إصدارات alpha؛ شغّل الشفرة المحلية الموثوقة فقط.

**v0.1.0-alpha.2.1.1 · إصدار غير مستقر**

[![ تنزيل Windows x64 ](https://img.shields.io/badge/Windows%20x64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.1/infinite-windows-x64-setup.exe)
[![ تنزيل Linux x64 ](https://img.shields.io/badge/Linux%20x64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.1/infinite-linux-x64.run)
[![ تنزيل macOS ARM64 ](https://img.shields.io/badge/macOS%20ARM64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.1/infinite-macos-arm64.command)

| OS | تنزيل | قيم التحقق |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.1/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.1/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.1/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.1/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.1/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.1/infinite-macos-arm64.command.sha256) |

[كل الإصدارات](https://github.com/KBRDevUz/infinite/releases) · [Star على GitHub](https://github.com/KBRDevUz/infinite) · [الترخيص](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [الإبلاغ عن مشكلة](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — الجديد — v0.1.0-alpha.2.1.1

- بناء لقطة مشروع متحققة: inf build-project demo -o demo-build --profile release --backend native؛ يتحقق inf verify-build demo-build من الملف. يمكن تحديد debug وdirect/Rust صراحة.
- ثماني مكتبات مصدرية بلغة INFINITE: buildx وvalidatex وalgox وtimex وbudgetx وgeometryx وlayoutx وlogx؛ المجموع 28.
- اختر مجلد التثبيت عبر --dir PATH. يستخدم Windows مجلد Programs للمستخدم افتراضياً ويتعرف على التثبيت المُدار القديم C:\infinite.
- ثمانية إصدارات مستقلة لـ VS Code وCursor وVSCodium وSublime Text وVim وNeovim وEmacs وNotepad++. لا ينزّل المثبت إلا الحزمة الموافق عليها ببصمة مثبتة؛ الثلاثة الأولى عبر VSIX CLI والباقي يدوياً.
- استخدم inf update check وinf update download EXISTING-DIRECTORY وinf menu. تنزيل متحقق منه دون تشغيل تلقائي؛ حركة برايل ملونة في الطرفية التفاعلية فقط.
- يفحص التخطيط الحدود والتداخل؛ يتطلب Linux GTK3 وشاشة. قيود العزل الإضافية ليست صندوقاً إنتاجياً مدققاً. التوزيع غير موقّع ولا ضمان للتحسين unboxed الكامل أو توافق alpha.1.

## الأنظمة الموجودة

- فحص ساكن وحساب مفحوص وتعميم صريح ودلالات القيم وmove-flow.
- AST محدود وVM مكدس وIR محسن وRust AOT وحزم .infapp صغيرة.
- مكتبة علمية وحزم محلية وملفات قفل وفهارس HTTPS ببصمات مثبتة.
- موارد ويب محلية وخادم بأنواع ومصحح وإضافة VS Code وLSP وقدرات مضيف صريحة.

### v0.1.0-alpha.2

- AOT أصلي للمضيف لكل الأنواع المحسوسة عبر ABI مفحوص بلا مترجم Rust وقت التشغيل.
- شفرة آلية قياسية مستقلة ELF64 وPE32+ وMach-O Apple Silicon؛ بقيت VM وRust AOT.
- نماذج Win32 وGTK3 وAppKit بأحداث معاملات وتكيف عرض دون Python/HTTP.
- مثبتات مباشرة ولغة توثيق واحدة وVSIX غير متصل بالموافقة وإزالة مدارة.
- Shell مستمر بعمليات منفصلة وفحص IR ومقارنة AST/VM/native وتشخيص محلي منقح.
- تخزين مؤقت غير متصل ببصمات مثبتة وثماني مكتبات إضافية (20 إجمالاً)؛ حفظ الحالة بعد الإزالة.

### v0.1.0-alpha.2.1

- واجهة التثبيت والإزالة بإحدى عشرة لغة، مع إجابات تأكيد محلية ومسارات مقروءة.
- تحديث وإصلاح صريحان للملفات المُدارة في مكانها، ونسخ احتياطي مرحلي وتراجع واسترداد التحديث المنقطع، مع حفظ المشاريع والحالة الخاصة.
- إزالة تكرار أسماء Cursor البديلة؛ تحديث الإضافة بالموافقة باستخدام --force ومدة محدودة ونتائج مترجمة.
- أيقونات INFINITE جديدة للملف والإضافة، وتلوين الصيغة، وسمتان فاتحة وداكنة، ومقاطع برمجية.
- انتقال إلى التعريف وإكمال معجمي بحسب النطاق وتلميحات التوقيع والرموز وفحص المشاريع وأوامر مترجم صريحة.

## بداية سريعة

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## التوثيق

- [بداية سريعة](START.md)
- [التوثيق — التثبيت والإزالة / اللغة والأنواع / المحركات والبناء الأصلي](GUIDE.md)
- [New — الجديد](NEW.md)
- [الأنظمة الموجودة](SYSTEMS.md)
- [المرجع التقني الكامل (English, 426 API)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)
- [سجل الإصدارات](https://github.com/KBRDevUz/infinite/releases)

## الترخيص

[MIT License](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) © 2026 KBRDevUz and INFINITE contributors.
