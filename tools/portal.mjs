import {portableSource} from './ui-preview.mjs';
import {studioMarkup} from './ui-studio.mjs';
import {hostingNote,workbench,mount} from './ui-workbench.mjs';
import fs from 'node:fs';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {locales,compare,roadmap} from './portal-locales.mjs';
import {componentGroups,componentLocale} from './portal-components.mjs';
import {catalogCategories,catalogRoutes,catalogLocale,catalogKeywords,animationHtml,sampleAliases} from './portal-catalog.mjs';
import {libraryCatalog,publishPackages} from './portal-libraries.mjs';
import {buildSamples,cssProgram,htmlProgram,treeWorkflow} from './portal-ui-samples.mjs';
import {compatibilityGroups,compatibilityHtml,legacyText,legacyGroupTitle} from './portal-legacy.mjs';
import {extraLocale,chatHtml,advancedFields,navigationHtml,fileStatusHtml} from './portal-extra.mjs';
export const routes=['home','docs','installation','language','build','projects','science','applications','tools','libs','uilibs','editors','downloads','roadmap','comparison','releases','safety','license'];
const E=s=>String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&#39;');
const icons={
 home:'<path d="m3 10 9-7 9 7v10h-6v-6H9v6H3z"/>',
 docs:'<path d="M4 3h13a3 3 0 0 1 3 3v15H7a3 3 0 0 1-3-3zM4 17h16M8 7h8m-8 4h8"/>',
 installation:'<path d="M4 14v6h16v-6M12 3v13m-5-5 5 5 5-5"/>',
 language:'<path d="m8 6-6 6 6 6m8-12 6 6-6 6m-2-15-4 18"/>',
 build:'<path d="m4 4 7 7m3 3 6 6M3 8l5-5 4 4-5 5zm13 4 4-4 2 2-4 4M4 20l7-7"/>',
 projects:'<path d="M3 7h7l2 2h9v11H3zM3 7V4h8l2 2h8v3"/>',
 science:'<path d="M8 3h8m-7 0v7L4 19a1 1 0 0 0 1 2h14a1 1 0 0 0 1-2l-5-9V3M7 15h10"/>',
 applications:'<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 9h18M8 6.5h.1m3 0h.1"/>',
 tools:'<path d="m3 7 5 5-5 5m8 0h10"/>',
 libs:'<path d="M4 4h4v16H4zm6 0h4v16h-4zm6 1 4-1 3 15-4 1z"/>',
 uilibs:'<rect x="3" y="3" width="8" height="8" rx="2"/><rect x="13" y="3" width="8" height="8" rx="2"/><rect x="3" y="13" width="8" height="8" rx="2"/><rect x="13" y="13" width="8" height="8" rx="2"/>',
 editors:'<path d="M4 4h16v16H4zM8 8l4 4-4 4m6 0h3"/>',
 downloads:'<path d="M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5"/>',
 roadmap:'<circle cx="5" cy="5" r="2"/><circle cx="19" cy="19" r="2"/><path d="M5 7v8a4 4 0 0 0 4 4h8M7 5h9a3 3 0 0 1 3 3v2"/>',
 comparison:'<path d="M12 3v18M4 6h16M5 6l-3 6h6zm14 0-3 6h6zM7 21h10"/>',
 releases:'<path d="M3 3h8l10 10-8 8L3 11z"/><circle cx="7.5" cy="7.5" r="1"/>',
 safety:'<path d="m12 3 8 3v6c0 5-8 9-8 9s-8-4-8-9V6zM12 8v5m0 3h.01"/>',
 license:'<path d="M5 3h14v18H5zM8 7h8M8 11h8m-8 4h5"/>',
 fork:'<circle cx="6" cy="5" r="2"/><circle cx="18" cy="5" r="2"/><circle cx="12" cy="19" r="2"/><path d="M6 7v2a4 4 0 0 0 4 4h4a4 4 0 0 0 4-4V7m-6 6v4"/>',
 star:'<path d="m12 3 2.9 5.9 6.5 1-4.7 4.6 1.1 6.5-5.8-3.1L6.2 21l1.1-6.5-4.7-4.6 6.5-1z"/>',
 globe:'<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a17 17 0 0 0 0 18m0-18a17 17 0 0 1 0 18"/>',
 theme:'<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l2 2m10 10 2 2M5 19l2-2M17 7l2-2"/>',
 copy:'<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V4H4v12h4"/>',
 check:'<path d="m4 12 5 5L20 6"/>',
 arrow:'<path d="M4 12h15m-6-6 6 6-6 6"/>',
 external:'<path d="M13 3h8v8m0-8-11 11M10 5H3v16h16v-7"/>',
 windows:'<path d="M3 5l8-1v8H3zm10-1 8-1v9h-8zM3 14h8v7l-8-1zm10 0h8v9l-8-2z" fill="currentColor" stroke="none"/>',
 linux:'<path d="M7 15c0-3 2-6 2-8a3 3 0 1 1 6 0c0 2 2 5 2 8l3 4-3 2-5-2-5 2-3-2zM10 9h4"/>',
 apple:'<path d="M13 6c1-3 3-3 5-4-1 2-2 4-5 4zm0 2c3-3 7-1 8 2-4 2-3 6 0 8-2 4-5 4-8 2-3 2-7 1-9-4-3-6 1-10 5-9z"/>',
 menu:'<path d="M4 6h16M4 12h16M4 18h16"/>',
 sidebar:'<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16m7-12-4 4 4 4"/>',
 reset:'<path d="M3 12a9 9 0 1 1 3 6m-3-1v-6h6"/>',
 close:'<path d="M6 6l12 12M18 6 6 18"/>',
 search:'<circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/>'
};
const icon=(name,cls='')=>'<svg class="icon '+cls+'" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true">'+(icons[name]||icons.docs)+'</svg>';
export function highlight(code,lang){
 const keywords=new Set('fn let mut return if else while for true false record struct throw try catch move break continue import use as match'.split(' '));
 const types=new Set('int float string bool floats unit bigint decimal rational complex matrix'.split(' '));
 if(lang==='html'){
  const re=/(<!--[\s\S]*?-->|<\/?[A-Za-z][\w:-]*|(?:[A-Za-z_:][\w:.-]*)(?=\s*=)|"(?:[^"\n]*)"|'(?:[^'\n]*)'|\/?>)/g;
  return code.split(re).map((part,i)=>i%2?'<span class="tok-'+(part.startsWith('<!--')?'comment':part.startsWith('<')||part.endsWith('>')?'keyword':/^["']/.test(part)?'string':'type')+'">'+E(part)+'</span>':E(part)).join('');
 }
 if(lang==='css'){
  return code.split(/(\/\*[\s\S]*?\*\/|#[0-9a-fA-F]{3,8}\b|--[\w-]+|[.][a-zA-Z][\w-]*|\b\d+(?:\.\d+)?(?:px|rem|ms|%)?|[a-z-]+(?=\s*:))/g).map((part,i)=>i%2?'<span class="tok-'+(part.startsWith('/*')?'comment':part.startsWith('#')||/^\d/.test(part)?'number':part.startsWith('.')?'call':'type')+'">'+E(part)+'</span>':E(part)).join('');
 }
 const cli=lang==='sh';
 const re=cli?/(#[^\n]*|"(?:\\.|[^"\\])*"|'[^'\n]*'|--?[\w-]+|\b(?:inf|chmod|sha256sum|shasum|Get-FileHash)\b|\b\d+(?:\.\d+)?\b)/g:/(\/\/[^\n]*|\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\])*"|\b\d+(?:\.\d+)?\b|[A-Za-z_][\w]*|->|::|[+*/%<>=!&|^-]+)/g;
 let out='',last=0;
 for(const m of code.matchAll(re)){
  const token=m[0],i=m.index;out+=E(code.slice(last,i));last=i+token.length;
  let kind='';
  if(token.startsWith('//')||token.startsWith('/*')||token.startsWith('#'))kind='comment';
  else if(/^["']/.test(token))kind='string';
  else if(/^\d/.test(token))kind='number';
  else if(cli)kind=token.startsWith('-')?'type':'call';
  else if(keywords.has(token))kind='keyword';
  else if(types.has(token))kind='type';
  else if(/^\s*\(/.test(code.slice(last))||code[last]==='.')kind='call';
  else if(/^[+*/%<>=!&|^:-]/.test(token))kind='operator';
  out+=kind?'<span class="tok-'+kind+'">'+E(token)+'</span>':E(token);
 }
 return out+E(code.slice(last));
}
const split=s=>{
 // Sentence boundaries avoid decimal versions and paths; group short sentences
 // into readable cards, including CJK sentences without spaces.
 const pieces=s.match(/[^。！？]+[。！？]+|[^。！？]+$/gu)||[s];
 const result=[];
 for(const p of pieces){
  const a=p.trim().split(/(?<=[.!?])\s+(?=[\p{Lu}\p{Lo}\p{N}])/u);
  for(const item of a)if(item.trim())result.push(item.trim());
 }
 return result;
};
const list=a=>'<ul class="bullet-list">'+a.map(s=>'<li>'+E(s)+'</li>').join('')+'</ul>';
const group=(arr,n=3)=>Array.from({length:Math.ceil(arr.length/n)},(_,i)=>arr.slice(i*n,(i+1)*n));
export function renderPortal({root,data,ids,repo,website,canonical,assets,editors,editorNames,examples,quick,refs,set,full}){
 const registries=publishPackages(root,set,full);
 const catalog=libraryCatalog(root);
 const components=JSON.parse(fs.readFileSync(path.join(root,'uilibs/components.json'),'utf8'));
 const release=repo+'/releases/tag/v'+data.version;
 const downloads=repo+'/releases/download/v'+data.version+'/';
 const topicRoutes=['installation','language','build','science','projects','applications','tools','safety'];
 const read=p=>fs.readFileSync(path.join(root,p),'utf8');
 const brand=name=>read('page/assets/brands/'+name+'.svg').replace('<svg ','<svg class="ui-brand-icon" width="22" height="22" fill="currentColor" aria-hidden="true" focusable="false" ');

 const style=read('uilibs/infinite.css'),cssSource=cssProgram(style),samples=buildSamples(style);
 const nativeCatalog=JSON.parse(read('uilibs/native-samples/catalog.json'));
 set('uilibs/infinite-css.infy',cssSource);
 set('uilibs/example.infy',htmlProgram(read('uilibs/example.html')));
 // Publish an immutable, content-addressed copy of every UI runtime and download.
 // Stable legacy URLs remain available, but HTML must never mix a new document
 // with a cached previous CSS/JS revision during a GitHub Pages rollout.
 const portable=dir=>portableSource(read(dir+'main.infy'),read(dir+'ui/native.conf'));
 const uiAssets=new Map();
 const add=(file,content)=>uiAssets.set(file,content.trimEnd()+'\n');
 for(const f of ['infinite.css','tokens.json','components.json','example.html','controls.js','README.md','native-theme.rs','native-tokens.rs','native-components.json'])add('assets/uilibs/'+f,read('uilibs/'+f));
 add('assets/uilibs/native-kit/inf.toml',read('uilibs/native-kit/inf.toml'));
 add('assets/uilibs/native-kit/src/lib.infy',read('uilibs/native-kit/src/lib.infy'));
 add('assets/uilibs/native-kit/src/lib.infinite',read('uilibs/native-kit/src/lib.infy'));
 add('assets/uilibs/infinite-css.infy',cssSource);
 for(const app of ['calculator','block-shift','typing-practice'])for(const file of ['main.infy','ui/native.conf'])add('assets/apps/'+app+'/'+file,read('examples/desktop/'+app+'/'+file));
 add('assets/uilibs/native-samples/catalog.json',read('uilibs/native-samples/catalog.json'));
 for(const [key,entry] of Object.entries(nativeCatalog))if(entry.path){
  const base='uilibs/native-samples/'+key+'/';
  for(const f of ['main.infy','main.infinite','ui/native.conf'])add('assets/'+base+f,f==='main.infinite'?portable(base):read(base+f));
 }
 add('assets/uilibs/native/main.infy',read('examples/native_counter/main.infy'));
 add('assets/uilibs/native/main.infinite',read('examples/native_counter/main.infy'));
 add('assets/uilibs/native/ui/native.conf',read('examples/native_counter/ui/native.conf'));
 add('assets/uilibs/example.infy',htmlProgram(read('uilibs/example.html')));


 const convertJS=read('tools/ui-convert.mjs').replace('export function convert','function convert');
 const previewJS=read('tools/ui-preview.mjs').replace(/\/\/ Bounded interpreter[^]*?(?=\/\/ Only the converter)/,'').replaceAll('export function ','function ');
 add('assets/ui-convert.js','(()=>{\n'+convertJS+'\n'+previewJS+'\n('+mount.toString()+')(convert,bindStudio(document.currentScript.src));\n})();');
 const palettes=['light','dark'].map(mode=>{
  const token=mode==='dark'?':root[data-theme="dark"]':':root';
  const start=style.indexOf(token);
  return '#studio-preview[data-theme="'+mode+'"] '+style.slice(style.indexOf('{',start),style.indexOf('}',start)+1);
 });
 add('assets/ui-studio.css',read('tools/ui-studio.css')+'\n'+palettes.join('\n'));
 for(const [key,sample] of Object.entries(samples)){
  const base='assets/uilibs/samples/'+key;
  for(const ext of ['infy','css','html'])add(base+'.'+ext,sample[ext==='infy'?'inf':ext]);
  add(base+'.json',JSON.stringify({html:sample.html,css:sample.css},null,2));
  const native=nativeCatalog[sampleAliases[key]||key];
  if(native?.path)add(base+'.infinite',portable('uilibs/native-samples/'+native.path+'/'));
 }
 add('assets/uilibs/LICENSE.txt',read('LICENSE'));
 add('assets/uilibs/catalog.json',JSON.stringify({version:components.version,categories:catalogCategories.map(c=>({...c,labels:Object.fromEntries(ids.map(id=>[id,catalogLocale(id).categories[c.slug]]))})),aliases:sampleAliases,keywords:catalogKeywords},null,2));
 for(const f of ['NOTICE.md','material-web-LICENSE.txt','reui-LICENSE.md','material-elevation.scss','reui-button.tsx','reui-badge.tsx','reui-carousel.tsx','reui-slider.tsx'])add('assets/uilibs/third-party/'+f,read('uilibs/third-party/'+f));
 for(const f of fs.readdirSync(path.join(root,'page/assets/brands')).sort())add('assets/brands/'+f,read('page/assets/brands/'+f));
 for(const f of ['style.css','assets/appearance.js','assets/portal.js'])add(f,read('page/'+f));
 add('assets/libraries.json',JSON.stringify(catalog,null,2));
 const digest=createHash('sha256');
 for(const [file,content] of [...uiAssets].sort(([a],[b])=>a.localeCompare(b,'en'))){digest.update(file+'\0');digest.update(content+'\0')}
 const revision=digest.digest('hex').slice(0,24);
 if(!full)console.log('Expected portal revision',revision);
 const revisionRoot='assets/revisions/'+revision+'/';
 if(full){
  for(const [file,content] of uiAssets){
   if(file.startsWith('assets/uilibs/')||file==='assets/libraries.json')set('page/'+file,content);
   set('page/'+revisionRoot+file,content);
  }
 }
 function render(id,route,isRoot=false){
  const l=data.locales[id],t=locales[id],c=compare[id],x=extraLocale(id),legacy=legacyText(id);
  const category=route.startsWith('uilibs/')?route.slice(7):null,isUI=route==='uilibs'||!!category,catText=catalogLocale(id);
  const prefix=isRoot?'':route==='home'?'../':category?'../../../':'../../';
  const asset=file=>prefix+revisionRoot+file;
  const url=(r,lang=id)=>prefix+lang+'/'+(r==='home'?'':r+'/');
  const workspace=['studio','translator'].includes(route);
  const names={'ui-guide':id==='uz'?'UI va skriptlar':'UI & scripting',studio:'INFINITE Studio',translator:'HTML + CSS → INFINITE',home:t.home,docs:l.labels[2],installation:t.installation,language:l.labels[9],build:l.labels[10],projects:l.labels[12],science:l.labels[11],applications:l.labels[13],tools:l.labels[14],libs:t.libs,uilibs:t.ui,editors:t.editors,downloads:t.download,roadmap:t.roadmap,comparison:t.compare,releases:t.releases,safety:l.labels[15],license:l.labels[5],...Object.fromEntries(catalogCategories.map(g=>['uilibs/'+g.slug,catText.categories[g.slug]]))};
  const btn=(href,txt,ic='arrow',cls='ui-secondary',extra='')=>'<a class="ui-button '+cls+'" href="'+E(href)+'" '+extra+'>'+icon(ic)+E(txt)+'</a>';
  const link=(href,txt,ic='external')=>'<a class="inline-link" href="'+E(href)+'">'+E(txt)+icon(ic)+'</a>';
  const code=([lang,source],title)=>'<div class="code"><div class="code-head"><span>'+icon(lang==='sh'?'tools':'language')+'<b>'+E(title|| (lang==='sh'?'INFINITE CLI':lang==='css'?'CSS':lang==='html'?'HTML':'INFINITE'))+'</b></span><button class="copy" type="button" data-copy data-copied="'+E(t.copied)+'" aria-label="'+E(t.copy)+'">'+icon('copy')+'<span>'+E(t.copy)+'</span></button></div><pre dir="ltr"><code>'+highlight(source,lang)+'</code></pre></div>';
  const panel=(title,body,ic='docs')=>'<section class="ui-card"><h3 class="with-icon">'+icon(ic)+E(title)+'</h3>'+body+'</section>';
  const cards=arr=>'<div class="ui-grid'+(isUI?' gallery-grid':'')+'">'+arr.join('')+'</div>';
  const intro=(title,desc)=>'<div class="page-intro ui-page-heading"><p class="breadcrumb"><a href="'+url('home')+'">'+E(t.home)+'</a>'+icon('arrow')+(category?'<a href="'+url('uilibs')+'">'+E(names.uilibs)+'</a>'+icon('arrow'):'')+E(title)+'</p><h1>'+E(title)+'</h1>'+(desc?'<p class="lead">'+E(desc)+'</p>':'')+'</div>';
  const heading=(title,idx)=>'<h2 id="'+idx+'">'+E(title)+'</h2>';
  const refsFor=i=>'<div class="refs">'+refs[i].map(f=>link(canonical+f,f)).join('')+'</div>';
  const paragraphs=(s,n=3)=>'<div class="reading-grid">'+group(split(s),n).map(a=>'<div class="ui-card prose">'+a.map(x=>'<p>'+E(x)+'</p>').join('')+'</div>').join('')+'</div>';
  const short=s=>{const chars=Array.from(s);if(chars.length<=145)return s;const cut=chars.slice(0,143).join(''),space=cut.lastIndexOf(' ');return (space>90?cut.slice(0,space):cut)+'…'};
  const routeCard=(r,desc='')=>'<a class="route-card ui-surface-link" href="'+url(r)+'"><span class="route-icon">'+icon(r)+'</span><div><strong>'+E(names[r])+'</strong>'+(desc?'<p>'+E(short(desc))+'</p>':'')+'</div>'+icon('arrow','route-arrow')+'</a>';
  const notice=s=>'<aside class="ui-callout" data-variant="warning"><strong>'+icon('safety')+' '+E(t.caution)+'</strong><p>'+E(s)+'</p></aside>';
  const platforms=()=>'<div class="platform-grid ui-layout-grid">'+assets.map(([os,file,cmd,ic])=>'<article class="ui-card platform"><div class="platform-icon">'+brand(ic)+'</div><h3>'+E(os)+'</h3><p class="filename" dir="ltr">'+E(file)+'</p>'+btn(downloads+file,l.labels[3],'downloads','ui-primary')+'<a class="checksum" href="'+downloads+file+'.sha256">'+icon('safety')+' SHA-256</a></article>').join('')+'</div>';
  const editorCards=()=>cards(editors.map(e=>{const u=repo+'/releases/download/'+e.tag+'/'+e.asset;return '<article class="ui-card editor"><div class="with-icon">'+'<span class="editor-brand"><img class="editor-logo" src="'+asset('assets/brands/'+e.brand)+'" alt="" width="36" height="36"></span><h3>'+E(editorNames[e.id])+'</h3></div><p class="ui-muted" dir="ltr">'+E(e.tag)+'</p><p class="filename" dir="ltr">'+E(e.asset)+'</p><div class="ui-row">'+btn(u,l.labels[3],'downloads','ui-secondary')+link(u+'.sha256','SHA-256','safety')+link(repo+'/tree/main/Extension/'+(e.id==='cursor'?'cursor':e.id==='codium'?'vscodium':e.source),t.source)+'</div></article>'}));
  const hosting=()=>'<article class="ui-card hosting-preview"><h3 id="shared-host">INFINITE in Shared Host</h3><div class="hosting-logos"><span>'+brand('php')+'PHP</span><span>'+brand('python')+'Python</span></div><p>'+E(hostingNote(id))+'</p></article>';
  const releaseItems=a=>'<div class="release-items">'+a.map(s=>'<div class="release-item">'+icon('check')+'<p>'+E(s)+'</p></div>').join('')+'</div>';
  function install(){
   const content=split(l.sections[0]);const blocks=group(content,3);
   return intro(names.installation,'')+
    '<section aria-labelledby="platforms">'+heading(t.platform,'platforms')+platforms()+'</section>'+
    '<section>'+heading(t.steps,'steps')+'<div class="steps">'+blocks.map((a,i)=>'<article class="ui-card step"><span class="step-num">'+(i+1)+'</span><div>'+a.map(s=>'<p>'+E(s)+'</p>').join('')+'</div></article>').join('')+'</div></section>'+
    '<section>'+heading(t.verify,'verify')+cards(assets.map(([os,file,cmd])=>panel(os,code(['sh',cmd]),'safety')))+ '</section>'+
    '<section>'+heading(t.update,'update')+cards(assets.map(([os,file])=>panel(os,code(['sh',(os.startsWith('Windows')?'.\\': './')+file+' --yes --upgrade --lang '+id+' --no-editor\n'+(os.startsWith('Windows')?'.\\':'./')+file+' --yes --recover --lang '+id]),'installation')))+ '</section>'+
    '<section>'+heading(t.editors,'editors')+editorCards()+refsFor(0)+'</section>';
  }
  function gallery(){
   const words={
    en:['Unchecked','Checked','Disabled','Color picker','Number input','Date and time','Chatbox','Local echo only — no AI or network.','Message','Send','Loading','Notification','Clock','Scrollbar','Silent video and original test tone.','Open sample','Appearance','Options','Start'],
    uz:['Belgilanmagan','Belgilangan','Faolsiz','Rang tanlash','Raqam kiritish','Sana va vaqt','Chatbox','Faqat mahalliy aks-sado — AI yoki tarmoq yo‘q.','Xabar','Yuborish','Yuklanish','Bildirishnoma','Soat','Scroll paneli','Ovozsiz video va original test signali.','Namuna kodlari','Ko‘rinish','Variantlar','Boshlash'],
    ru:['Не выбрано','Выбрано','Отключено','Выбор цвета','Число','Дата и время','Чат','Только локальное эхо — без ИИ и сети.','Сообщение','Отправить','Загрузка','Уведомление','Часы','Прокрутка','Видео без звука и оригинальный тестовый тон.','Примеры кода','Оформление','Варианты','Запустить'],
    zh:['未选中','已选中','已禁用','颜色选择器','数字输入','日期和时间','聊天框','仅本地回显，无 AI 或网络。','消息','发送','加载','通知','时钟','滚动条','静音视频和原创测试音。','示例代码','外观','选项','开始'],
    es:['Sin marcar','Marcado','Desactivado','Selector de color','Entrada numérica','Fecha y hora','Chat','Solo eco local, sin IA ni red.','Mensaje','Enviar','Cargando','Notificación','Reloj','Desplazamiento','Vídeo silencioso y tono de prueba original.','Código de ejemplo','Apariencia','Opciones','Iniciar'],
    hi:['अचयनित','चयनित','निष्क्रिय','रंग चयन','संख्या इनपुट','तिथि और समय','चैटबॉक्स','केवल स्थानीय प्रतिध्वनि, AI या नेटवर्क नहीं।','संदेश','भेजें','लोडिंग','सूचना','घड़ी','स्क्रॉलबार','मूक वीडियो और मूल परीक्षण टोन।','उदाहरण कोड','रूप','विकल्प','शुरू'],
    ar:['غير محدد','محدد','معطل','اختيار اللون','إدخال الأرقام','التاريخ والوقت','محادثة','صدى محلي فقط دون ذكاء اصطناعي أو شبكة.','رسالة','إرسال','تحميل','إشعار','ساعة','التمرير','فيديو صامت ونغمة اختبار أصلية.','أمثلة الشيفرة','المظهر','خيارات','بدء'],
    fr:['Non coché','Coché','Désactivé','Sélecteur de couleur','Saisie numérique','Date et heure','Chat','Écho local uniquement, sans IA ni réseau.','Message','Envoyer','Chargement','Notification','Horloge','Défilement','Vidéo muette et signal de test original.','Code exemple','Apparence','Options','Démarrer'],
    pt:['Desmarcado','Marcado','Desativado','Seletor de cor','Entrada numérica','Data e hora','Chat','Eco local apenas, sem IA ou rede.','Mensagem','Enviar','Carregamento','Notificação','Relógio','Rolagem','Vídeo silencioso e tom de teste original.','Código de exemplo','Aparência','Opções','Iniciar'],
    de:['Nicht ausgewählt','Ausgewählt','Deaktiviert','Farbauswahl','Zahleneingabe','Datum und Uhrzeit','Chat','Nur lokales Echo, keine KI oder Netzwerk.','Nachricht','Senden','Laden','Benachrichtigung','Uhr','Scrollleiste','Stummes Video und eigener Testton.','Beispielcode','Darstellung','Optionen','Starten']
   }[id];
   const [unchecked,checked,disabled,colorName,numberName,dateName,chat,chatNote,message,send,loading,notification,clock,scroll,mediaNote,sampleLabel,appearance,options,start]=words;
   const opts='<option value="1">'+E(options)+' 1</option><option value="2">'+E(options)+' 2</option><optgroup label="'+E(options)+'"><option value="3">'+E(options)+' 3</option><option value="4" disabled>'+E(disabled)+'</option></optgroup>';
   const input=type=>'<label class="ui-field"><span>'+E(type)+'</span><input '+(type==='number'?'data-demo-number min="0" max="100" step="1" ':'')+'type="'+type+'" '+(type==='range'?'value="40"':type==='color'?'value="#6b7461"':type==='number'?'value="5"':type==='time'?'value="12:30:00" step="1"':type==='date'?'value="2026-12-31"':type==='datetime-local'?'value="2026-12-31T12:30"':type==='month'?'value="2026-12"':type==='week'?'value="2026-W53"':type==='password'?'autocomplete="new-password"':type==='email'?'placeholder="name@example.com"':type==='url'?'placeholder="https://example.com"':'')+'></label>';
   const inventory=components.groups.map(g=>'<details><summary>'+E(g.name)+' · '+g.elements.length+' HTML</summary><p>'+g.elements.map(e=>'<code>'+E(e)+'</code>').join(' ')+'</p><p>'+g.classes.map(e=>'<code>.'+E(e)+'</code>').join(' ')+'</p></details>').join('');
   const sample=(key,show=false)=>{
    const s=samples[key],base=asset('assets/uilibs/samples/'+key);
    const native=nativeCatalog[key],nbase='assets/uilibs/native-samples/'+key+'/';
    const labels=id==='uz'?{native:'Native INFINITE namunasi',partial:'Native INFINITE · qisman mos',web:'Hozircha faqat web',save:'Bitta .infinite fayli yetarli. Sozlamalarni ui/native.conf orqali almashtirish mumkin.'}:{native:'Native INFINITE example',partial:'Native INFINITE · partial parity',web:'Web only for now',save:'Save the self-contained .infinite file or use main.infy with ui/native.conf.'};
    const nativeBlock='<details class="ui-code-samples native-code-samples"><summary>'+E(labels[native.support])+'</summary>'+(native.note?'<p>'+E(id==='uz'?native.noteUz:native.note)+'</p>':'')+(native.path?btn(url('studio')+'#studio-'+key,'▶ Render','applications','ui-primary')+'<p>'+E(labels.save)+'</p>'+code(['inf',portable('uilibs/native-samples/'+key+'/')],'main.infy')+code(['text',read('uilibs/native-samples/'+key+'/ui/native.conf')],'ui/native.conf')+code(['sh','inf build main.infy -o app.infapp --engine infinite --ui native\ninf app-run app.infapp --no-open\ninf build main.infy -o app.exe --engine infinite --ui native\n# Linux: use -o app\n# Optional Rust AOT:\ninf emit-ui-rust main.infy ui/native.conf > app.rs'])+'<div class="ui-code-actions">'+btn(asset(nbase+'main.infy'),'Native .infy','downloads','ui-primary','download')+btn(asset(nbase+'main.infinite'),'Native .infinite','downloads','ui-secondary','download')+btn(asset(nbase+'ui/native.conf'),'ui/native.conf','downloads','ui-secondary','download')+'</div>':'')+'</details>';
    return '<details class="ui-code-samples web-code-samples"'+(show?' open':'')+'><summary>'+E(sampleLabel)+' · HTML / CSS / INFINITE</summary>'+
     code(['html',s.html],s.title+' · HTML')+code(['css',s.css],s.title+' · CSS')+code(['inf',s.inf],s.title+' · INFINITE .infy')+
     '<div class="ui-code-actions">'+btn(base+'.css','CSS','downloads','ui-secondary','download')+btn(base+'.infy','INFINITE .infy','downloads','ui-secondary','download')+btn(base+'.json','JSON · .infy','downloads','ui-secondary','download')+btn(base+'.html','HTML','downloads','ui-secondary','download')+'</div></details>'+nativeBlock;
   };
   const items=new Map();
   const add=(key,title,body,ic='uilibs')=>{if(items.has(key))throw Error('Duplicate component '+key);items.set(key,{key,title,body,ic})};
   const kitText=componentLocale(id);
   for(const g of componentGroups(id))for(const c of g.items)if(!['dateTimePicker'].includes(c.key))add(c.key,c.title,c.html);
   add('select','Select / option','<label class="ui-field"><span>'+E(options)+'</span><select id="demo-select" aria-label="'+E(options)+'">'+opts+'</select></label><label class="ui-field">Multiple<select multiple size="4">'+opts+'</select></label>');
   add('checks','Checkbox / radio / switch','<div class="ui-stack"><label><input id="demo-checkbox" type="checkbox"> '+E(unchecked)+'</label><label><input type="checkbox" checked> '+E(checked)+'</label><label><input type="checkbox" data-indeterminate> Indeterminate</label><label><input type="checkbox" disabled> '+E(disabled)+'</label><label><input type="checkbox" class="ui-switch"> Switch · '+E(unchecked)+'</label><label><input type="checkbox" class="ui-switch" checked> Switch · '+E(checked)+'</label><label><input type="radio" name="demo-choice" checked> A</label><label><input type="radio" name="demo-choice"> B</label><label><input type="radio" disabled> '+E(disabled)+'</label></div>');
   add('forms',t.forms,'<form class="input-grid" aria-label="'+E(t.forms)+'" data-demo-form>'+['text','tel','url','number','file'].map(input).join('')+'<label class="ui-field">'+E(disabled)+'<input type="number" value="0" disabled></label><label class="ui-field">Datalist<input list="ui-data"><datalist id="ui-data"><option value="INFINITE"><option value="Rust"><option value="Python"></option></datalist></label><label class="ui-field">Readonly<input readonly value="INFINITE"></label><label class="ui-field">'+E(disabled)+'<input disabled value="INFINITE"></label><fieldset><legend>Fieldset</legend><label><input type="checkbox" required> Required</label></fieldset><div class="ui-row"><button type="submit" class="ui-primary">Submit</button><button type="reset">Reset</button><output data-form-status></output></div></form>','tools');
   add('advancedForms',x.fields,advancedFields(id),'tools');
   add('fileStatus',x.fileStatus,fileStatusHtml(id),'applications');
   add('color',colorName,input('color'));
   add('datetime',dateName,'<div class="input-grid">'+['date','datetime-local','month','week','time'].map(input).join('')+'</div>','installation');
   add('navigation',x.navigation,navigationHtml,'menu');
   add('typography',t.typography,'<h2>Heading 2</h2><h3>Heading 3</h3><h4>Heading 4</h4><h5>Heading 5</h5><h6>Heading 6</h6><p><strong>Strong</strong> · <em>Emphasis</em> · <mark>Mark</mark> · <small>Small</small> · <del>Deleted</del> · <ins>Inserted</ins></p><p><abbr title="Application programming interface">API</abbr> · <code>fn main()</code> · <kbd>Enter</kbd> · <samp>stdout</samp> · H<sub>2</sub>O · x<sup>2</sup></p><blockquote>INFINITE UI</blockquote><p><ruby>無限<rt>むげん</rt></ruby> · <time datetime="2026-12-31">2026-12-31</time> · <data value="42">42</data></p><div class="ui-keyboard">'+['Esc','Tab','Q','W','E','R','A','S','D','F','Shift','Z','X','C','Ctrl','Alt','Space','Enter'].map(k=>'<kbd>'+k+'</kbd>').join('')+'</div>','docs');
   add('table',t.tables,'<div class="ui-table-wrap"><table><caption>HTML table</caption><thead><tr><th scope="col">Name</th><th scope="col">Type</th><th scope="col">Value</th></tr></thead><tbody><tr><th scope="row">radius</th><td>float</td><td>5.0</td></tr><tr><th scope="row">count</th><td>int</td><td>42</td></tr><tr><th scope="row">enabled</th><td>bool</td><td>true</td></tr></tbody><tfoot><tr><td colspan="3">INFINITE</td></tr></tfoot></table></div>','docs');
   add('frames','Canvas / iframe / figure','<div class="ui-stack"><figure><img src="'+prefix+'icon.svg" alt="INFINITE" width="120" height="120"><figcaption>INFINITE SVG</figcaption></figure><div class="ui-media-frame"><div class="ui-media-caption">Canvas</div><canvas data-demo-canvas width="320" height="150" aria-label="INFINITE graphic"></canvas></div><div class="ui-media-frame"><div class="ui-media-caption">Iframe</div><iframe data-demo-frame title="Local UI example" sandbox srcdoc="&lt;p&gt;INFINITE&lt;/p&gt;"></iframe></div></div>','applications');
   add('media','Audio / video','<p class="ui-muted">'+E(mediaNote)+'</p><div class="ui-stack"><div class="ui-media-player" data-ui-media><p class="ui-media-title">'+icon('tools')+'Audio · WAV</p><audio controls preload="metadata" src="'+prefix+'assets/media/test-tone.wav" aria-label="Audio preview"></audio></div><div class="ui-media-player" data-ui-media><p class="ui-media-title">'+icon('applications')+'Video · WebM</p><video controls preload="metadata" src="'+prefix+'assets/media/preview.webm" poster="'+prefix+'icon.svg" aria-label="Silent video preview"></video></div></div><div class="ui-code-actions">'+btn(prefix+'assets/media/test-tone.wav','WAV','downloads','ui-secondary','download')+btn(prefix+'assets/media/preview.webm','WebM','downloads','ui-secondary','download')+'</div>','applications');
   add('chat',chat,'<p class="ui-muted">'+E(chatNote)+'</p>'+chatHtml(id,'INFINITE · '+t.example),'applications');
   add('clock',clock,'<time class="ui-clock" data-ui-clock></time>','tools');
   add('scroll',scroll,'<div class="ui-scroll-demo" tabindex="0">'+Array.from({length:12},(_,i)=>'<p>INFINITE · '+(i+1)+'</p>').join('')+'</div>','tools');
   add('animations',catText.categories.animations,animationHtml(id),'reset');
   for(const key of Object.keys(compatibilityGroups))add(key,legacyGroupTitle(key,id),compatibilityHtml(key,{id,audio:prefix+'assets/media/test-tone.wav',video:prefix+'assets/media/preview.webm'}),'docs');
   for(const [key,item] of Object.entries(treeWorkflow(id)))add(key,item.title,item.html);
   const categories=catalogCategories.map(g=>({...g,title:catText.categories[g.slug],items:g.keys.map(k=>{const item=items.get(k);if(!item)throw Error('Missing catalog component '+k);return item})}));
   const canonicalKeys=categories.flatMap(g=>g.keys);
   if(new Set(canonicalKeys).size!==canonicalKeys.length||items.size!==canonicalKeys.length)throw Error('Unassigned or duplicate catalog item');
   const componentLink=(g,k)=>url('uilibs/'+g.slug)+'#component-'+k;
   const searchMarkup='<div class="ui-catalog-search" data-ui-catalog-search><label for="ui-catalog-search">'+E(catText.search)+'</label><div class="search-wrap">'+icon('search')+'<input id="ui-catalog-search" type="search" autocomplete="off" placeholder="'+E(catText.search)+'…" aria-controls="ui-catalog-results" aria-describedby="ui-catalog-count"></div><output id="ui-catalog-count" aria-live="polite"></output><div id="ui-catalog-results" class="ui-catalog-results" hidden><p data-catalog-empty hidden>'+E(catText.empty)+'</p><div class="ui-catalog-result-list">'+categories.flatMap(g=>[...g.items.map(item=>'<a class="ui-catalog-result" data-catalog-result data-search="'+E([item.title,g.title,g.slug,item.key,catalogKeywords[item.key]||'',...Object.keys(sampleAliases).filter(k=>sampleAliases[k]===item.key)].join(' '))+'" href="'+componentLink(g,item.key)+'"><span>'+E(item.title)+'</span><small>'+E(g.title)+'</small>'+icon('arrow')+'</a>'),'<a class="ui-catalog-result" data-catalog-result data-search="'+E(g.title+' '+g.slug)+'" href="'+url('uilibs/'+g.slug)+'"><span>'+E(g.title)+'</span>'+icon('arrow')+'</a>']).join('')+'</div></div></div>';
   const catalogNav='<nav class="ui-catalog-nav ui-navigation-surface" aria-label="'+E(catText.title)+'"><a href="'+url('uilibs')+'"'+(!category?' aria-current="page"':'')+'>'+E(catText.all)+'</a>'+categories.map(g=>'<a href="'+url('uilibs/'+g.slug)+'"'+(category===g.slug?' aria-current="page"':'')+'>'+E(g.title)+'</a>').join('')+'</nav>';
   const renderItem=item=>'<section class="ui-card ui-catalog-component" id="component-'+item.key+'" data-component-key="'+item.key+'"><h3 class="with-icon">'+icon(item.ic)+E(item.title)+'</h3>'+item.body+sample(item.key)+'</section>';
   const assets='<div class="ui-row assets">'+btn(asset('assets/uilibs/infinite.css'),'CSS','downloads','ui-primary','download')+btn(asset('assets/uilibs/infinite-css.infy'),'CSS → INFINITE .infy','downloads','ui-secondary','download')+btn(asset('assets/uilibs/controls.js'),'JS','downloads','ui-secondary','download')+btn(asset('assets/uilibs/tokens.json'),'tokens.json','downloads','ui-secondary','download')+btn(asset('assets/uilibs/components.json'),'components.json','downloads','ui-secondary','download')+btn(asset('assets/uilibs/catalog.json'),'catalog.json','downloads','ui-secondary','download')+btn(asset('assets/uilibs/example.html'),'HTML','downloads','ui-secondary','download')+btn(asset('assets/uilibs/example.infy'),'INFINITE .infy','downloads','ui-secondary','download')+btn(repo+'/tree/main/uilibs',t.source,'external')+'</div>';
   const nativeNote={
    uz:"Native INFINITE UI — brauzersiz ishlaydigan INFINITE executable. CSS rang tokenlari umumiy; to‘liq HTML/CSS renderer emas. Custom title bar hozircha faqat Windows uchun. Fayllarni main.infy va ui/native.conf sifatida saqlang. Yangi kompilyator versiyasi kerak.",
    en:"Native INFINITE UI — a browser-free INFINITE executable using shared CSS palette tokens, not a complete HTML/CSS renderer. Custom title bar is Windows-only. Save the files as main.infy and ui/native.conf. Requires the updated compiler.",
    ru:"Native INFINITE UI — приложение без браузера с общими цветовыми токенами CSS, не полный HTML/CSS-рендерер. Свой заголовок окна доступен только в Windows. Сохраните файлы как main.infy и ui/native.conf. Требуется обновлённый компилятор.",
    zh:"原生 INFINITE UI：共享 CSS 颜色变量的无浏览器应用，并非完整 HTML/CSS 渲染器。自定义标题栏仅支持 Windows。将文件保存为 main.infy 和 ui/native.conf。需要更新后的编译器。",
    es:"UI nativa INFINITE sin navegador, con colores CSS compartidos; no es un renderizador HTML/CSS completo. Barra de título personalizada solo en Windows. Guarda main.infy y ui/native.conf. Requiere el compilador actualizado.",
    hi:"ब्राउज़र के बिना INFINITE UI, साझा CSS रंग टोकन के साथ; पूर्ण HTML/CSS रेंडरर नहीं। कस्टम टाइटल बार केवल Windows पर। main.infy और ui/native.conf सहेजें। नया कंपाइलर आवश्यक है।",
    ar:"واجهة INFINITE أصلية دون متصفح بألوان CSS مشتركة، وليست محرك HTML/CSS كاملاً. شريط العنوان المخصص في Windows فقط. احفظ main.infy و ui/native.conf. يلزم المترجم المحدّث.",
    fr:"UI INFINITE native sans navigateur, avec couleurs CSS partagées ; pas de moteur HTML/CSS complet. Barre de titre personnalisée sous Windows uniquement. Enregistrez main.infy et ui/native.conf. Compilateur mis à jour requis.",
    pt:"UI Rust nativa sem navegador, com cores CSS compartilhadas; não é um renderizador HTML/CSS completo. Barra personalizada apenas no Windows. Salve main.infy e ui/native.conf. Requer compilador atualizado.",
    de:"Native INFINITE-UI ohne Browser mit gemeinsamen CSS-Farbwerten; kein vollständiger HTML/CSS-Renderer. Eigene Titelleiste nur unter Windows. main.infy und ui/native.conf speichern. Aktualisierter Compiler erforderlich."
   }[id];
   const nativeSection='<section>'+heading('Native INFINITE UI','native-rust')+'<p>'+E(nativeNote)+'</p><div class="ui-row assets">'+btn(asset('assets/uilibs/native/main.infy'),'main.infy','downloads','ui-primary','download')+btn(asset('assets/uilibs/native/main.infinite'),'main.infinite','downloads','ui-secondary','download')+btn(asset('assets/uilibs/native/ui/native.conf'),'native.conf','downloads','ui-secondary','download')+btn(asset('assets/uilibs/native-kit/src/lib.infy'),'UI library · .infy','downloads','ui-primary','download')+btn(asset('assets/uilibs/native-kit/src/lib.infinite'),'UI library · .infinite','downloads','ui-secondary','download')+btn(asset('assets/uilibs/native-kit/inf.toml'),'inf.toml','downloads','ui-secondary','download')+btn(asset('assets/uilibs/native-theme.rs'),'Rust · native-theme.rs','downloads','ui-secondary','download')+btn(asset('assets/uilibs/native-tokens.rs'),'Rust · native-tokens.rs','downloads','ui-secondary','download')+btn(asset('assets/uilibs/native-samples/catalog.json'),'Native catalog','downloads','ui-secondary','download')+btn(asset('assets/uilibs/native-components.json'),'native-components.json','downloads','ui-secondary','download')+'</div>'+code(['sh','inf build main.infy -o app.infapp --engine infinite --ui native\ninf app-run app.infapp --no-open\ninf build main.infy -o app.exe --engine infinite --ui native\n# Linux: use -o app\n# Optional Rust AOT:\ninf emit-ui-rust main.infy ui/native.conf > app.rs'])+code(['inf',read('examples/native_counter/main.infy')],'main.infy')+code(['text',read('examples/native_counter/ui/native.conf')],'ui/native.conf')+'</section>';
   const resources=workspaceNav()+assets+nativeSection+'<div class="design-preview"><div class="theme-swatch light"><span>'+E(t.light)+'</span><strong>INFINITE UI</strong><div><i></i><i></i><i></i></div></div><div class="theme-swatch dark"><span>'+E(t.dark)+'</span><strong>INFINITE UI</strong><div><i></i><i></i><i></i></div></div></div><section>'+heading(t.example,'web-build')+code(['sh','inf run uilibs/infinite-css.infy > infinite.css\ninf web-build uilibs/example.html uilibs/infinite.css -o ui-demo --script uilibs/controls.js\ninf web-build uilibs/example.infy uilibs/infinite.css -o inf-ui-demo --script uilibs/controls.js'])+'</section><section>'+heading('HTML / CSS / JSON','inventory')+inventory+'</section><div class="ui-upstream-links"><a href="'+asset('assets/uilibs/third-party/NOTICE.md')+'">Third-party notices</a><a href="'+asset('assets/uilibs/third-party/material-web-LICENSE.txt')+'">Material Web · Apache-2.0</a><a href="'+asset('assets/uilibs/third-party/reui-LICENSE.md')+'">ReUI · MIT</a></div>';
   if(!category){
    const oldAnchors={'kit-actions':'buttons','kit-inputs':'forms','kit-navigation':'navigation','kit-surfaces':'cards','kit-feedback':'feedback',controls:'buttons','date-time':'pickers',forms:'forms',typography:'typography',tables:'typography',media:'media',chat:'chat','advanced-fields':'forms',legacy:'legacy','source-examples':'resources','inventory':'resources','web-build':'resources'};
    const old='<div class="ui-catalog-legacy-anchors">'+Object.entries(oldAnchors).map(([hash,slug])=>'<a id="'+hash+'" data-catalog-alias href="'+url('uilibs/'+slug)+'">'+E(catText.categories[slug])+'</a>').join('')+'</div>';
    return intro(names.uilibs,t.uiNote)+searchMarkup+catalogNav+'<div class="ui-row">'+btn(url('studio'),'INFINITE Studio','applications','ui-primary')+btn(url('translator'),'HTML + CSS → INFINITE','applications','ui-secondary')+btn(url('uilibs/resources')+'#native-rust','Native INFINITE UI','applications','ui-primary')+'</div>'+'<section id="component-catalog" class="ui-catalog-landing"><h2>'+E(catText.title)+'</h2><div class="ui-catalog-categories">'+categories.map(g=>'<a class="ui-catalog-category ui-surface-link" href="'+url('uilibs/'+g.slug)+'"><span class="route-icon">'+icon(g.icon)+'</span><div><h3>'+E(g.title)+'</h3>'+(g.items.length?'<p>'+E(g.items.map(i=>i.title).join(' · '))+'</p>':'<p>CSS · JSON · INFINITE · HTML · MIT</p>')+'</div>'+icon('arrow')+'</a>').join('')+'</div></section>'+old;
   }
   const g=categories.find(x=>x.slug===category);if(!g)throw Error('Unknown UI category '+category);
   const legacySearch=category==='legacy'?notice(legacy.notice)+'<div class="legacy-search"><label class="ui-field" for="legacy-search">'+E(legacy.search)+'</label><input id="legacy-search" type="search" placeholder="ruby / applet / math" autocomplete="off"><output id="legacy-count" aria-live="polite"></output></div><p id="legacy-empty" hidden>'+E(legacy.empty)+'</p>':'';
   const index=categories.indexOf(g);
   const nextPrev='<nav class="ui-catalog-next" aria-label="'+E(catText.title)+'">'+(index>0?link(url('uilibs/'+categories[index-1].slug),categories[index-1].title,'arrow'):'')+(index+1<categories.length?link(url('uilibs/'+categories[index+1].slug),categories[index+1].title,'arrow'):'')+'</nav>';
   return intro(g.title,'')+searchMarkup+catalogNav+(category==='resources'?resources:legacySearch+'<section class="ui-catalog-section" id="component-catalog"><div class="gallery-grid'+(category==='legacy'?' legacy-gallery':'')+'">'+g.items.map(renderItem).join('')+'</div></section>')+nextPrev;
  }
  function workspaceNav(){
   return '<nav class="ui-row workspace-nav">'+['uilibs','translator','studio','ui-guide'].map(k=>btn(url(k),names[k],'applications',k===route?'ui-primary':'ui-secondary')).join('')+'</nav>';
  }
  function uiGuide(){
   const tr=(uz,en)=>id==='uz'?uz:en;
   const section=(title,desc,example='',lang='inf')=>panel(title,'<p>'+E(desc)+'</p>'+(example?code([lang,example],title):''));
   return workspaceNav()+intro(names['ui-guide'],tr('Avval kodni Studio’da Run bilan sinang. Keyin shu fayldan desktop ilova yarating.','Test the code with Run in Studio, then build a desktop app from the same file.'))+
   section(tr('1. Hisoblagich','1. Counter'),tr('view joriy holatdan ekran tuzadi. Har qator bitta element, maydonlar orasida \\t, qatorlar orasida \\n yoziladi. Tugma add_one funksiyasiga true yuboradi. Qaytgan son yangi holatga aylanadi va view qayta chaqiriladi.','view draws the current state. Use \\t between fields and \\n between elements. The button sends true to add_one. Its return value becomes the next state and triggers a fresh view.'),
   'fn view(n: int) -> string {\n    return "INFINITE-UI 1\\ncard\\nheading\\t" + convert.int_string(n) + "\\nbutton\\tadd_one\\tprimary\\nend";\n}\nfn add_one(n: int, pressed: bool) -> int {\n    if pressed { return n + 1; }\n    return n;\n}\nfn main() {}')+
   section(tr('2. Sozlama va build','2. Configuration and build'),tr('Kod faylini main.infinite deb saqlang. Auto .conf yoki ui-config holat, view va hodisalar ro‘yxatini yaratadi. CLI mavjud faylni almashtirmaydi. Hodisa nomi funksiya nomiga teng. Boshqa nom, yorliq yoki boshlang‘ich holat kerak bo‘lsa ui/native.conf ni tahrirlang.','Save as main.infinite. Auto .conf or ui-config derives state, view and events. The CLI preserves existing files. Event IDs match function names. Edit ui/native.conf for aliases, labels or custom initial state.'),
   'inf check main.infinite\ninf ui-config main.infinite --state 0\ninf build main.infinite -o counter.exe --ui native','sh')+
   section(tr('3. Rang va o‘lcham','3. Palette and dimensions'),tr('Quyidagi satrlarni sozlamaga qo‘shing. Mavjud kalitni almashtiring. Ajratgich bitta TAB. Ranglar #RRGGBB formatida. width 360–1200, height eng kam balandlik 100–2400. gap elementlar oralig‘i, padding ichki joy, radius burchak yumaloqligi 0–48 px. control-height 32–128, font-size 10–32, heading-size 12–48. shadow 0 bo‘lsa soya yo‘q, 16 eng kuchli.','Append these tab-separated settings, replacing duplicate keys. Use #RRGGBB colors. Width 360–1200, minimum height 100–2400. Gap, padding and corner radius 0–48 px. Control height 32–128, body 10–32, heading 12–48. Shadow depth ranges from 0 (off) to 16.'),
   'theme\tdark\nwidth\t520\nheight\t320\nbackground\t#111210\nsurface\t#191b18\nraised\t#22241f\nforeground\t#eeefe9\nmuted\t#b6bbb2\nborder\t#41453f\naccent\t#b3efbd\non-accent\t#102616\npadding\t16\ngap\t8\nradius\t12\nshadow\t6\ncontrol-height\t44\nfont-size\t15\nheading-size\t23')+
   section(tr('4. Joylashuv va animatsiya','4. Layout and animation'),tr('Har bir guruhni end bilan yoping. column vertikal, row yonma-yon, grid kataklar, card va panel fon beradi. heading, caption, text, code, badge, callout, divider, spacer va progress 0–100 ishlaydi. widget harakatlari tayyor effektlar. Quyidagi qatorlarni view satriga qo‘shing.','Close each group with end. Use column, row, grid, card or panel. Leaves include heading, caption, text, code, badge, callout, divider, spacer and progress 0–100. Widget animations are presets. Add the following rows to the view string.'),
   'row\\nbadge\\tA\\nbadge\\tB\\nend\\nprogress\\t75\\nwidget\\tpulse')+
   section(tr('5. Hodisalar','5. Events'),tr('button, switch va checkbox bool yuboradi. slider va number 0–100 oralig‘idagi int yuboradi. select, time, date, color va password string yuboradi. timed-input matnining birinchi sakkiz raqami millisekund. Kiruvchi matndagi TAB va yangi qatorlarni ekranga qo‘shishdan oldin almashtiring.','Buttons, switches and checkboxes send bool. Sliders and number controls send int from 0 to 100. Select, time, date, color and password send string. The first eight digits of timed-input are elapsed milliseconds. Replace tabs and newlines in user input before composing the tree.'),
   'fn set_level(old: int, value: int) -> int {\n    if value < 0 { return old; }\n    return value;\n}\n// slider\\tset_level\\t50')+
   section(tr('6. Konsol va kutubxonalar','6. Console and imports'),tr('Desktopda avval inf lib install ringx buyrug‘ini bajaring. Alohida faylda use buyruqlarini funksiyalardan oldin yozing. let mut o‘zgaruvchini yangilashga ruxsat beradi. while shart rost ekan takrorlaydi. Studio Run hisoblashni ishchi oqimda bajaradi. Stop uni to‘xtatadi. Fayl tizimi, tarmoq va FFI uchun desktop vositalari kerak.','On desktop, run inf lib install ringx first. Place use declarations before functions in standalone files. let mut permits assignment. while repeats while the condition holds. Run executes in a worker. Stop ends the session. Filesystem, network and FFI require desktop tools.'),
   'use ringx;\nfn main() {\n    let mut i = 0;\n    while i < 4 {\n        print(ringx.previous(i, 4));\n        i = i + 1;\n    }\n}')+
   section(tr('Studio boshqaruvi','Studio controls'),tr('Ctrl + Enter kodni ishga tushiradi. Auto funksiyalarni aniqlaydi. Console faqat main ni chaqiradi, Native UI esa view va hodisalarni ishlatadi. Kengaytirish oynasidan Esc bilan chiqing.','Ctrl + Enter runs the program. Auto detects the view. Console runs main. Native UI uses the view and event handlers. Escape leaves expanded mode.'))+
   section(tr('7. JavaScript tarjimasi','7. Translating JavaScript'),tr('Faqat konsol uchun HTML va CSS ni bo‘shating. Hisoblagich uchun HTML maydoniga <output id="v">0</output><button id="up">+</button> qo‘ying. JavaScript maydoniga quyidagi kodni yozing. Tarjimon skriptni bajarmaydi. JS · for namunasida butun sonli funksiya va sikl bor. Murakkab DOM, async va tashqi modullar qo‘llanmaydi.','For console scripts clear HTML and CSS. For a counter use <output id="v">0</output><button id="up">+</button> and the JavaScript below. Translation never evaluates the script. Try JS · for for integer functions and loops. Complex DOM, async and external modules are unsupported.'),
   'let n = 0;\ndocument.getElementById("up").addEventListener("click", () => {\n  n++;\n  document.getElementById("v").textContent = n;\n});','js');
  }
  function body(){
   if(route==='ui-guide')return uiGuide();
   if(workspace)return workspaceNav()+(route==='studio'?studioMarkup(id,nativeCatalog):workbench(id));
   if(route==='home')return '<section class="hero"><div class="hero-content"><p class="version"><span class="version-dot"></span>v'+data.version+' <span>· '+E(l.labels[20])+'</span></p><h1>INFINITE<span class="hero-dot">.</span></h1><p class="hero-tagline">'+E(l.tagline)+'</p><p class="lead">'+E(l.intro)+'</p><div class="ui-row hero-actions">'+btn(url('downloads'),l.labels[3],'downloads','ui-primary')+btn(url('docs'),l.labels[2],'docs')+btn(repo+'/fork',t.fork,'fork')+btn(repo,t.star,'star')+'</div></div><div class="hero-code">'+code(examples[1],'main.infy · INFINITE')+'</div></section>'+
    '<div class="stat-strip ui-surface"><a href="'+url('libs')+'"><b>'+catalog.length+'</b><span>'+E(t.libs)+' (.infy)</span></a><a href="'+url('science')+'"><b>426</b><span>API</span></a><a href="'+url('editors')+'"><b>'+editors.length+'</b><span>'+E(t.editors)+'</span></a><a href="'+url('docs')+'"><b>'+ids.length+'</b><span>'+E(t.language)+'</span></a></div>'+
    '<section id="guide"><div class="section-title"><h2>'+E(l.labels[2])+'</h2>'+link(url('docs'),l.labels[7],'arrow')+'</div><div class="route-grid">'+['installation','language','build','projects','science','applications','libs','uilibs','tools','roadmap','comparison','editors'].map(r=>routeCard(r)).join('')+'</div></section>'+
    '<section id="downloads"><div class="section-title"><h2>'+E(t.download)+'</h2>'+link(url('downloads'),t.assets,'arrow')+'</div>'+platforms()+'</section>'+
    '<section id="new"><div class="section-title"><h2>'+E(l.labels[0])+' <span class="ui-badge">v'+data.version+'</span></h2>'+link(url('releases'),t.releases,'arrow')+'</div>'+releaseItems(l.new)+'</section>'+
    '<section id="systems"><div class="section-title"><h2>'+E(l.labels[1])+'</h2>'+link(url('releases'),l.labels[6],'arrow')+'</div>'+releaseItems(l.existing)+'</section>'+
    '<section id="license" class="license-strip">'+icon('license')+'<div><h2>MIT</h2><p>'+E(l.labels[5])+'</p></div>'+btn(url('license'),l.labels[5],'arrow')+'</section>';
   if(route==='docs')return intro(names.docs,l.intro)+'<section>'+heading(l.labels[7],'quick')+code(quick)+'</section><section>'+heading(l.labels[2],'guide')+'<div class="route-grid">'+topicRoutes.map((r,i)=>routeCard(r,split(l.sections[i])[0])).join('')+'</div></section><div class="ui-row">'+btn(repo+'/tree/main/docs/'+id,'Markdown','docs')+btn(canonical+'REFERENCE.md',t.api,'external')+'</div>';
   if(route==='installation')return install();
   if(route==='downloads')return intro(names.downloads,'')+platforms()+'<section>'+heading(({en:'Standalone desktop apps',uz:'Mustaqil desktop ilovalar',ru:'Автономные приложения',zh:'独立桌面应用',es:'Aplicaciones de escritorio',hi:'स्वतंत्र डेस्कटॉप ऐप',ar:'تطبيقات سطح المكتب',fr:'Applications de bureau',pt:'Aplicativos desktop',de:'Eigenständige Desktop-Apps'})[id],'applications')+'<p>'+E(({en:'One launcher for three apps',uz:'Uchta ilova uchun bitta ishga tushirgich',ru:'Один лаунчер для трёх приложений',zh:'三个应用共用一个启动器',es:'Un lanzador para tres aplicaciones',hi:'तीन ऐप के लिए एक लॉन्चर',ar:'مشغّل واحد لثلاثة تطبيقات',fr:'Un lanceur pour trois applications',pt:'Um inicializador para três aplicativos',de:'Ein Starter für drei Apps'})[id])+'</p><p>Calculator · Block Shift · Typing Practice</p>'+cards([['Windows x64','infinite-desktop-examples-windows-x64.zip'],['Linux x64','infinite-desktop-examples-linux-x64.tar.gz'],['macOS Apple Silicon','infinite-desktop-examples-macos-arm64.tar.gz']].map(([os,file])=>panel(os,'<div class="ui-row">'+btn(downloads+file,t.download,'downloads','ui-primary')+btn(downloads+file+'.sha256','SHA-256','verify')+'</div>','applications')))+'</section>'+'<section>'+heading(t.verify,'verify')+cards(assets.map(([os,file,cmd])=>panel(os,code(['sh',cmd]),'safety')))+'</section><section>'+heading(t.installation,'setup')+routeCard('installation',split(l.sections[0])[0])+'</section><section>'+heading(t.editors,'editors')+editorCards()+'</section>'+btn(release,t.releases,'external');
   if(route==='editors')return intro(names.editors,'')+paragraphs(split(l.sections[6]).filter(s=>/VSIX|VS Code|VSCodium|Cursor|LSP|Sublime Text/.test(s)).join(' '),2)+editorCards()+'<section>'+heading(t.installation,'setup')+routeCard('installation')+link(repo+'/tree/main/Extension',t.source)+'</section>';
   if(route==='libs'){
    const instructions={
     en:'Install only the libraries you use. The CLI verifies manifest and source hashes before installation. Run verify to check a local copy.',
     uz:'Kerakli kutubxonalarni alohida o‘rnating. CLI avval manifest va manba kodining xeshlarini tekshiradi. Mahalliy nusxani verify bilan tekshiring.',
     ru:'Устанавливайте библиотеки отдельно. CLI проверяет хеши манифеста и исходного кода. Команда verify проверяет локальную копию.',
     zh:'按需安装库。CLI 会在安装前检查清单和源代码的哈希值。使用 verify 验证本地副本。',
     es:'Instala solo las bibliotecas necesarias. La CLI comprueba los hashes del manifiesto y el código fuente. Usa verify para revisar la copia local.',
     hi:'केवल ज़रूरी लाइब्रेरी इंस्टॉल करें। CLI मैनिफ़ेस्ट और सोर्स कोड के हैश जाँचता है। स्थानीय कॉपी जाँचने के लिए verify चलाएँ।',
     ar:'ثبّت المكتبات المطلوبة فقط. تفحص الأداة بصمات ملف التعريف والمصدر قبل التثبيت. استخدم verify لفحص النسخة المحلية.',
     fr:'Installez les bibliothèques à la demande. La CLI vérifie les empreintes du manifeste et du code source. Utilisez verify pour contrôler la copie locale.',
     pt:'Instale apenas as bibliotecas necessárias. A CLI verifica os hashes do manifesto e do código-fonte. Use verify para conferir a cópia local.',
     de:'Bibliotheken einzeln installieren. Die CLI prüft die Hashwerte von Manifest und Quelltext vor der Installation. Mit verify die lokale Kopie prüfen.'
    };
    const registryLinks=registries.map(({file,digest})=>'<div class="ui-row">'+
      btn(prefix+'packages/'+file,file,'downloads','ui-secondary','download')+
      link(prefix+'packages/'+file+'.sha256','SHA-256','verify')+
      '<code dir="ltr" style="overflow-wrap:anywhere">'+digest+'</code></div>').join('');
    const extensions=registries[1].entries.map(({name,version,dir})=>{
     const alias=name.replace(/^ext_/,'');
     return '<div class="ui-row"><strong>'+alias+'</strong><small>v'+version+'</small>'+
      link(prefix+'packages/'+dir+'src/lib.infy','lib.infy','downloads')+
      '<code dir="ltr">inf lib install '+alias+'</code>'+
      '<details><summary>'+E(t.update)+'</summary>'+code(['sh','inf lib update '+alias+' '+version+' '+registries[1].digest])+'</details></div>';
    }).join('');
    return intro(names.libs,instructions[id])+'<div class="ui-row assets">'+btn(asset('assets/libraries.json'),'libraries.json','downloads','ui-primary','download')+btn(canonical+'REFERENCE.md',t.api,'docs')+'</div>'+code(['sh','inf lib list\ninf lib install geomx\ninf lib verify geomx\ninf lib update geomx'])+
     '<details><summary>stdlib · '+registries[1].entries.length+'</summary>'+extensions+'</details>'+
     '<details><summary>GitHub Pages · SHA-256</summary>'+registryLinks+'</details>'+'<div class="filter-bar"><label class="ui-field" for="lib-search">'+E(t.filter)+'</label><div class="search-wrap">'+icon('search')+'<input id="lib-search" type="search" placeholder="'+E(t.search)+'" autocomplete="off"></div><output id="lib-count" aria-live="polite">'+catalog.length+'</output></div><p id="lib-empty" hidden>'+E(t.noResults)+'</p><div class="library-grid">'+catalog.map(pkg=>'<article class="ui-card library" id="library-'+E(pkg.name)+'" data-library="'+E(pkg.name+' '+pkg.description[id]+' '+pkg.signatures.join(' '))+'"><div class="library-title"><span class="route-icon">'+icon('libs')+'</span><div><h2>'+E(pkg.name)+'</h2><small>v'+E(pkg.version)+' · .infy</small></div></div><p>'+E(pkg.description[id])+'</p>'+code(['inf',pkg.signatures.join('\n')],pkg.name+' · API')+code(['sh','inf lib install '+pkg.name+'\ninf lib verify '+pkg.name+'\ninf lib update '+pkg.name+' '+pkg.version+' '+registries[0].digest])+
     '<div class="ui-row">'+link(repo+'/blob/main/'+pkg.source,t.source)+
     btn(prefix+'packages/'+pkg.name+'/'+pkg.version+'/src/lib.infy','lib.infy','downloads','ui-secondary','download')+
     btn(prefix+'packages/'+pkg.name+'/'+pkg.version+'/inf.toml','inf.toml','downloads','ui-secondary','download')+'</div></article>').join('')+'</div>';
   }
   if(isUI)return gallery();
   if(route==='roadmap')return intro(names.roadmap,t.roadmapNote)+'<div class="roadmap-grid"><section>'+heading(t.available,'available')+'<div class="roadmap-track">'+l.existing.concat(l.new).map(s=>'<article class="ui-card roadmap-item"><span class="status-icon good">'+icon('check')+'</span><p>'+E(s)+'</p></article>').join('')+'</div></section><section>'+heading(t.planned,'planned')+'<div class="roadmap-track">'+roadmap[id].map(s=>'<article class="ui-card roadmap-item"><span class="status-icon">'+icon('roadmap')+'</span><p>'+E(s)+'</p></article>').join('')+'</div>'+hosting()+'</section></div>'+btn(repo+'/blob/main/ROADMAP.md',t.source,'external');
   if(route==='comparison'){
    const rows=[['INFINITE',c.static,c.vm,c.move,c.alpha],['Rust',c.static,c.rust,c.ownership,c.mature],['Python',c.dynamic,c.python,c.runtime,c.mature],['JavaScript',c.dynamic,c.js,c.gc,c.mature],['Go',c.static,c.go,c.gc,c.mature]];
    return intro(names.comparison,t.comparisonNote)+'<div class="ui-table-wrap comparison"><table><thead><tr>'+[t.language,t.types,t.execution,t.memory,t.ecosystem].map(s=>'<th scope="col">'+E(s)+'</th>').join('')+'</tr></thead><tbody>'+rows.map((r,i)=>'<tr'+(i===0?' class="infinite-row"':'')+'><th scope="row">'+E(r[0])+'</th>'+r.slice(1).map(x=>'<td>'+E(x)+'</td>').join('')+'</tr>').join('')+'</tbody></table></div><section>'+heading(names.language,'language')+paragraphs(l.sections[1],3)+code(examples[1])+routeCard('language')+'</section><section>'+heading(names.safety,'safety')+notice(split(l.sections[7]).slice(0,3).join(' '))+routeCard('safety')+'</section>';
   }
   if(route==='releases')return intro(names.releases,'')+'<section id="new"><div class="release-heading"><span class="ui-badge">'+E(l.labels[0])+'</span><h2>v'+data.version+'</h2>'+btn(release,t.releases,'external')+'</div>'+releaseItems(l.new)+'</section><section id="systems">'+heading(l.labels[1],'existing')+releaseItems(l.existing)+'</section><section id="history">'+heading(l.labels[6],'old-releases')+'<div class="release-timeline">'+[...data.history].reverse().map(h=>'<article class="ui-card"><div class="section-title"><h3>v'+E(h.version)+'</h3>'+link(repo+'/releases/tag/v'+h.version,t.releases)+'</div>'+releaseItems(h.features[id])+'</article>').join('')+'</div></section>'+btn(repo+'/releases',l.labels[18],'external');
   if(route==='license')return intro(names.license,'MIT')+paragraphs(l.sections[7],3)+'<section class="ui-card"><pre dir="ltr">'+E(read('LICENSE'))+'</pre>'+btn(prefix+'LICENSE.txt','MIT License','downloads','ui-primary','download')+' '+link(asset('assets/brands/README.md'),'Brand assets / licenses')+'</section>'+btn(repo+'/fork',t.fork,'fork');
   const index=topicRoutes.indexOf(route);
   if(index<0)throw Error('Unknown route '+route);
   const extra=route==='language'||route==='tools'?btn(url('translator'),'HTML + CSS → INFINITE')+(route==='tools'?code(['sh','inf menu\ninf update check\ninf update download EXISTING-DIRECTORY']):''):route==='build'?code(['sh','inf new demo\ninf build-project demo -o demo-build --profile release --backend native\ninf verify-build demo-build']):route==='projects'?routeCard('libs'):route==='applications'?hosting()+routeCard('uilibs'):route==='science'?routeCard('libs'):'';
   return intro(names[route],'')+'<section>'+paragraphs(l.sections[index],3)+'</section><section>'+heading(t.example,'example')+code(examples[index])+extra+'</section><section>'+heading(t.api,'reference')+refsFor(index)+'</section>';
  }
  const globalSearchRows=[...routes.map(r=>({label:names[r],scope:'INFINITE',href:url(r),keywords:r,icon:r})),...catalogCategories.map(g=>({label:catText.categories[g.slug],scope:t.ui,href:url('uilibs/'+g.slug),keywords:g.slug+' '+g.keys.join(' '),icon:g.icon})),...catalogCategories.flatMap(g=>g.keys.map(k=>({label:treeWorkflow(id)[k]?.title||samples[k]?.title||k,scope:catText.categories[g.slug],href:url('uilibs/'+g.slug)+'#component-'+k,keywords:k+' '+(catalogKeywords[k]||''),icon:g.icon}))),...catalog.map(pkg=>({label:pkg.name,scope:t.libs,href:url('libs')+'#library-'+pkg.name,keywords:pkg.description[id],icon:'libs'}))];
  const closeSearch={en:'Close',uz:'Yopish',ru:'Закрыть',zh:'关闭',es:'Cerrar',hi:'बंद करें',ar:'إغلاق',fr:'Fermer',pt:'Fechar',de:'Schließen'}[id];
  const globalSearch='<dialog class="site-search-dialog" id="site-search-dialog" aria-labelledby="site-search-title"><div class="site-search-head"><h2 id="site-search-title">'+E(t.search)+'</h2><form method="dialog"><button class="ui-icon-action" type="submit" aria-label="'+E(closeSearch)+'" title="'+E(closeSearch)+'">'+icon('close')+'</button></form></div><div class="search-wrap">'+icon('search')+'<input id="site-search-input" type="search" placeholder="'+E(t.search)+'…" aria-label="'+E(t.search)+'" autocomplete="off" aria-controls="site-search-results"><button type="button" class="ui-icon-action" data-site-search-clear hidden aria-label="'+E(closeSearch)+'">'+icon('close')+'</button></div><p class="site-search-meta"><output id="site-search-count" aria-live="polite"></output><kbd>Esc</kbd></p><p id="site-search-empty" hidden>'+E(({en:'No matching results',uz:'Mos natijalar topilmadi',ru:'Ничего не найдено',zh:'未找到匹配结果',es:'No se encontraron resultados',hi:'कोई मिलान नहीं मिला',ar:'لا توجد نتائج مطابقة',fr:'Aucun résultat correspondant',pt:'Nenhum resultado encontrado',de:'Keine passenden Ergebnisse'})[id])+'</p><nav id="site-search-results" aria-label="'+E(t.search)+'">'+globalSearchRows.map(row=>'<a class="site-search-result" data-site-result data-keywords="'+E(row.keywords)+'" href="'+E(row.href)+'">'+icon(row.icon)+'<span><strong>'+E(row.label)+'</strong><small>'+E(row.scope)+'</small></span>'+icon('arrow')+'</a>').join('')+'</nav></dialog>';
  const navItems=['docs','language','libs','uilibs','downloads','roadmap','comparison','releases'];
  const navLink=r=>'<a class="side-link ui-navigation-link" href="'+url(r)+'" title="'+E(names[r])+'" aria-label="'+E(names[r])+'"'+(route===r?' aria-current="page"':r==='uilibs'&&category?' aria-current="location"':'')+'>'+icon(r)+'<span>'+E(names[r])+'</span></a>';
  const sidebar='<aside class="sidebar ui-navigation-surface" id="site-navigation"><div class="sidebar-tools"><button type="button" data-sidebar-reset aria-label="'+E(x.reset)+'" title="'+E(x.reset)+'">'+icon('reset')+'</button><button type="button" data-sidebar-toggle data-expand="'+E(x.expand)+'" data-collapse="'+E(x.collapse)+'" aria-expanded="true" aria-controls="site-navigation" aria-label="'+E(x.collapse)+'" title="'+E(x.collapse)+'">'+icon('sidebar')+'</button></div><nav aria-label="'+E(t.menu)+'"><div class="side-group">'+['home','docs','installation','language','build','projects','science','applications','tools'].map(navLink).join('')+'</div><div class="side-group">'+['libs','uilibs','editors','downloads'].map(navLink).join('')+'</div><div class="side-group">'+['roadmap','comparison','releases','safety','license'].map(navLink).join('')+'</div></nav></aside><div class="sidebar-resize" data-sidebar-resize role="separator" tabindex="0" aria-orientation="vertical" aria-controls="site-navigation" aria-label="'+E(x.resize)+'" aria-valuemin="168" aria-valuemax="360" aria-valuenow="224"></div>';
  return '<!doctype html>\n<html lang="'+id+'" dir="'+l.dir+'"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light dark"><meta name="infinite-ui-revision" content="'+revision+'"><meta name="description" content="'+E(l.intro)+'"><title>INFINITE — '+E(route==='home'?l.tagline:names[route])+'</title><link rel="icon" href="'+prefix+'icon.svg" type="image/svg+xml"><link rel="stylesheet" href="'+asset('assets/uilibs/infinite.css')+'"><link rel="stylesheet" href="'+asset('style.css')+'">'+ids.map(k=>'<link rel="alternate" hreflang="'+k+'" href="'+website+k+'/'+(route==='home'?'':route+'/')+'">').join('')+(workspace||category==='resources'?'<link rel="stylesheet" href="'+asset('assets/ui-studio.css')+'"><script src="'+asset('assets/ui-convert.js')+'" defer></script>':'')+'<script src="'+asset('assets/appearance.js')+'"></script><script src="'+asset('assets/portal.js')+'" defer></script><script src="'+asset('assets/uilibs/controls.js')+'" defer></script></head><body>\n<a class="skip" href="#main">'+E(t.skip)+'</a><header class="top ui-appbar"><div class="top-inner"><a class="brand" href="'+url('home')+'"><span class="brand-symbol" aria-hidden="true">∞</span><span>INFINITE</span></a><nav class="top-nav ui-navigation-surface" aria-label="'+E(t.menu)+'">'+navItems.slice(0,5).map(r=>'<a href="'+url(r)+'"'+(route===r?' aria-current="page"':r==='uilibs'&&category?' aria-current="location"':'')+'>'+E(names[r])+'</a>').join('')+'</nav><div class="header-actions ui-command-bar"><button type="button" class="icon-action ui-icon-action" data-site-search-open aria-label="'+E(t.search)+'" title="'+E(t.search)+' (Ctrl+K)" >'+icon('search')+'<span class="search-label">'+E(t.search)+'</span><kbd>Ctrl K</kbd></button><a class="icon-action ui-icon-action" href="'+repo+'" aria-label="'+E(l.labels[4])+'" title="'+E(l.labels[4])+'">'+brand('github')+'</a><a class="icon-action ui-icon-action" href="'+repo+'/fork" aria-label="'+E(t.fork)+'" title="'+E(t.fork)+'">'+icon('fork')+'</a><label class="select-wrap">'+icon('globe')+'<span class="ui-visually-hidden">'+E(t.language)+'</span><select id="site-language" aria-label="'+E(t.language)+'">'+ids.map(k=>'<option lang="'+k+'" value="'+url(route,k)+'"'+(k===id?' selected':'')+'>'+E(data.locales[k].name)+'</option>').join('')+'</select></label><label class="select-wrap theme-control">'+icon('theme')+'<span class="ui-visually-hidden">'+E(t.theme)+'</span><select id="site-theme" aria-label="'+E(t.theme)+'"><option value="system">'+E(t.system)+'</option><option value="light">'+E(t.light)+'</option><option value="dark">'+E(t.dark)+'</option></select></label></div></div></header>'+globalSearch+'<div class="site-shell"><details class="mobile-menu"><summary>'+icon('menu')+E(t.menu)+'</summary><nav>'+routes.map(navLink).join('')+'</nav></details>'+(workspace||route==='home'?'':sidebar)+'<main id="main" class="'+(workspace?'workspace-main':route==='home'?'home-main':'page-main')+'" tabindex="-1">'+body()+'</main></div><footer class="footer ui-navigation-surface"><div class="footer-inner"><div class="footer-brand"><a class="brand" href="'+url('home')+'"><span class="brand-symbol" aria-hidden="true">∞</span> INFINITE</a><small>© 2026 KBRDevUz &amp; INFINITE contributors · MIT<br>'+E(data.version)+'</small></div>'+[['docs',['installation','language','build','projects','libs','uilibs']],['downloads',['editors','releases','roadmap','comparison','safety']],['license',['license']]].map(([heading,items])=>'<section class="footer-group"><h3><a href="'+url(heading)+'">'+E(names[heading])+'</a></h3>'+items.map(r=>'<a href="'+url(r)+'">'+E(names[r])+'</a>').join('')+(heading==='license'?link(repo,'GitHub','github')+link(repo+'/fork',t.fork,'fork')+link(repo+'/issues',l.labels[17]):'')+'</section>').join('')+'</div></footer></body></html>';
 }
 const redirect=target=>'<!doctype html>\n<html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta http-equiv="refresh" content="0; url='+E(target)+'"><link rel="canonical" href="'+E(target)+'"><title>INFINITE UI</title></head><body><a href="'+E(target)+'">INFINITE UI</a></body></html>\n';
 if(full)for(const suffix of ['',...catalogCategories.map(g=>g.slug+'/')])set('page/uilib/'+suffix+'index.html',redirect((suffix?'../../':'../')+'en/uilibs/'+suffix));
 for(const id of ids){
  set('page/'+id+'/index.html',render(id,'home'));
  if(full)for(const route of [...routes.slice(1),...catalogRoutes,'studio','translator','ui-guide'])set('page/'+id+'/'+route+'/index.html',render(id,route));
  if(full)for(const suffix of ['',...catalogCategories.map(g=>g.slug+'/')])set('page/'+id+'/uilib/'+suffix+'index.html',redirect('../../'+(suffix?'../':'')+id+'/uilibs/'+suffix));
 }
 set('page/index.html',render('en','home',true));
}
