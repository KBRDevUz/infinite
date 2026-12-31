# INFINITE — بداية سريعة

INFINITE لغة برمجة وأدوات تجريبية مبنية بلغة Rust للتعلّم والحساب العلمي والأدوات والتطبيقات المحلية الصغيرة. تتضمن فحصاً ساكناً ومحركات تنفيذ متعددة ومكتبة علمية. قد تتغير إصدارات alpha؛ شغّل الشفرة المحلية الموثوقة فقط.

نزّل برنامج التثبيت وملف SHA-256 من الإصدار نفسه وقارن البصمة قبل التشغيل. Windows x64: C:\infinite و infinite.cmd و uninstall.exe؛ Linux x64 و macOS Apple Silicon: ~/.local/share/infinite و infinite.sh و uninstall. قد يلزم chmod +x على Unix. أزل الإصدار المُدار السابق أولاً. اختر لغة توثيق واحدة؛ تثبيت VSIX لـ VS Code أو VSCodium أو Cursor بعد موافقتك فقط. الوضع الصامت: --yes --lang ar --no-editor. واجهة Linux الأصلية تحتاج GTK3 وشاشة. المثبتات غير موقعة وmacOS غير موثق رسمياً؛ التزم بسياسة النظام. تحتوي مثبتات alpha.2 المنشورة على أدلة البدء السابقة؛ الأدلة الموسعة بعشر لغات متوفرة على الويب وفي بناء المثبتات اللاحق. شغّل أوامر examples/ من جذر المستودع أو الأدوات المثبتة وأنشئ مشاريعك خارجه.

| OS | تنزيل | قيم التحقق |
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

inf shell يبقى بعد خطأ الأمر؛ pwd وcd وexit. doctor يفحص الأدوات وinspect يعرض تحويلات IR وverify يقارن AST/raw/optimized وnative الاختياري. debug نقاط توقف وخطوات؛ Python LSP اختياري وVSIX غير منشور في Marketplace. الحالة: Windows %LOCALAPPDATA%\INFINITE-data؛ Linux $XDG_STATE_HOME/infinite أو ~/.local/state/infinite؛ macOS ~/Library/Application Support/INFINITE. التخزين online/offline/refresh/off ببصمات دقيقة، هدف 64 MiB/256 كائناً بلا ملفات تنفيذية. تقارير محلية تحذف نص panic؛ Windows minidump اختياري صراحة وقد يتضمن بيانات خاصة. لا قياس عن بعد؛ الإزالة تحفظ الحالة.

[التوثيق](GUIDE.md) · [New — الجديد](NEW.md) · [الأنظمة الموجودة](SYSTEMS.md)
