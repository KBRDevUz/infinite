const words={
 en:['Convert','Native widgets and typed events. Save the second file in ui/.','Print HTML and CSS or export the source pair as JSON.','Planned for restricted hosting. Run prebuilt code per request with time, memory and file limits, without root or a resident process.'],
 uz:['Tarjima qilish','Native elementlar va tiplashtirilgan hodisalar. native.conf faylini ui/ ichiga saqlang. Maydonlar 64 ta belgigacha qiymatni saqlaydi.','HTML va CSS chiqaradi. Ikkalasini JSON sifatida ham saqlash mumkin.','Cheklangan hosting uchun reja. Oldindan yig‘ilgan kod har bir so‘rovda vaqt, xotira va fayl cheklovlari bilan ishlaydi. Root huquqi yoki doimiy jarayon talab qilinmaydi.'],
 ru:['Преобразовать','Нативные элементы и события. Второй файл сохраните в ui/.','Вывод HTML и CSS или экспорт в JSON.','В планах запуск на обычном хостинге по запросу с ограничениями памяти, времени и файлов, без root и фонового процесса.'],
 zh:['转换','原生控件与事件。请将第二个文件保存到 ui/。','输出 HTML 和 CSS 或导出 JSON。','计划支持共享主机。在时间、内存及文件限制下按请求运行，无需 root 或常驻进程。'],
 es:['Convertir','Controles nativos y eventos. Guarda el segundo archivo en ui/.','Imprime HTML y CSS o exporta JSON.','En proyecto para alojamiento compartido con límites de tiempo, memoria y archivos por petición, sin root ni procesos permanentes.'],
 hi:['बदलें','नेटिव नियंत्रण और इवेंट। दूसरी फ़ाइल ui/ में रखें।','HTML और CSS प्रिंट करें या JSON निर्यात करें।','साझा होस्टिंग की योजना। हर अनुरोध के लिए समय, मेमोरी और फ़ाइल की सीमा होगी। रूट या स्थायी प्रक्रिया की ज़रूरत नहीं होगी।'],
 ar:['تحويل','عناصر وأحداث أصلية. احفظ الملف الثاني في ui/.','طباعة HTML وCSS أو تصدير JSON.','خطة للاستضافة المشتركة بحدود للوقت والذاكرة والملفات لكل طلب دون صلاحيات الجذر أو عملية دائمة.'],
 fr:['Convertir','Composants et événements natifs. Enregistrez le second fichier dans ui/.','Affiche HTML et CSS ou exporte en JSON.','Prévu pour un hébergement mutualisé avec limites de temps, mémoire et fichiers par requête, sans accès root ni processus permanent.'],
 pt:['Converter','Controles e eventos nativos. Salve o segundo arquivo em ui/.','Imprima HTML e CSS ou exporte JSON.','Planejado para hospedagem compartilhada com limites de tempo, memória e arquivos por requisição, sem root nem processo permanente.'],
 de:['Umwandeln','Native Elemente und Ereignisse. Zweite Datei in ui/ speichern.','HTML und CSS ausgeben oder als JSON exportieren.','Geplant für Shared Hosting mit Zeit-, Speicher- und Dateigrenzen pro Anfrage, ohne Root oder dauerhaften Prozess.']
};
export const hostingNote=id=>words[id][3];
export function workbench(id){
 const [action,native,web]=words[id];
 return `<section class="ui-card" id="convert-ui">
 <h2>HTML + CSS → INFINITE <small>0.3.0</small></h2>
 <p><b>.infinite</b> · ${native}</p><p><b>.infy</b> · ${web}</p>
 <details><summary>HTML / CSS</summary><p dir="ltr">div main section article header footer nav h1–h6 form label input select option time ruby rt rp aside figure figcaption blockquote em b mark kbd samp br table tr th td ul ol li pre p span small strong code button hr progress<br>id, class, style, value, min, max, name, placeholder, aria-label, checked, selected, type, role · tag, .class, #id<br>width (360–1200px) · display (block, flex, grid, none) · flex-direction (row, column) · font-weight (bold, 700, normal) · color-scheme (dark, light) · button background (#111210, #eeefe9, #191b18, #22241f) · button color (#ff9ba8)</p></details>
 <div class="ui-layout-grid ui-field">
 <label>HTML<textarea dir="ltr" rows="8" id="convert-html">&lt;article&gt;
  &lt;h1&gt;INFINITE&lt;/h1&gt;
  &lt;div class="actions"&gt;
    &lt;button&gt;Save&lt;/button&gt;
    &lt;button id="back"&gt;Back&lt;/button&gt;
  &lt;/div&gt;
&lt;/article&gt;</textarea></label>
 <label>CSS<textarea dir="ltr" rows="8" id="convert-css">.actions { display: flex }
#back { background: #191b18 }</textarea></label></div>
 <div class="ui-row"><label><input name="target" type="radio" value="infinite" checked> .infinite</label>
 <label><input name="target" type="radio" value="infy"> .infy</label>
 <button class="ui-primary" id="translate-ui">${action}</button><a class="ui-button ui-secondary" href="#ui-studio">INFINITE Studio ↓</a></div>
 <p role="status" id="convert-status"></p><div id="convert-output"></div></section>`;
}
export function mount(convert,toStudio){
 const root=document.querySelector('#convert-ui');
 if(!root)return;
 const output=root.querySelector('#convert-output'),status=root.querySelector('#convert-status');
 const urls=[];
 function reset(){
  urls.splice(0).forEach(url=>URL.revokeObjectURL(url));
  status.textContent='';
  output.replaceChildren();
 }
 function file(name,text){
  const a=document.createElement('a'),pre=document.createElement('pre');
  a.href=URL.createObjectURL(new Blob([text],{type:'text/plain;charset=utf-8'}));
  urls.push(a.href);
  a.download=name.split('/').pop();
  a.className='ui-button ui-secondary';
  a.textContent='↓ '+name;
  pre.dir='ltr';pre.textContent=text;
  output.append(a,pre);
 }
 function update(){
  reset();
  try{
   const target=root.querySelector('input[name=target]:checked').value;
   const result=convert(root.querySelector('#convert-html').value,root.querySelector('#convert-css').value,target);
   toStudio(result);
   file('main.'+target,result.source);
   if(result.config)file('ui/native.conf',result.config);
   if(result.json)file('source.json',result.json);
   status.dir='ltr';
   status.textContent=result.config?'inf build main.infinite -o app.exe --engine infinite --ui native  ·  Linux / macOS → -o app':'inf run main.infy > index.html';
  }catch(error){reset();status.textContent=error.message}
 }
 root.addEventListener('input',reset);
 root.querySelectorAll('input').forEach(el=>el.addEventListener('change',update));
 root.querySelector('#translate-ui').addEventListener('click',update);
 update();
}
