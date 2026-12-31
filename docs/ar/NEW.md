# INFINITE

## New — الجديد — v0.1.0-alpha.2.1.1

- بناء لقطة مشروع متحققة: inf build-project demo -o demo-build --profile release --backend native؛ يتحقق inf verify-build demo-build من الملف. يمكن تحديد debug وdirect/Rust صراحة.
- ثماني مكتبات مصدرية بلغة INFINITE: buildx وvalidatex وalgox وtimex وbudgetx وgeometryx وlayoutx وlogx؛ المجموع 28.
- اختر مجلد التثبيت عبر --dir PATH. يستخدم Windows مجلد Programs للمستخدم افتراضياً ويتعرف على التثبيت المُدار القديم C:\infinite.
- ثمانية إصدارات مستقلة لـ VS Code وCursor وVSCodium وSublime Text وVim وNeovim وEmacs وNotepad++. لا ينزّل المثبت إلا الحزمة الموافق عليها ببصمة مثبتة؛ الثلاثة الأولى عبر VSIX CLI والباقي يدوياً.
- استخدم inf update check وinf update download EXISTING-DIRECTORY وinf menu. تنزيل متحقق منه دون تشغيل تلقائي؛ حركة برايل ملونة في الطرفية التفاعلية فقط.
- يفحص التخطيط الحدود والتداخل؛ يتطلب Linux GTK3 وشاشة. قيود العزل الإضافية ليست صندوقاً إنتاجياً مدققاً. التوزيع غير موقّع ولا ضمان للتحسين unboxed الكامل أو توافق alpha.1.

[الأنظمة الموجودة](SYSTEMS.md) · [سجل الإصدارات](https://github.com/KBRDevUz/infinite/releases)
