# INFINITE

## New — नई सुविधाएँ — v0.1.0-alpha.2.1.1

- जाँचे गए प्रोजेक्ट स्नैपशॉट से बिल्ड: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build आर्टिफैक्ट जाँचता है। debug और direct/Rust विकल्प स्पष्ट हैं।
- INFINITE में लिखी आठ लाइब्रेरी: buildx, validatex, algox, timex, budgetx, geometryx, layoutx और logx; कुल 28।
- --dir PATH से स्थापना फ़ोल्डर चुनें। Windows में डिफ़ॉल्ट उपयोगकर्ता Programs फ़ोल्डर है और प्रबंधित पुराने C:\infinite को पहचानता है।
- VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs और Notepad++ के आठ अलग रिलीज़। सेटअप केवल सहमति और निर्धारित हैश वाला पैकेज डाउनलोड करता है; पहले तीन VSIX CLI से, बाकी मैन्युअल सक्रिय करें।
- inf update check, inf update download EXISTING-DIRECTORY और inf menu का उपयोग करें। सत्यापित डाउनलोड अपने आप नहीं चलते; रंगीन ब्रेल एनीमेशन केवल इंटरैक्टिव टर्मिनल में।
- नेटिव लेआउट सीमाएँ और ओवरलैप जाँचता है; Linux को GTK3 और डिस्प्ले चाहिए। अतिरिक्त Linux नेमस्पेस सीमाएँ ऑडिटेड प्रोडक्शन सैंडबॉक्स नहीं हैं। हस्ताक्षर नहीं है; पूर्ण unboxed ऑप्टिमाइज़र और alpha.1 संगतता की गारंटी नहीं।

[मौजूदा सिस्टम](SYSTEMS.md) · [रिलीज़ इतिहास](https://github.com/KBRDevUz/infinite/releases)
