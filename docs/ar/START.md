# INFINITE — التثبيت والبدء

افتح طرفية INFINITE أو أضف مجلد التثبيت إلى PATH. يثبت Windows في C:\infinite ويستخدم Linux/macOS المجلد المنزلي.

تثبت وثائق اللغة المختارة فقط. إضافة VSIX المتوافقة اختيارية وتتطلب موافقة المستخدم.

## إنشاء المشروع واختباره

```sh
inf version
inf new demo
inf check demo
inf run demo
inf run-ir demo
inf run-opt demo
inf build-native demo -o demo-native
inf pkg list
inf pkg builtin demo geomx
inf lock demo
```

لا يؤدي خطأ الأمر إلى إغلاق الطرفية. اكتب exit للخروج. لا يتطلب build-native مترجم rustc بخلاف Rust AOT القديم.

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

هذا إصدار تجريبي. شغّل الشفرة المحلية الموثوقة فقط؛ حدود الموارد ليست عزلاً أمنياً.
