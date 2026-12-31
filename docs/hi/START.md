# INFINITE — त्वरित शुरुआत

INFINITE Rust में बनी प्रयोगात्मक प्रोग्रामिंग भाषा और टूलचेन है। सीखने, वैज्ञानिक गणना, स्थानीय टूल और छोटे ऐप के लिए स्थैतिक जाँच, कई निष्पादन इंजन और वैज्ञानिक लाइब्रेरी उपलब्ध हैं। Alpha संस्करण बदल सकते हैं; केवल विश्वसनीय स्थानीय कोड चलाएँ।

एक ही रिलीज़ से इंस्टॉलर और SHA-256 डाउनलोड करें और चलाने से पहले हैश मिलाएँ। Windows x64: C:\infinite, infinite.cmd और uninstall.exe; Linux x64 और macOS Apple Silicon: ~/.local/share/infinite, infinite.sh और uninstall। Unix पर chmod +x आवश्यक हो सकता है। पुराना प्रबंधित संस्करण पहले हटाएँ। एक दस्तावेज़ भाषा चुनें; VS Code, VSCodium या Cursor VSIX केवल सहमति से। बिना संवाद: --yes --lang hi --no-editor। Linux नेटिव UI के लिए GTK3 और डिस्प्ले। इंस्टॉलर हस्ताक्षरित नहीं, macOS notarized नहीं; OS सुरक्षा नियम मानें। प्रकाशित alpha.2 इंस्टॉलर में पुराने शुरुआती गाइड हैं; दस भाषाओं के विस्तृत मैनुअल ऑनलाइन और बाद के इंस्टॉलर बिल्ड में हैं। examples/ कमांड repo या इंस्टॉल टूलचेन रूट से चलाएँ; निजी प्रोजेक्ट बाहर बनाएँ।

| OS | डाउनलोड | चेकसम |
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

inf shell त्रुटि के बाद भी खुला रहता है; pwd, cd, exit। doctor टूल जाँचता है, inspect IR बदलाव, verify AST/raw/optimized और वैकल्पिक native की तुलना। debug breakpoint/step; Python LSP वैकल्पिक, VSIX Marketplace पर नहीं। State: Windows %LOCALAPPDATA%\INFINITE-data; Linux $XDG_STATE_HOME/infinite या ~/.local/state/infinite; macOS ~/Library/Application Support/INFINITE। Cache online/offline/refresh/off सटीक हैश, लक्ष्य 64 MiB/256 वस्तु, executable नहीं। स्थानीय रिपोर्ट panic सामग्री हटाती हैं; Windows minidump स्पष्ट opt-in और निजी डेटा हो सकता है। टेलीमेट्री नहीं; uninstall state बचाता है।

[दस्तावेज़](GUIDE.md) · [New — नई सुविधाएँ](NEW.md) · [मौजूदा सिस्टम](SYSTEMS.md)
