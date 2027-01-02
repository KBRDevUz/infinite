# INFINITE — التوثيق

INFINITE لغة برمجة وأدوات تجريبية مبنية بلغة Rust للتعلّم والحساب العلمي والأدوات والتطبيقات المحلية الصغيرة. تتضمن فحصاً ساكناً ومحركات تنفيذ متعددة ومكتبة علمية. قد تتغير إصدارات alpha؛ شغّل الشفرة المحلية الموثوقة فقط. تغيير غير متوافق لامتداد المصدر: .infy هو الأساسي و.infinite مكافئ له، ويُرفض .inf. أعد تسمية الملفات وحدّث entry في inf.toml. يستخدم Alpha 2.1.1 المنشور الصيغة القديمة.

[كل الإصدارات](https://github.com/KBRDevUz/infinite/releases) · [Star على GitHub](https://github.com/KBRDevUz/infinite) · [الترخيص](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [الإبلاغ عن مشكلة](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — الجديد — v0.1.0-alpha.2.1.8

- اختيار التاريخ والوقت في Windows وتمرير النص والشارات الدلالية والحركات بمظهر موحد.
- مقارنة 52 مثالًا من الكتالوج بلقطات أصلية وويب وفحص المثبت والمشغل المشترك.
- يشترك Studio والبناء المستقل في تخطيط inline مضغوط ورموز مظهر UILibs.
- تطبيق uilab.exe مستقل مترجم بواسطة INFINITE، يضم مجموعات مكونات UI Kit الأصلية الـ52 وأمثلة تفاعلية.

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

### v0.1.0-alpha.2.1.1

- بناء لقطة مشروع متحققة: inf build-project demo -o demo-build --profile release --backend native؛ يتحقق inf verify-build demo-build من الملف. يمكن تحديد debug وdirect/Rust صراحة.
- ثماني مكتبات مصدرية بلغة INFINITE: buildx وvalidatex وalgox وtimex وbudgetx وgeometryx وlayoutx وlogx؛ المجموع 28.
- اختر مجلد التثبيت عبر --dir PATH. يستخدم Windows مجلد Programs للمستخدم افتراضياً ويتعرف على التثبيت المُدار القديم C:\infinite.
- ثمانية إصدارات مستقلة لـ VS Code وCursor وVSCodium وSublime Text وVim وNeovim وEmacs وNotepad++. لا ينزّل المثبت إلا الحزمة الموافق عليها ببصمة مثبتة؛ الثلاثة الأولى عبر VSIX CLI والباقي يدوياً.
- استخدم inf update check وinf update download EXISTING-DIRECTORY وinf menu. تنزيل متحقق منه دون تشغيل تلقائي؛ حركة برايل ملونة في الطرفية التفاعلية فقط.
- يفحص التخطيط الحدود والتداخل؛ يتطلب Linux GTK3 وشاشة. قيود العزل الإضافية ليست صندوقاً إنتاجياً مدققاً. التوزيع غير موقّع ولا ضمان للتحسين unboxed الكامل أو توافق alpha.1.

### v0.1.0-alpha.2.1.2

- تغيير غير متوافق لامتداد المصدر: .infy هو الأساسي و.infinite مكافئ له، ويُرفض .inf. أعد تسمية الملفات وحدّث entry في inf.toml. يستخدم Alpha 2.1.1 المنشور الصيغة القديمة.
- INFINITE UI 1.2: بدائل HTML القديمة الآمنة، SVG/MathML أصلية، أمثلة HTML/CSS/INFINITE، معرض بعمودين، شريط قابل لتغيير العرض، تقويم مترجم، نموذج محادثة صوتية وملفات وأيقونات علامات مرخصة.
- INFINITE UI 1.4–1.5: سبعة عشر فهرساً قابلاً للبحث، وخمسون مثالاً تفاعلياً، وثماني حركات، وبوابة بعشر لغات ومثبت وإزالة رسومية بإحدى عشرة لغة.
- شعارات ثمانية محررات في البوابة والمثبت. يضيف VSIX 0.2.4 المراجع المحلية وإبراز المواضع وطي الكتل وتشغيل وفحص IR والمقتطفات؛ تحسن إضافات 0.1.2 الأخرى الصياغة والتكامل الصريح مع CLI.

### v0.1.0-alpha.2.1.3

- تستخدم تطبيقات Windows وLinux وmacOS الأصلية مضيفاً أصغر وعناصر ثابتة، دون rustc أو متصفح عند التشغيل.
- ثلاثة تطبيقات أصلية: Calculator وBlock Shift وTyping Practice مع مصدر INFINITE وSHA-256 واختبارات العناصر والسلوك.
- تثبيت وإزالة أصليان مع اللغة والمسار والتأكيد الصريح وموافقة المحررات؛ معالج المتصفح اختياري.
- 39 مثالاً أصلياً و50 سجل توافق مع الحفاظ على CSS للويب وقيم تصميم Rust المشتركة.
- التثبيت والإزالة في نافذة واحدة للغة والمسار والمراجعة والتقدم والنتيجة؛ التقدم يعكس المراحل المكتملة والإغلاق لا يقطع المعاملة المدارة.
- بحث البوابة المترجم بلوحة المفاتيح يجد الصفحات وفئات UI و28 مكتبة. يضيف VSIX بناء تطبيق سطح المكتب وتضيف المحررات المدعومة أدوات IR.
- تخزين مؤقت لاستدعاءات VM وتقارير مراحل البناء؛ تأكيد مستقل عند صمت المترجم الخارجي وليس مراقب حرارة.

### v0.1.0-alpha.2.1.4

- بطاقات مستقلة الارتفاع وتحسين إدخال الأرقام والرأس والتذييل والبحث عن المكونات.
- شجرة مشروع وسير عمل تفاعليان مع كود ويب قابل للتنزيل وأمثلة أصلية جزئية.
- تعيد الجلسة الأصلية استخدام العرض المتحقق منه عند تغير الحالة الداخلية دون تغير العرض.
- إصلاح Calculator وBlock Shift وTyping Practice؛ أرشيفات مستقلة لنظام Windows x64 وLinux x64 وmacOS Apple Silicon.
- يستخدم مثبت Windows ومزيل التثبيت النظام الرسومي دون طرفية منفصلة مع عمليات مساعدة مخفية ومراحل محلية مدمجة وإعادة رسم مخزنة مؤقتًا.

### v0.1.0-alpha.2.1.5

- تتضمن عناصر UI Kit البالغ عددها 52 أمثلة أصلية لاختيار الملفات والساعة والوسائط المحلية. يوضح كل مثال فروق المنصات.
- يستورد Studio 0.3 الشفرة وملف native.conf. يدعم المحول مجموعات محددات CSS وتسميات النماذج وشروح ruby.

### v0.1.0-alpha.2.1.6

- صفحتان منفصلتان للاستوديو والمترجم مع تلوين الصياغة ونقل الشفرة. يدعم المترجم 128 KiB ومحددات العناصر المتداخلة.
- تعرض الأمثلة الأصلية حدود SVG وصيغ MathML ولوحات محلية. يتطلب تشغيل الملفات المحددة تثبيت ffplay.

### v0.1.0-alpha.2.1.7

- يشغّل Studio Run تطبيقات الطرفية والتطبيقات التفاعلية محليًا ويدعم المترجم حلقات for ودوال الأعداد الصحيحة في JavaScript.
- يستنتج inf ui-config الأحداث وتدعم الواجهة 64 إجراء و256 عنصرًا مع الألوان والظلال.
- استورد المكتبات باستخدام use. أضفنا 30 حزمة وأزلنا الدوال غير المستخدمة عند البناء.

## بداية سريعة

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## التثبيت والإزالة

نزّل برنامج التثبيت وملف SHA-256 من الإصدار نفسه وقارن البصمة قبل التشغيل. Windows x64: C:\infinite و infinite.cmd و uninstall.exe؛ Linux x64 و macOS Apple Silicon: ~/.local/share/infinite و infinite.sh و uninstall. قد يلزم chmod +x على Unix. أغلق برامج INFINITE ثم وافق على استبدال الملفات المُدارة في المثبت الجديد. التحديث الصامت: --yes --upgrade --lang ar --no-editor. عند الانقطاع أغلق عمليات التثبيت الأخرى وشغّل --yes --recover --lang ar. لا تُستبدل الملفات غير المُدارة. اختر لغة توثيق واحدة؛ تثبيت VSIX لـ VS Code أو VSCodium أو Cursor بعد موافقتك فقط. الوضع الصامت: --yes --lang ar --no-editor. واجهة Linux الأصلية تحتاج GTK3 وشاشة. المثبتات غير موقعة وmacOS غير موثق رسمياً؛ التزم بسياسة النظام. يتضمن Alpha.2.1.1 عشرة أدلة كاملة ودليل بدء يابانياً. تُحفظ اللغة للإزالة؛ تحديث الإضافة يحتاج موافقة منفصلة. شغّل أوامر examples/ من جذر المستودع أو الأدوات المثبتة وأنشئ مشاريعك خارجه. اختر مجلد التثبيت عبر --dir PATH. يستخدم Windows مجلد Programs للمستخدم افتراضياً ويتعرف على التثبيت المُدار القديم C:\infinite. ثمانية إصدارات مستقلة لـ VS Code وCursor وVSCodium وSublime Text وVim وNeovim وEmacs وNotepad++. لا ينزّل المثبت إلا الحزمة الموافق عليها ببصمة مثبتة؛ الثلاثة الأولى عبر VSIX CLI والباقي يدوياً. Alpha.2.1.3: يفتح setup وuninstall واجهة INFINITE الأصلية بدلاً من المتصفح. --gui --web-gui وضع التوافق؛ يتطلب Linux GTK3 وسطح مكتب. التثبيت والإزالة في نافذة واحدة للغة والمسار والمراجعة والتقدم والنتيجة؛ التقدم يعكس المراحل المكتملة والإغلاق لا يقطع المعاملة المدارة.

| OS | تنزيل | قيم التحقق |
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

## اللغة والأنواع

كل برنامج تنفيذي يحتوي fn main() واحدة بلا معاملات. let غير قابل للتعديل وlet mut قابل للتعديل؛ دوال ذات أنواع واستدعاء ذاتي وif/else وwhile وفاصلة منقوطة. int عدد i64 مفحوص، float محدود binary64، string UTF-8، bool منطقي، floats متجه، unit للإرجاع فقط. التحويلات صريحة؛ bigint وdecimal وrational وcomplex وmatrix ومصفوفات وسجلات اسمية. تعميم صريح مثل identity::&lt;int&gt;(42)؛ move يمنع استخدام المصدر حتى إعادة إسناده. ليس فاحص استعارة/عمر كاملاً. inf check لا ينفذ الشفرة وقد تظهر أخطاء وقت التشغيل.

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

## المحركات والبناء الأصلي

run مفسر AST، run-ir آلة مكدس مفحوصة، run-opt ينفذ IR المحسن؛ ir/ir-opt يعرضانه. build-native يولد تنفيذاً للمضيف عبر ABI قيم مفحوص لكل الأنواع المحسوسة بلا rustc، وليس unboxed بالكامل. build-direct لمجموعة int/bool/unit فقط: ELF64 Linux x64 وPE32+ Windows x64 وMach-O Apple Silicon مع SDK/linker محلي. build القديم يحتاج rustc. .infapp حزمة تطبيق محلي. لا يستبدل المخرجات الموجودة؛ استخدم .exe على Windows. تطبيقات INFINITE UI مستقلة على Windows وLinux تضم IR محسناً ومتحققاً وعناصر أصلية دون rustc أو Cargo أو متصفح لكل تطبيق. تستخدم تطبيقات Windows وLinux وmacOS الأصلية مضيفاً أصغر وعناصر ثابتة، دون rustc أو متصفح عند التشغيل. تخزين مؤقت لاستدعاءات VM وتقارير مراحل البناء؛ تأكيد مستقل عند صمت المترجم الخارجي وليس مراقب حرارة.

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

## الرياضيات والمكتبات

426 عملية مسماة: 405 توقيعات ثابتة في 25 نطاقاً و21 عملية مصفوفات عامة. stats وmatrix وbigint وdecimal وrational وcomplex وpoly وsignal وode وrobust وunits وgeometry وfinance. تجاوز int خطأ، float تقريبي، decimal مقياس محدود وتقريب half-even، rational كسر دقيق ضمن الحدود. المصفوفة حتى 128×128. للطرق العلمية حدود المجال والتقارب؛ تحقق بحالات معروفة. inf builtins والمرجع يقدمان التوقيعات والأمثلة الصحيحة والخاطئة.

~~~inf
fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(int.factorial(10));
    print(matrix.identity(2));
}
~~~

[STDLIB.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STDLIB.md) · [SCIENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/SCIENCE.md) · [REFERENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)

## المشاريع والحزم

inf new ينشئ inf.toml وinf.lock يسجل بصمات التبعيات الدقيقة. استدعاء alias.function وتحديث القفل عن قصد. 28 مكتبة مصدرية عبر pkg list وpkg builtin. الحزم البعيدة الورقية تحتاج HTTPS/curl وبصمتين SHA-256 للبيان والمصدر؛ البصمة لا تثبت هوية الناشر. لا سجل مركزي أو TOML عشوائي أو سكربتات أصلية أو حل SemVer تلقائي. احفظ المشاريع خارج مجلد التثبيت. بناء لقطة مشروع متحققة: inf build-project demo -o demo-build --profile release --backend native؛ يتحقق inf verify-build demo-build من الملف. يمكن تحديد debug وdirect/Rust صراحة. ثماني مكتبات مصدرية بلغة INFINITE: buildx وvalidatex وalgox وtimex وbudgetx وgeometryx وlayoutx وlogx؛ المجموع 28.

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

## سطح المكتب والويب والخادم

نماذج أصلية Win32 وGTK3 وAppKit بلا Python أو HTTP. أحداث ذات أنواع تتحقق من المدخلات وتتراجع عند الخطأ؛ شجرة محدودة للنص والمجموعات والأفعال والتقدم. ليست نظام عناصر وإتاحة كاملاً. ui-serve على loopback فقط مع bearer token عشوائي؛ HTML/CSS/SCSS/JS محلية موثوقة. web-build يحزم الموارد الثابتة. serve مسارات محلية معلنة ذات أنواع؛ POST يتطلب رمز بيئة. .infapp عارض مخرجات محلي لا خادم إنتاج أو محرك ألعاب. يجري تطوير مهايئات لاستضافة PHP المشتركة واستضافة Python. لا تعني وظائف الخلفية المحلية أن INFINITE يعمل على جميع الاستضافات.

~~~sh
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"
inf web-build examples/web/main.infy examples/web/app.css -o web-dist
inf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100
~~~

[APPLICATIONS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/APPLICATIONS.md) · [DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md)

## أدوات التطوير والتخزين المؤقت والتشخيص

inf shell يبقى بعد خطأ الأمر؛ pwd وcd وexit. doctor يفحص الأدوات وinspect يعرض تحويلات IR وverify يقارن AST/raw/optimized وnative الاختياري. debug نقاط توقف وخطوات؛ Python LSP اختياري وVSIX غير منشور في Marketplace. الحالة: Windows %LOCALAPPDATA%\INFINITE-data؛ Linux $XDG_STATE_HOME/infinite أو ~/.local/state/infinite؛ macOS ~/Library/Application Support/INFINITE. التخزين online/offline/refresh/off ببصمات دقيقة، هدف 64 MiB/256 كائناً بلا ملفات تنفيذية. تقارير محلية تحذف نص panic؛ Windows minidump اختياري صراحة وقد يتضمن بيانات خاصة. لا قياس عن بعد؛ الإزالة تحفظ الحالة. أيقونات INFINITE جديدة للملف والإضافة، وتلوين الصيغة، وسمتان فاتحة وداكنة، ومقاطع برمجية. انتقال إلى التعريف وإكمال معجمي بحسب النطاق وتلميحات التوقيع والرموز وفحص المشاريع وأوامر مترجم صريحة. ثمانية إصدارات مستقلة لـ VS Code وCursor وVSCodium وSublime Text وVim وNeovim وEmacs وNotepad++. لا ينزّل المثبت إلا الحزمة الموافق عليها ببصمة مثبتة؛ الثلاثة الأولى عبر VSIX CLI والباقي يدوياً. استخدم inf update check وinf update download EXISTING-DIRECTORY وinf menu. تنزيل متحقق منه دون تشغيل تلقائي؛ حركة برايل ملونة في الطرفية التفاعلية فقط. بحث البوابة المترجم بلوحة المفاتيح يجد الصفحات وفئات UI و28 مكتبة. يضيف VSIX بناء تطبيق سطح المكتب وتضيف المحررات المدعومة أدوات IR.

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

| Extension | تنزيل | SHA-256 |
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

## القيود والأمان

شغّل شفرة ومكتبات وواجهة موثوقة فقط. حدود الموارد ليست عزلاً أمنياً؛ البرامج الأصلية بصلاحيات المضيف. جسر FS/FFI صريح للمضيف الموثوق. لا خادم إنتاج متعدد المستخدمين أو SDK للهاتف/WASM أو فحص عمر كامل. تحتاج الإتاحة وواجهات المحررات اختباراً تفاعلياً إضافياً. الإزالة تحفظ المشاريع غير المسجلة والحالة. MIT يسمح بالاستخدام والتعديل والتوزيع مع الإشعار ودون ضمان. يفحص التخطيط الحدود والتداخل؛ يتطلب Linux GTK3 وشاشة. قيود العزل الإضافية ليست صندوقاً إنتاجياً مدققاً. التوزيع غير موقّع ولا ضمان للتحسين unboxed الكامل أو توافق alpha.1.

~~~sh
inf cache prune
inf diagnostics prune
~~~

[RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## سجل الإصدارات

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

## المرجع التقني الكامل

[API (426)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md) · [Spec](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [MIT](https://github.com/KBRDevUz/infinite/blob/main/LICENSE)
