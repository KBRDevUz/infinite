# INFINITE — त्वरित शुरुआत

INFINITE Rust में बनी प्रयोगात्मक प्रोग्रामिंग भाषा और टूलचेन है। सीखने, वैज्ञानिक गणना, स्थानीय टूल और छोटे ऐप के लिए स्थैतिक जाँच, कई निष्पादन इंजन और वैज्ञानिक लाइब्रेरी उपलब्ध हैं। Alpha संस्करण बदल सकते हैं; केवल विश्वसनीय स्थानीय कोड चलाएँ। स्रोत फ़ाइल एक्सटेंशन में असंगत बदलाव: .infy मुख्य है, .infinite समान है और .inf अस्वीकृत है। फ़ाइलों के नाम और inf.toml की entry बदलें। प्रकाशित Alpha 2.1.1 पुराना प्रारूप उपयोग करता है।

एक ही रिलीज़ से इंस्टॉलर और SHA-256 डाउनलोड करें और चलाने से पहले हैश मिलाएँ। Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd और uninstall.exe; Linux x64 और macOS Apple Silicon: ~/.local/share/infinite, infinite.sh और uninstall। Unix पर chmod +x आवश्यक हो सकता है। INFINITE के चल रहे प्रोग्राम बंद करें और नए इंस्टॉलर में प्रबंधित फ़ाइलों को बदलने की पुष्टि करें। मौन अपडेट: --yes --upgrade --lang hi --no-editor। रुकावट के बाद अन्य सेटअप बंद करें और --yes --recover --lang hi चलाएँ। अन्य फ़ाइलें अधिलेखित नहीं होतीं। एक दस्तावेज़ भाषा चुनें; VS Code, VSCodium या Cursor VSIX केवल सहमति से। बिना संवाद: --yes --lang hi --no-editor। Linux नेटिव UI के लिए GTK3 और डिस्प्ले। इंस्टॉलर हस्ताक्षरित नहीं, macOS notarized नहीं; OS सुरक्षा नियम मानें। Alpha.2.1.1 में दस पूर्ण मैनुअल और जापानी शुरुआती गाइड शामिल हैं। अनइंस्टॉल के लिए भाषा याद रहती है; एक्सटेंशन अपडेट को अलग अनुमति चाहिए। examples/ कमांड repo या इंस्टॉल टूलचेन रूट से चलाएँ; निजी प्रोजेक्ट बाहर बनाएँ। --dir PATH से स्थापना फ़ोल्डर चुनें। Windows में डिफ़ॉल्ट उपयोगकर्ता Programs फ़ोल्डर है और प्रबंधित पुराने C:\infinite को पहचानता है। VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs और Notepad++ के आठ अलग रिलीज़। सेटअप केवल सहमति और निर्धारित हैश वाला पैकेज डाउनलोड करता है; पहले तीन VSIX CLI से, बाकी मैन्युअल सक्रिय करें। Alpha.2.1.3: setup और uninstall नेटिव INFINITE UI खोलते हैं, ब्राउज़र नहीं। --gui --web-gui संगतता विकल्प है; Linux को GTK3 और डेस्कटॉप चाहिए। सेटअप और अनइंस्टॉल में भाषा, पथ, पुष्टि, प्रगति और परिणाम एक ही विंडो में हैं; प्रगति पूरी हुई अवस्थाओं पर आधारित है और बंद करने से लेनदेन नहीं टूटता।

| OS | डाउनलोड | चेकसम |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.6/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.6/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.6/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.6/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.6/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.6/infinite-macos-arm64.command.sha256) |

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

inf shell त्रुटि के बाद भी खुला रहता है; pwd, cd, exit। doctor टूल जाँचता है, inspect IR बदलाव, verify AST/raw/optimized और वैकल्पिक native की तुलना। debug breakpoint/step; Python LSP वैकल्पिक, VSIX Marketplace पर नहीं। State: Windows %LOCALAPPDATA%\INFINITE-data; Linux $XDG_STATE_HOME/infinite या ~/.local/state/infinite; macOS ~/Library/Application Support/INFINITE। Cache online/offline/refresh/off सटीक हैश, लक्ष्य 64 MiB/256 वस्तु, executable नहीं। स्थानीय रिपोर्ट panic सामग्री हटाती हैं; Windows minidump स्पष्ट opt-in और निजी डेटा हो सकता है। टेलीमेट्री नहीं; uninstall state बचाता है। नए INFINITE फ़ाइल और एक्सटेंशन आइकन, सिंटैक्स रंग, वैकल्पिक हल्की/गहरी थीम और स्निपेट। परिभाषा पर जाएँ, स्कोप-आधारित लेक्सिकल सुझाव, होवर, हस्ताक्षर, दस्तावेज़ प्रतीक, प्रोजेक्ट जाँच और स्पष्ट कंपाइलर कमांड। VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs और Notepad++ के आठ अलग रिलीज़। सेटअप केवल सहमति और निर्धारित हैश वाला पैकेज डाउनलोड करता है; पहले तीन VSIX CLI से, बाकी मैन्युअल सक्रिय करें। inf update check, inf update download EXISTING-DIRECTORY और inf menu का उपयोग करें। सत्यापित डाउनलोड अपने आप नहीं चलते; रंगीन ब्रेल एनीमेशन केवल इंटरैक्टिव टर्मिनल में। पोर्टल का स्थानीयकृत कीबोर्ड खोज पृष्ठ, UI श्रेणियाँ और 28 लाइब्रेरी ढूँढता है। VSIX में डेस्कटॉप बिल्ड और समर्थित एडिटर में IR टूल हैं।

[दस्तावेज़](GUIDE.md) · [New — नई सुविधाएँ](NEW.md) · [मौजूदा सिस्टम](SYSTEMS.md)
