const words={
 en:['Convert','The .infinite file includes layout and events. An optional ui/native.conf overrides the header.','Print HTML and CSS or export the source pair as JSON.','Planned for restricted hosting. Run prebuilt code per request with time, memory and file limits, without root or a resident process.'],
 uz:['Tarjima qilish','Ko‘rinish va hodisalar .infinite faylida saqlanadi. Alohida ui/native.conf bo‘lsa, uning sozlamalari ishlatiladi.','HTML va CSS chiqaradi. Ikkalasini JSON sifatida ham saqlash mumkin.','Cheklangan hosting uchun reja. Oldindan yig‘ilgan kod har bir so‘rovda vaqt, xotira va fayl cheklovlari bilan ishlaydi. Root huquqi yoki doimiy jarayon talab qilinmaydi.'],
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
 <h2>HTML + CSS + JS → INFINITE <small>0.6.0</small></h2>
 <div class="ui-row"><button id="js-loop">JS · for</button><button id="js-counter">JS · + / −</button><button id="js-reset">HTML + CSS</button></div>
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
 <label>JavaScript <small>· ${id==='uz'?'Konsol uchun HTML va CSS maydonlarini bo‘shating':'Clear HTML and CSS for console scripts'}</small><textarea id="convert-js" dir="ltr" rows="5" placeholder="let n = 6; console.log(n * 7);"></textarea></label>
 <div class="ui-row"><label><input name="target" type="radio" value="infinite" checked> .infinite</label>
 <label><input name="target" type="radio" value="infy"> .infy</label>
 <button class="ui-primary" id="translate-ui">${action}</button><button id="send-studio" class="ui-secondary">INFINITE Studio →</button></div>
 <p role="status" id="convert-status"></p><div id="convert-output"></div></section>`;
}
export function mount(convert,toStudio){
 const root=document.querySelector('#convert-ui');
 if(!root&&!document.querySelector('#ui-studio')){
  if(/^#(?:studio-|ui-studio|convert-ui)/.test(location.hash))location.replace('../../'+(location.hash==='#convert-ui'?'translator/':'studio/'+location.hash));
  return;
 }
 function colorize(pre,code){
  const tokens=/"(?:\\.|[^"\\\n])*"|'[^'\n]*'|\/\/[^\n]*|#[a-fA-F0-9]{3,8}\b|\b(?:fn|use|let|mut|const|var|function|for|while|return|if|else|true|false|event|view|state|width|theme|title|display|background|color)\b|<\/?[\w-]+|\b(?:string|int|bool|float)\b|\b\d+\b|\b\w+(?=\()/g;
  let start=0;const fragment=document.createDocumentFragment();
  for(const m of code.matchAll(tokens)){
   const word=m[0],span=document.createElement('span');
   const kind=/^["']/.test(word)?'string':word.startsWith('//')?'comment':/^[#0-9]/.test(word)?'number':code[m.index+word.length]==='('?'call':/^(string|int|bool|float)$/.test(word)?'type':'keyword';
   span.className='tok-'+kind;span.textContent=word;
   fragment.append(code.slice(start,m.index),span);start=m.index+word.length;
  }
  fragment.append(code.slice(start)+'\n');pre.replaceChildren(fragment);
 }
 for(const field of document.querySelectorAll('#convert-ui textarea,#ui-studio textarea')){
  const box=document.createElement('div'),pre=document.createElement('pre');
  field.before(box);box.className='syntax';box.dir='ltr';pre.setAttribute('aria-hidden','true');box.append(pre,field);
  const sync=()=>{pre.scrollTop=field.scrollTop;pre.scrollLeft=field.scrollLeft};
  const refresh=()=>{colorize(pre,field.value);sync()};
  field.wrap='off';field.spellcheck=false;
  field.addEventListener('input',refresh);field.addEventListener('highlight',refresh);field.addEventListener('scroll',sync);
  refresh();
 }
 const key='infinite-transfer';
 if(!root){
  let data;
  try{data=JSON.parse(sessionStorage.getItem(key));sessionStorage.removeItem(key)}catch{}
  toStudio(data?.source&&typeof data.source==='string'?data:convert('<article><h1>INFINITE</h1><div class="ui-row"><button>Save</button><button class="ui-secondary">Back</button></div></article>'));
  return;
 }
 let current;
 const send=root.querySelector('#send-studio');
 send.onclick=()=>{
  if(!current)return;
  try{sessionStorage.setItem(key,JSON.stringify(current));location.assign('../studio/')}
  catch(e){status.textContent=e.message}
 };
 const output=root.querySelector('#convert-output'),status=root.querySelector('#convert-status');
 const urls=[];
 function reset(){
  urls.splice(0).forEach(url=>URL.revokeObjectURL(url));
  status.textContent='';
  output.replaceChildren();current=null;send.disabled=true;
 }
 function file(name,text){
  const a=document.createElement('a'),pre=document.createElement('pre');
  a.href=URL.createObjectURL(new Blob([text],{type:'text/plain;charset=utf-8'}));
  urls.push(a.href);
  a.download=name.split('/').pop();
  a.className='ui-button ui-secondary';
  a.textContent='↓ '+name;
  pre.dir='ltr';colorize(pre,text);
  output.append(a,pre);
 }
 function update(){
  reset();
  try{
   const target=root.querySelector('input[name=target]:checked').value;
   const result=convert(root.querySelector('#convert-html').value,root.querySelector('#convert-css').value,target,root.querySelector('#convert-js').value);
   current=result;send.disabled=false;
   file('main.'+target,result.config?portableSource(result.source,result.config):result.source);
   if(result.config)file('ui/native.conf',result.config);
   if(result.json)file('source.json',result.json);
   status.dir='ltr';
  }catch(error){reset();status.textContent=error.message}
 }
 const inputs=['html','css','js'].map(k=>root.querySelector('#convert-'+k));
 const original=inputs.map(el=>el.value);
 function fillExample(values){
  inputs.forEach((el,i)=>{el.value=values[i];el.dispatchEvent(new Event('highlight'))});
  root.querySelector('[value=infinite]').checked=true;update();
 }
 root.querySelector('#js-loop').onclick=()=>fillExample(['','','function twice(n) { return n * 2; }\nlet total = 0;\nfor (let i = 1; i <= 6; i++) {\n    total += twice(i);\n}\nconsole.log(total);']);
 root.querySelector('#js-counter').onclick=()=>fillExample(['<article><output id="v">0</output><div><button id="up">+</button><button id="down">−</button></div></article>','div {display:flex}','let n = 0;\n'+['up','down'].map((id,i)=>'document.querySelector("#'+id+'").onclick = () => {\n  n'+(i?'--':'++')+';\n  document.querySelector("#v").textContent = n;\n};').join('\n')]);
 root.querySelector('#js-reset').onclick=()=>fillExample(original);
 root.addEventListener('input',reset);
 root.querySelectorAll('input').forEach(el=>el.addEventListener('change',update));
 root.querySelector('#translate-ui').addEventListener('click',update);
 update();
}
