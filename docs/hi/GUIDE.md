# INFINITE — दस्तावेज़

INFINITE Rust में बनी प्रयोगात्मक प्रोग्रामिंग भाषा और टूलचेन है। सीखने, वैज्ञानिक गणना, स्थानीय टूल और छोटे ऐप के लिए स्थैतिक जाँच, कई निष्पादन इंजन और वैज्ञानिक लाइब्रेरी उपलब्ध हैं। Alpha संस्करण बदल सकते हैं; केवल विश्वसनीय स्थानीय कोड चलाएँ। स्रोत फ़ाइल एक्सटेंशन में असंगत बदलाव: .infy मुख्य है, .infinite समान है और .inf अस्वीकृत है। फ़ाइलों के नाम और inf.toml की entry बदलें। प्रकाशित Alpha 2.1.1 पुराना प्रारूप उपयोग करता है।

[सभी रिलीज़](https://github.com/KBRDevUz/infinite/releases) · [GitHub पर Star](https://github.com/KBRDevUz/infinite) · [लाइसेंस](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [समस्या रिपोर्ट करें](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — नई सुविधाएँ — v0.1.0-alpha.2.1.8

- Windows के लिए थीमयुक्त तारीख और समय चयन, टेक्स्ट स्क्रॉलिंग, सेमांटिक बैज और एनिमेशन।
- 52 कैटलॉग उदाहरणों के वास्तविक नेटिव और वेब स्क्रीनशॉट तथा इंस्टॉलर और साझा लॉन्चर की जाँच।
- Studio और स्टैंडअलोन बिल्ड समान कॉम्पैक्ट inline लेआउट और UILibs थीम टोकन इस्तेमाल करते हैं।
- INFINITE से संकलित स्वतंत्र uilab.exe, जिसमें सभी 52 नेटिव UI Kit घटक समूह और इंटरैक्टिव उदाहरण हैं।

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

### v0.1.0-alpha.2.1.2

- स्रोत फ़ाइल एक्सटेंशन में असंगत बदलाव: .infy मुख्य है, .infinite समान है और .inf अस्वीकृत है। फ़ाइलों के नाम और inf.toml की entry बदलें। प्रकाशित Alpha 2.1.1 पुराना प्रारूप उपयोग करता है।
- INFINITE UI 1.2: पुराने HTML के सुरक्षित विकल्प, नेटिव SVG/MathML, HTML/CSS/INFINITE उदाहरण, दो-कॉलम गैलरी, आकार बदलने योग्य साइडबार, स्थानीय कैलेंडर, वॉइस व फ़ाइल चैट और लाइसेंस वाले ब्रांड आइकन।
- INFINITE UI 1.4–1.5: 17 खोजयोग्य कैटलॉग, 50 इंटरैक्टिव उदाहरण, आठ ऐनिमेशन, दस भाषाओं का पोर्टल और 11 भाषाओं का ग्राफिकल सेटअप/अनइंस्टॉल।
- पोर्टल व सेटअप में आठ संपादकों के ब्रांड लोगो। VSIX 0.2.4 में स्थानीय संदर्भ, हाइलाइट, ब्लॉक फोल्डिंग, IR रन/निरीक्षण और स्निपेट; अन्य 0.1.2 एक्सटेंशन में सिंटैक्स और स्पष्ट CLI एकीकरण बेहतर।

### v0.1.0-alpha.2.1.3

- Windows, Linux और macOS नेटिव ऐप छोटे समर्पित होस्ट और स्थायी विजेट उपयोग करते हैं; लॉन्च में rustc या ब्राउज़र नहीं चाहिए।
- तीन मूल डेमो: Calculator, Block Shift और Typing Practice; INFINITE स्रोत, SHA-256 और विजेट/व्यवहार परीक्षण।
- नेटिव setup और uninstall में भाषा, पथ, स्पष्ट पुष्टि और एडिटर सहमति; ब्राउज़र विकल्प अलग।
- 39 नेटिव उदाहरण, 50 संगतता रिकॉर्ड, साझा Rust डिज़ाइन मान और मौजूदा वेब CSS।
- सेटअप और अनइंस्टॉल में भाषा, पथ, पुष्टि, प्रगति और परिणाम एक ही विंडो में हैं; प्रगति पूरी हुई अवस्थाओं पर आधारित है और बंद करने से लेनदेन नहीं टूटता।
- पोर्टल का स्थानीयकृत कीबोर्ड खोज पृष्ठ, UI श्रेणियाँ और 28 लाइब्रेरी ढूँढता है। VSIX में डेस्कटॉप बिल्ड और समर्थित एडिटर में IR टूल हैं।
- कैश किया गया VM कॉल समाधान और पूर्ण बिल्ड चरण; बाहरी कंपाइलर शांत हो तो अलग पुष्टि, तापमान मॉनिटर नहीं।

### v0.1.0-alpha.2.1.4

- स्वतंत्र ऊँचाई वाले कैटलॉग कार्ड, बेहतर संख्या नियंत्रण, हेडर, फुटर और घटक खोज।
- डाउनलोड योग्य वेब कोड और आंशिक नेटिव उदाहरणों के साथ इंटरैक्टिव प्रोजेक्ट ट्री और कार्यप्रवाह।
- आंतरिक स्थिति बदलने पर भी समान दृश्य होने पर नेटिव सत्र सत्यापित दृश्य का पुनः उपयोग करता है।
- Calculator, Block Shift और Typing Practice में सुधार; Windows x64, Linux x64 और Apple Silicon macOS के लिए स्वतंत्र डेमो।
- Windows सेटअप और अनइंस्टॉलर अलग कंसोल के बिना GUI सबसिस्टम, छिपी सहायक प्रक्रियाएँ, स्थानीयकृत चरण और बफ़रयुक्त पुनः चित्रण उपयोग करते हैं।

### v0.1.0-alpha.2.1.5

- UI Kit की सभी 52 प्रविष्टियों में नेटिव उदाहरण हैं। स्थानीय फ़ाइल चयन, घड़ी और मीडिया आज़माएँ। हर उदाहरण में प्लेटफ़ॉर्म के अंतर बताए गए हैं।
- Studio 0.3 स्रोत और native.conf आयात करता है। कनवर्टर समूहित CSS चयनकर्ता, फ़ॉर्म लेबल और ruby टिप्पणियाँ समझता है।

### v0.1.0-alpha.2.1.6

- Studio और अनुवादक के अलग पृष्ठों पर कोड रंगों में दिखता है और भेजा जा सकता है। अनुवादक में 128 KiB और वंशज चयनकर्ता समर्थित हैं।
- नेटिव नमूने SVG की रूपरेखा, MathML सूत्र और स्थानीय पैनल दिखाते हैं। चुनी गई फ़ाइल चलाने के लिए ffplay चाहिए।

### v0.1.0-alpha.2.1.7

- Studio Run स्थानीय VM में कंसोल और इंटरैक्टिव ऐप चलाता है। JavaScript के for लूप और पूर्णांक फ़ंक्शन का अनुवाद करें।
- inf ui-config इवेंट पहचानता है। 64 क्रियाएँ, 256 तत्व, रंग और छाया उपलब्ध हैं।
- use से लाइब्रेरी जोड़ें। 30 नए पैकेज उपलब्ध हैं और बिल्ड में अप्रयुक्त फ़ंक्शन हटते हैं।

## त्वरित शुरुआत

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## इंस्टॉल और अनइंस्टॉल

एक ही रिलीज़ से इंस्टॉलर और SHA-256 डाउनलोड करें और चलाने से पहले हैश मिलाएँ। Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd और uninstall.exe; Linux x64 और macOS Apple Silicon: ~/.local/share/infinite, infinite.sh और uninstall। Unix पर chmod +x आवश्यक हो सकता है। INFINITE के चल रहे प्रोग्राम बंद करें और नए इंस्टॉलर में प्रबंधित फ़ाइलों को बदलने की पुष्टि करें। मौन अपडेट: --yes --upgrade --lang hi --no-editor। रुकावट के बाद अन्य सेटअप बंद करें और --yes --recover --lang hi चलाएँ। अन्य फ़ाइलें अधिलेखित नहीं होतीं। एक दस्तावेज़ भाषा चुनें; VS Code, VSCodium या Cursor VSIX केवल सहमति से। बिना संवाद: --yes --lang hi --no-editor। Linux नेटिव UI के लिए GTK3 और डिस्प्ले। इंस्टॉलर हस्ताक्षरित नहीं, macOS notarized नहीं; OS सुरक्षा नियम मानें। Alpha.2.1.1 में दस पूर्ण मैनुअल और जापानी शुरुआती गाइड शामिल हैं। अनइंस्टॉल के लिए भाषा याद रहती है; एक्सटेंशन अपडेट को अलग अनुमति चाहिए। examples/ कमांड repo या इंस्टॉल टूलचेन रूट से चलाएँ; निजी प्रोजेक्ट बाहर बनाएँ। --dir PATH से स्थापना फ़ोल्डर चुनें। Windows में डिफ़ॉल्ट उपयोगकर्ता Programs फ़ोल्डर है और प्रबंधित पुराने C:\infinite को पहचानता है। VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs और Notepad++ के आठ अलग रिलीज़। सेटअप केवल सहमति और निर्धारित हैश वाला पैकेज डाउनलोड करता है; पहले तीन VSIX CLI से, बाकी मैन्युअल सक्रिय करें। Alpha.2.1.3: setup और uninstall नेटिव INFINITE UI खोलते हैं, ब्राउज़र नहीं। --gui --web-gui संगतता विकल्प है; Linux को GTK3 और डेस्कटॉप चाहिए। सेटअप और अनइंस्टॉल में भाषा, पथ, पुष्टि, प्रगति और परिणाम एक ही विंडो में हैं; प्रगति पूरी हुई अवस्थाओं पर आधारित है और बंद करने से लेनदेन नहीं टूटता।

| OS | डाउनलोड | चेकसम |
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

## भाषा और प्रकार

निष्पादन योग्य प्रोग्राम में ठीक एक बिना पैरामीटर fn main() हो। let अपरिवर्तनीय, let mut परिवर्तनीय; टाइपयुक्त फ़ंक्शन, recursion, if/else, while और सेमीकोलन। int जाँचा गया i64, float सीमित binary64, string UTF-8, bool तार्किक, floats वेक्टर, unit केवल रिटर्न। स्पष्ट रूपांतरण; bigint, decimal, rational, complex, matrix, array, नामित record। identity::&lt;int&gt;(42) जैसे स्पष्ट generic; move स्रोत को नए assignment तक अनुपलब्ध करता है। पूर्ण borrow/lifetime checker नहीं। inf check कोड नहीं चलाता, रनटाइम domain त्रुटि संभव है।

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

## इंजन और नेटिव बिल्ड

run AST इंटरप्रेटर, run-ir जाँची हुई stack VM, run-opt अनुकूलित IR; ir/ir-opt IR दिखाते हैं। build-native सभी ठोस प्रकारों के जाँचे गए value ABI से host executable बनाता है, rustc नहीं चाहिए; पूरी तरह unboxed नहीं। build-direct केवल int/bool/unit: Linux x64 ELF64, Windows x64 PE32+, Apple Silicon Mach-O के लिए स्थानीय SDK/linker। पुराना build rustc चाहता है। .infapp स्थानीय ऐप बंडल है। मौजूदा आउटपुट नहीं मिटाता; Windows पर .exe। Windows और Linux के स्वतंत्र INFINITE UI ऐप सत्यापित optimized IR और नेटिव विजेट रखते हैं; प्रत्येक ऐप के लिए rustc, Cargo या ब्राउज़र नहीं चाहिए। Windows, Linux और macOS नेटिव ऐप छोटे समर्पित होस्ट और स्थायी विजेट उपयोग करते हैं; लॉन्च में rustc या ब्राउज़र नहीं चाहिए। कैश किया गया VM कॉल समाधान और पूर्ण बिल्ड चरण; बाहरी कंपाइलर शांत हो तो अलग पुष्टि, तापमान मॉनिटर नहीं।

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

## गणित और लाइब्रेरी

426 नामित ऑपरेशन: 25 namespace में 405 निश्चित signature और 21 generic array ऑपरेशन। stats, matrix, bigint, decimal, rational, complex, poly, signal, ode, robust, units, geometry, finance। int overflow त्रुटि, float अनुमानित, decimal सीमित scale और half-even rounding; rational सीमा में सटीक भिन्न। matrix अधिकतम 128×128। वैज्ञानिक विधियों की domain और convergence सीमाएँ हैं; ज्ञात उदाहरणों से जाँचें। inf builtins और संदर्भ में सही/गलत उदाहरण व signature हैं।

~~~inf
fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(int.factorial(10));
    print(matrix.identity(2));
}
~~~

[STDLIB.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STDLIB.md) · [SCIENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/SCIENCE.md) · [REFERENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)

## प्रोजेक्ट और पैकेज

inf new inf.toml बनाता है; inf.lock निर्भरताओं के सटीक हैश रखता है। alias.function से कॉल और lock सोचकर अपडेट करें। pkg list/pkg builtin से 20 स्रोत लाइब्रेरी। दूरस्थ leaf पैकेज के लिए HTTPS/curl और manifest/source के अलग SHA-256; हैश प्रकाशक की पहचान नहीं। केंद्रीय registry, मनमाना TOML, नेटिव स्क्रिप्ट या स्वचालित SemVer resolver नहीं। प्रोजेक्ट इंस्टॉल फ़ोल्डर से बाहर रखें। जाँचे गए प्रोजेक्ट स्नैपशॉट से बिल्ड: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build आर्टिफैक्ट जाँचता है। debug और direct/Rust विकल्प स्पष्ट हैं। INFINITE में लिखी आठ लाइब्रेरी: buildx, validatex, algox, timex, budgetx, geometryx, layoutx और logx; कुल 28।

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

## डेस्कटॉप, वेब और बैकएंड

नेटिव फॉर्म Win32, GTK3 या AppKit का उपयोग करते हैं, Python/HTTP नहीं। टाइपयुक्त event इनपुट जाँचता है, त्रुटि पर state rollback; सीमित tree में text, group, action, progress। पूरा widget/accessibility सिस्टम नहीं। ui-serve केवल loopback तथा यादृच्छिक bearer token; HTML/CSS/SCSS/JS विश्वसनीय स्थानीय सामग्री। web-build स्थिर संसाधन पैक करता है। serve स्पष्ट टाइपयुक्त स्थानीय route; POST के लिए environment token। .infapp स्थानीय आउटपुट viewer है, production server/game engine नहीं। सामान्य PHP साझा होस्टिंग और Python होस्टिंग के अडैप्टर विकसित किए जा रहे हैं। स्थानीय बैकएंड का अर्थ हर साझा होस्ट पर INFINITE चलना नहीं है।

~~~sh
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"
inf web-build examples/web/main.infy examples/web/app.css -o web-dist
inf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100
~~~

[APPLICATIONS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/APPLICATIONS.md) · [DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md)

## डेवलपर टूल, कैश और निदान

inf shell त्रुटि के बाद भी खुला रहता है; pwd, cd, exit। doctor टूल जाँचता है, inspect IR बदलाव, verify AST/raw/optimized और वैकल्पिक native की तुलना। debug breakpoint/step; Python LSP वैकल्पिक, VSIX Marketplace पर नहीं। State: Windows %LOCALAPPDATA%\INFINITE-data; Linux $XDG_STATE_HOME/infinite या ~/.local/state/infinite; macOS ~/Library/Application Support/INFINITE। Cache online/offline/refresh/off सटीक हैश, लक्ष्य 64 MiB/256 वस्तु, executable नहीं। स्थानीय रिपोर्ट panic सामग्री हटाती हैं; Windows minidump स्पष्ट opt-in और निजी डेटा हो सकता है। टेलीमेट्री नहीं; uninstall state बचाता है। नए INFINITE फ़ाइल और एक्सटेंशन आइकन, सिंटैक्स रंग, वैकल्पिक हल्की/गहरी थीम और स्निपेट। परिभाषा पर जाएँ, स्कोप-आधारित लेक्सिकल सुझाव, होवर, हस्ताक्षर, दस्तावेज़ प्रतीक, प्रोजेक्ट जाँच और स्पष्ट कंपाइलर कमांड। VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs और Notepad++ के आठ अलग रिलीज़। सेटअप केवल सहमति और निर्धारित हैश वाला पैकेज डाउनलोड करता है; पहले तीन VSIX CLI से, बाकी मैन्युअल सक्रिय करें। inf update check, inf update download EXISTING-DIRECTORY और inf menu का उपयोग करें। सत्यापित डाउनलोड अपने आप नहीं चलते; रंगीन ब्रेल एनीमेशन केवल इंटरैक्टिव टर्मिनल में। पोर्टल का स्थानीयकृत कीबोर्ड खोज पृष्ठ, UI श्रेणियाँ और 28 लाइब्रेरी ढूँढता है। VSIX में डेस्कटॉप बिल्ड और समर्थित एडिटर में IR टूल हैं।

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

| Extension | डाउनलोड | SHA-256 |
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

## सीमाएँ और सुरक्षा

केवल विश्वसनीय कोड, लाइब्रेरी और UI। संसाधन सीमा sandbox नहीं; नेटिव के पास host अधिकार हैं। FS/FFI स्पष्ट विश्वसनीय bridge। production multi-user server, mobile/WASM SDK या पूर्ण lifetime checker नहीं। accessibility और editor GUI परीक्षण शेष हैं। uninstall गैर-पंजीकृत प्रोजेक्ट और state रखता है। MIT नोटिस के साथ उपयोग, संशोधन और वितरण की अनुमति देता है; कोई वारंटी नहीं। नेटिव लेआउट सीमाएँ और ओवरलैप जाँचता है; Linux को GTK3 और डिस्प्ले चाहिए। अतिरिक्त Linux नेमस्पेस सीमाएँ ऑडिटेड प्रोडक्शन सैंडबॉक्स नहीं हैं। हस्ताक्षर नहीं है; पूर्ण unboxed ऑप्टिमाइज़र और alpha.1 संगतता की गारंटी नहीं।

~~~sh
inf cache prune
inf diagnostics prune
~~~

[RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## रिलीज़ इतिहास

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

## पूरा तकनीकी संदर्भ

[API (426)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md) · [Spec](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [MIT](https://github.com/KBRDevUz/infinite/blob/main/LICENSE)
