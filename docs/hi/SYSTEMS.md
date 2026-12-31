# INFINITE

## मौजूदा सिस्टम

- स्थैतिक जाँच, जाँची हुई गणना, स्पष्ट generics, value semantics और move-flow।
- सीमित AST, stack VM, optimized IR, Rust AOT और छोटे .infapp।
- वैज्ञानिक लाइब्रेरी, स्थानीय पैकेज, lockfile और हैश-पिन HTTPS कैटलॉग।
- स्थानीय web संसाधन, टाइपयुक्त backend, debugger, VS Code, LSP और स्पष्ट host क्षमताएँ।

### v0.1.0-alpha.2

- सभी ठोस प्रकारों के लिए जाँचे गए value ABI वाला host-native AOT, रनटाइम Rust compiler नहीं।
- स्वतंत्र scalar ELF64, PE32+ और Apple Silicon Mach-O; VM और Rust AOT मौजूद।
- Win32, GTK3, AppKit नेटिव फॉर्म, टाइपयुक्त transactional event और अनुकूल चौड़ाई, Python/HTTP नहीं।
- सीधे चलने वाले installer, एक दस्तावेज़ भाषा, सहमति-आधारित offline VSIX और प्रबंधित uninstall।
- अलग प्रक्रियाओं वाला स्थायी shell, IR निरीक्षण, AST/VM/native तुलना व स्थानीय संशोधित crash रिपोर्ट।
- हैश-पिन offline cache, आठ नई लाइब्रेरी (कुल 20); uninstall के बाद state सुरक्षित।

### v0.1.0-alpha.2.1

- सेटअप और अनइंस्टॉलर का इंटरफ़ेस ग्यारह भाषाओं में, स्थानीय पुष्टि और पठनीय पथ।
- प्रबंधित फ़ाइलों का स्पष्ट यथास्थान अपडेट व मरम्मत, बैकअप, रोलबैक और बाधित अपडेट की पुनर्प्राप्ति; प्रोजेक्ट व निजी स्थिति सुरक्षित।
- Cursor उपनामों की दोहराव पहचान; अनुमति पर --force से एक्सटेंशन अपडेट, सीमित समय और स्थानीय परिणाम।
- नए INFINITE फ़ाइल और एक्सटेंशन आइकन, सिंटैक्स रंग, वैकल्पिक हल्की/गहरी थीम और स्निपेट।
- परिभाषा पर जाएँ, स्कोप-आधारित लेक्सिकल सुझाव, होवर, हस्ताक्षर, दस्तावेज़ प्रतीक, प्रोजेक्ट जाँच और स्पष्ट कंपाइलर कमांड।

### v0.1.0-alpha.2.1.1

- जाँचे गए प्रोजेक्ट स्नैपशॉट से बिल्ड: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build आर्टिफैक्ट जाँचता है। debug और direct/Rust विकल्प स्पष्ट हैं।
- INFINITE में लिखी आठ लाइब्रेरी: buildx, validatex, algox, timex, budgetx, geometryx, layoutx और logx; कुल 28।
- --dir PATH से स्थापना फ़ोल्डर चुनें। Windows में डिफ़ॉल्ट उपयोगकर्ता Programs फ़ोल्डर है और प्रबंधित पुराने C:\infinite को पहचानता है।
- VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs और Notepad++ के आठ अलग रिलीज़। सेटअप केवल सहमति और निर्धारित हैश वाला पैकेज डाउनलोड करता है; पहले तीन VSIX CLI से, बाकी मैन्युअल सक्रिय करें।
- inf update check, inf update download EXISTING-DIRECTORY और inf menu का उपयोग करें। सत्यापित डाउनलोड अपने आप नहीं चलते; रंगीन ब्रेल एनीमेशन केवल इंटरैक्टिव टर्मिनल में।
- नेटिव लेआउट सीमाएँ और ओवरलैप जाँचता है; Linux को GTK3 और डिस्प्ले चाहिए। अतिरिक्त Linux नेमस्पेस सीमाएँ ऑडिटेड प्रोडक्शन सैंडबॉक्स नहीं हैं। हस्ताक्षर नहीं है; पूर्ण unboxed ऑप्टिमाइज़र और alpha.1 संगतता की गारंटी नहीं।

[New — नई सुविधाएँ](NEW.md) · [दस्तावेज़](GUIDE.md)
