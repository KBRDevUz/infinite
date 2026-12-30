# INFINITE — स्थापना और शुरुआत

INFINITE टर्मिनल खोलें या इंस्टॉलेशन फ़ोल्डर को PATH में जोड़ें। Windows में C:\infinite और Linux/macOS में होम फ़ोल्डर इस्तेमाल होता है।

केवल चुनी गई भाषा के दस्तावेज़ स्थापित होते हैं। संगत VSIX एक्सटेंशन वैकल्पिक है और अनुमति माँगी जाती है।

## प्रोजेक्ट बनाना और जाँचना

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

कमांड की त्रुटि टर्मिनल बंद नहीं करती। बाहर निकलने के लिए exit लिखें। build-native को rustc नहीं चाहिए, पुराने Rust AOT को चाहिए।

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

यह प्रयोगात्मक संस्करण है। केवल भरोसेमंद स्थानीय कोड चलाएँ। संसाधन सीमाएँ सुरक्षा सैंडबॉक्स नहीं हैं।
