const translations={
 uz:['Namuna','Natija','Kodni saqlash','Kodni o‘zgartirdingiz. Ishga tushirish uchun Ctrl + Enter bosing.','UI kodi shu sahifada ishlaydi. Render tugmasi holatni qaytadan boshlaydi.','Kenglik','Tarjimon natijasi'],
 en:['Example','Preview','Save code','Edited. Press Render to refresh.','UI code runs locally. Render resets the state.','Width','Converter result'],
 ru:['Пример','Просмотр','Сохранить код','Нажмите Render для обновления.','Код UI выполняется локально. Render сбрасывает состояние.','Ширина','Результат перевода'],
 zh:['示例','预览','保存代码','点击 Render 刷新。','在本地运行 UI。Render 重置状态。','宽度','转换结果'],
 es:['Ejemplo','Vista previa','Guardar código','Pulsa Render para actualizar.','La interfaz se ejecuta localmente. Render reinicia el estado.','Ancho','Conversión'],
 hi:['नमूना','पूर्वावलोकन','कोड सहेजें','अपडेट के लिए Render दबाएँ।','UI स्थानीय है। Render स्थिति रीसेट करता है।','चौड़ाई','रूपांतरण'],
 ar:['مثال','معاينة','حفظ الشفرة','اضغط Render للتحديث.','تعمل الواجهة محليًا. يعيد Render ضبط الحالة.','العرض','نتيجة التحويل'],
 fr:['Exemple','Aperçu','Enregistrer','Appuyez sur Render pour actualiser.','Exécution locale. Render réinitialise l’état.','Largeur','Conversion'],
 pt:['Exemplo','Prévia','Salvar código','Pressione Render para atualizar.','Execução local. Render reinicia o estado.','Largura','Conversão'],
 de:['Beispiel','Vorschau','Code speichern','Mit Render aktualisieren.','Die UI läuft lokal. Render setzt den Zustand zurück.','Breite','Konvertierung']
};
export function studioMarkup(id,catalog){
 const [sample,preview,save,edited,note,width,result]=translations[id];
 const keys=Object.keys(catalog).filter(k=>catalog[k].path);
 const options=keys.map(k=>'<option value="'+k+'">'+k.replace(/[A-Z]/g,c=>' '+c.toLowerCase())+'</option>').join('');
 const anchors=keys.map(k=>'<span class="studio-anchor" id="studio-'+k+'"></span>').join('');
 return '<section class="ui-card" id="ui-studio" data-edited="'+edited+'">'+anchors+
 '<div class="ui-row"><h2>INFINITE Studio</h2><span class="ui-badge">0.7.0</span></div>'+
 '<div class="studio-controls"><label>'+sample+'<select id="studio-sample" data-ui-native><option value="">'+result+'</option>'+options+'</select></label>'+
 '<select id="studio-target" aria-label="Run mode" data-ui-native><option value="auto">Auto</option><option value="console">Console</option><option value="ui">Native UI</option></select><button title="Ctrl + Enter" id="studio-run" class="ui-primary">▶ Run</button><button id="studio-stop" disabled>Stop</button><button id="studio-infer">Auto .conf</button><select id="studio-app" aria-label="Apps" data-ui-native><option value="">Apps…</option><option value="calculator">Calculator</option><option value="block-shift">Block Shift</option><option value="typing-practice">Typing Practice</option></select><button type="button" id="studio-render">Render</button><button id="studio-expand" aria-pressed="false">⛶ '+(id==='uz'?'Kengaytirish':'Expand')+'</button><button type="button" id="studio-save">'+save+'</button><label class="studio-open">↑ .infinite / .infy<input id="studio-open" type="file" accept=".infy,.infinite,.conf" multiple></label></div>'+
 '<div class="studio-layout"><div><div class="ui-field"><label dir="ltr"><b id="studio-name">main.infinite</b><textarea id="studio-source" rows="15" spellcheck="false" autocapitalize="off" autocomplete="off"></textarea></label></div>'+
 '<details id="studio-fields" dir="ltr"><summary>ui/native.conf</summary><textarea aria-label="ui/native.conf" id="studio-config" rows="8" spellcheck="false"></textarea></details>'+
 '<div class="ui-row" id="studio-files"></div></div>'+
 '<div><div class="studio-controls"><b>'+preview+'</b><label>'+width+' <input type="range" id="studio-width" min="360" max="1200" value="640" step="1"></label><output id="studio-pixels"></output><button type="button" id="studio-fit" class="ui-button ui-secondary">↔ '+width+'</button></div>'+
 '<div class="studio-stage"><div dir="ltr" id="studio-preview"></div></div></div></div>'+
 '<p id="studio-status" role="status" aria-live="polite"></p></section>';
}
