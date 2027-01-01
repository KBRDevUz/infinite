# INFINITE — بداية سريعة

INFINITE لغة برمجة وأدوات تجريبية مبنية بلغة Rust للتعلّم والحساب العلمي والأدوات والتطبيقات المحلية الصغيرة. تتضمن فحصاً ساكناً ومحركات تنفيذ متعددة ومكتبة علمية. قد تتغير إصدارات alpha؛ شغّل الشفرة المحلية الموثوقة فقط. تغيير غير متوافق لامتداد المصدر: .infy هو الأساسي و.infinite مكافئ له، ويُرفض .inf. أعد تسمية الملفات وحدّث entry في inf.toml. يستخدم Alpha 2.1.1 المنشور الصيغة القديمة.

نزّل برنامج التثبيت وملف SHA-256 من الإصدار نفسه وقارن البصمة قبل التشغيل. Windows x64: C:\infinite و infinite.cmd و uninstall.exe؛ Linux x64 و macOS Apple Silicon: ~/.local/share/infinite و infinite.sh و uninstall. قد يلزم chmod +x على Unix. أغلق برامج INFINITE ثم وافق على استبدال الملفات المُدارة في المثبت الجديد. التحديث الصامت: --yes --upgrade --lang ar --no-editor. عند الانقطاع أغلق عمليات التثبيت الأخرى وشغّل --yes --recover --lang ar. لا تُستبدل الملفات غير المُدارة. اختر لغة توثيق واحدة؛ تثبيت VSIX لـ VS Code أو VSCodium أو Cursor بعد موافقتك فقط. الوضع الصامت: --yes --lang ar --no-editor. واجهة Linux الأصلية تحتاج GTK3 وشاشة. المثبتات غير موقعة وmacOS غير موثق رسمياً؛ التزم بسياسة النظام. يتضمن Alpha.2.1.1 عشرة أدلة كاملة ودليل بدء يابانياً. تُحفظ اللغة للإزالة؛ تحديث الإضافة يحتاج موافقة منفصلة. شغّل أوامر examples/ من جذر المستودع أو الأدوات المثبتة وأنشئ مشاريعك خارجه. اختر مجلد التثبيت عبر --dir PATH. يستخدم Windows مجلد Programs للمستخدم افتراضياً ويتعرف على التثبيت المُدار القديم C:\infinite. ثمانية إصدارات مستقلة لـ VS Code وCursor وVSCodium وSublime Text وVim وNeovim وEmacs وNotepad++. لا ينزّل المثبت إلا الحزمة الموافق عليها ببصمة مثبتة؛ الثلاثة الأولى عبر VSIX CLI والباقي يدوياً. Alpha.2.1.3: يفتح setup وuninstall واجهة INFINITE الأصلية بدلاً من المتصفح. --gui --web-gui وضع التوافق؛ يتطلب Linux GTK3 وسطح مكتب. التثبيت والإزالة في نافذة واحدة للغة والمسار والمراجعة والتقدم والنتيجة؛ التقدم يعكس المراحل المكتملة والإغلاق لا يقطع المعاملة المدارة.

| OS | تنزيل | قيم التحقق |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.5/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.5/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.5/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.5/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.5/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.5/infinite-macos-arm64.command.sha256) |

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

inf shell يبقى بعد خطأ الأمر؛ pwd وcd وexit. doctor يفحص الأدوات وinspect يعرض تحويلات IR وverify يقارن AST/raw/optimized وnative الاختياري. debug نقاط توقف وخطوات؛ Python LSP اختياري وVSIX غير منشور في Marketplace. الحالة: Windows %LOCALAPPDATA%\INFINITE-data؛ Linux $XDG_STATE_HOME/infinite أو ~/.local/state/infinite؛ macOS ~/Library/Application Support/INFINITE. التخزين online/offline/refresh/off ببصمات دقيقة، هدف 64 MiB/256 كائناً بلا ملفات تنفيذية. تقارير محلية تحذف نص panic؛ Windows minidump اختياري صراحة وقد يتضمن بيانات خاصة. لا قياس عن بعد؛ الإزالة تحفظ الحالة. أيقونات INFINITE جديدة للملف والإضافة، وتلوين الصيغة، وسمتان فاتحة وداكنة، ومقاطع برمجية. انتقال إلى التعريف وإكمال معجمي بحسب النطاق وتلميحات التوقيع والرموز وفحص المشاريع وأوامر مترجم صريحة. ثمانية إصدارات مستقلة لـ VS Code وCursor وVSCodium وSublime Text وVim وNeovim وEmacs وNotepad++. لا ينزّل المثبت إلا الحزمة الموافق عليها ببصمة مثبتة؛ الثلاثة الأولى عبر VSIX CLI والباقي يدوياً. استخدم inf update check وinf update download EXISTING-DIRECTORY وinf menu. تنزيل متحقق منه دون تشغيل تلقائي؛ حركة برايل ملونة في الطرفية التفاعلية فقط. بحث البوابة المترجم بلوحة المفاتيح يجد الصفحات وفئات UI و28 مكتبة. يضيف VSIX بناء تطبيق سطح المكتب وتضيف المحررات المدعومة أدوات IR.

[التوثيق](GUIDE.md) · [New — الجديد](NEW.md) · [الأنظمة الموجودة](SYSTEMS.md)
