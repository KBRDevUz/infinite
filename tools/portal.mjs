import fs from 'node:fs';
import path from 'node:path';
import {locales,compare,roadmap} from './portal-locales.mjs';
import {libraryCatalog} from './portal-libraries.mjs';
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
 search:'<circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/>'
};
const icon=(name,cls='')=>'<svg class="icon '+cls+'" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true">'+(icons[name]||icons.docs)+'</svg>';
export function highlight(code,lang){
 const keywords=new Set('fn let mut return if else while for true false record struct throw try catch move break continue import use as match'.split(' '));
 const types=new Set('int float string bool floats unit bigint decimal rational complex matrix'.split(' '));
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
 const catalog=libraryCatalog(root);
 const components=JSON.parse(fs.readFileSync(path.join(root,'uilibs/components.json'),'utf8'));
 const release=repo+'/releases/tag/v'+data.version;
 const downloads=repo+'/releases/download/v'+data.version+'/';
 const topicRoutes=['installation','language','build','science','projects','applications','tools','safety'];
 const read=p=>fs.readFileSync(path.join(root,p),'utf8');
 if(full){
  for(const f of ['infinite.css','tokens.json','components.json','example.html','example.inf','README.md'])set('page/assets/uilibs/'+f,read('uilibs/'+f));
  // Exact public CSS and metadata; one stylesheet for website and web-build.
  set('page/assets/libraries.json',JSON.stringify(catalog,null,2));
  set('page/assets/uilibs/LICENSE.txt',read('LICENSE'));
 }
 function render(id,route,isRoot=false){
  const l=data.locales[id],t=locales[id],c=compare[id];
  const prefix=isRoot?'':route==='home'?'../':'../../';
  const url=(r,lang=id)=>prefix+lang+'/'+(r==='home'?'':r+'/');
  const names={home:t.home,docs:l.labels[2],installation:t.installation,language:l.labels[9],build:l.labels[10],projects:l.labels[12],science:l.labels[11],applications:l.labels[13],tools:l.labels[14],libs:t.libs,uilibs:t.ui,editors:t.editors,downloads:t.download,roadmap:t.roadmap,comparison:t.compare,releases:t.releases,safety:l.labels[15],license:l.labels[5]};
  const btn=(href,txt,ic='arrow',cls='ui-secondary',extra='')=>'<a class="ui-button '+cls+'" href="'+E(href)+'" '+extra+'>'+icon(ic)+E(txt)+'</a>';
  const link=(href,txt,ic='external')=>'<a class="inline-link" href="'+E(href)+'">'+E(txt)+icon(ic)+'</a>';
  const code=([lang,source],title)=>'<div class="code"><div class="code-head"><span>'+icon(lang==='sh'?'tools':'language')+'<b>'+E(title|| (lang==='sh'?'INFINITE CLI':'INFINITE'))+'</b></span><button class="copy" type="button" data-copy data-copied="'+E(t.copied)+'" aria-label="'+E(t.copy)+'">'+icon('copy')+'<span>'+E(t.copy)+'</span></button></div><pre dir="ltr"><code>'+highlight(source,lang)+'</code></pre></div>';
  const panel=(title,body,ic='docs')=>'<section class="ui-card"><h3 class="with-icon">'+icon(ic)+E(title)+'</h3>'+body+'</section>';
  const cards=arr=>'<div class="ui-grid">'+arr.join('')+'</div>';
  const intro=(title,desc)=>'<div class="page-intro"><p class="breadcrumb"><a href="'+url('home')+'">'+E(t.home)+'</a>'+icon('arrow')+E(title)+'</p><h1>'+E(title)+'</h1>'+(desc?'<p class="lead">'+E(desc)+'</p>':'')+'</div>';
  const heading=(title,idx)=>'<h2 id="'+idx+'">'+E(title)+'</h2>';
  const refsFor=i=>'<div class="refs">'+refs[i].map(f=>link(canonical+f,f)).join('')+'</div>';
  const paragraphs=(s,n=3)=>'<div class="reading-grid">'+group(split(s),n).map(a=>'<div class="ui-card prose">'+a.map(x=>'<p>'+E(x)+'</p>').join('')+'</div>').join('')+'</div>';
  const routeCard=(r,desc='')=>'<a class="route-card" href="'+url(r)+'"><span class="route-icon">'+icon(r)+'</span><div><strong>'+E(names[r])+'</strong>'+(desc?'<p>'+E(desc)+'</p>':'')+'</div>'+icon('arrow','route-arrow')+'</a>';
  const notice=s=>'<aside class="ui-callout" data-variant="warning"><strong>'+icon('safety')+' '+E(t.caution)+'</strong><p>'+E(s)+'</p></aside>';
  const platforms=()=>'<div class="platform-grid">'+assets.map(([os,file,cmd,ic])=>'<article class="ui-card platform"><div class="platform-icon">'+icon(ic)+'</div><h3>'+E(os)+'</h3><p class="filename" dir="ltr">'+E(file)+'</p>'+btn(downloads+file,l.labels[3],'downloads','ui-primary')+'<a class="checksum" href="'+downloads+file+'.sha256">'+icon('safety')+' SHA-256</a></article>').join('')+'</div>';
  const editorCards=()=>cards(editors.map(e=>{const u=repo+'/releases/download/'+e.tag+'/'+e.asset;return '<article class="ui-card editor"><div class="with-icon">'+icon('editors')+'<h3>'+E(editorNames[e.id])+'</h3></div><p class="ui-muted" dir="ltr">'+E(e.tag)+'</p><p class="filename" dir="ltr">'+E(e.asset)+'</p><div class="ui-row">'+btn(u,l.labels[3],'downloads','ui-secondary')+link(u+'.sha256','SHA-256','safety')+'</div></article>'}));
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
   const opts='<option value="1">Option 1</option><option value="2">Option 2</option><option value="3">Option 3</option>';
   const input=type=>'<label class="ui-field"><span>'+E(type)+'</span><input type="'+type+'" '+(type==='range'?'value="40"':type==='color'?'value="#39bde8"':type==='number'?'value="5"':type==='password'?'autocomplete="new-password"':type==='email'?'placeholder="name@example.com"':type==='url'?'placeholder="https://example.com"':'')+'></label>';
   const inventory=components.groups.map(g=>'<details><summary>'+E(g.name)+' · '+g.elements.length+' HTML</summary><p>'+g.elements.map(e=>'<code>'+E(e)+'</code>').join(' ')+'</p><p>'+g.classes.map(e=>'<code>.'+E(e)+'</code>').join(' ')+'</p></details>').join('');
   return intro(names.uilibs,t.uiNote)+
    '<div class="ui-row assets">'+btn(prefix+'assets/uilibs/infinite.css','CSS','downloads','ui-primary','download')+btn(prefix+'assets/uilibs/tokens.json','tokens.json','downloads','ui-secondary','download')+btn(prefix+'assets/uilibs/components.json','components.json','downloads','ui-secondary','download')+btn(prefix+'assets/uilibs/example.html','HTML','downloads','ui-secondary','download')+btn(prefix+'assets/uilibs/example.inf','INFINITE .inf','downloads','ui-secondary','download')+btn(repo+'/tree/main/uilibs',t.source,'external')+'</div>'+
    '<div class="design-preview"><div class="theme-swatch light"><span>'+E(t.light)+'</span><strong>INFINITE UI</strong><div><i></i><i></i><i></i></div></div><div class="theme-swatch dark"><span>'+E(t.dark)+'</span><strong>INFINITE UI</strong><div><i></i><i></i><i></i></div></div></div>'+
    '<section>'+heading(t.example,'web-build')+code(['sh','inf web-build uilibs/example.html uilibs/infinite.css -o ui-demo\ninf web-build uilibs/example.inf uilibs/infinite.css -o inf-ui-demo'])+'</section>'+
    '<section>'+heading(t.controls,'controls')+cards([
     panel('Button', '<div class="ui-row"><button type="button" class="ui-primary" data-demo-action>'+E(t.example)+'</button><button type="button" data-demo-action>Secondary</button><button type="button" class="ui-danger" data-demo-action>Danger</button><button type="button" disabled>Disabled</button></div><p role="status" data-demo-status></p>','uilibs'),
     panel('Select / option','<label class="ui-field">Select<select>'+opts+'</select></label><label class="ui-field">Multiple<select multiple size="3">'+opts+'</select></label>','uilibs'),
     panel('Checkbox / radio / switch','<div class="ui-stack"><label><input type="checkbox" checked> Checkbox</label><label><input type="checkbox" class="ui-switch"> Switch</label><label><input type="radio" name="demo-choice" checked> A</label><label><input type="radio" name="demo-choice"> B</label></div>','uilibs'),
     panel('Progress / meter','<div class="ui-stack"><progress value="65" max="100" aria-label="Progress"></progress><meter min="0" max="100" value="40" aria-label="Meter"></meter><label class="ui-field">Range <input type="range" min="0" max="100" value="40" data-demo-range></label><output data-range-output>40</output></div>','tools'),
     panel('Details / dialog','<details><summary>'+E(t.example)+'</summary>'+E(t.uiNote)+'</details><button type="button" data-open-dialog>Dialog</button><dialog id="ui-dialog"><h3>Dialog</h3><p>'+E(t.uiNote)+'</p><form method="dialog"><button class="ui-primary" type="submit">OK</button></form></dialog>','applications'),
     panel(t.keyboard,'<div class="ui-keyboard">'+['Esc','Tab','Q','W','E','R','A','S','D','F','Shift','Z','X','C','Ctrl','Alt','Space','Enter'].map(k=>'<kbd>'+k+'</kbd>').join('')+'</div>','tools')
    ])+'</section>'+
    '<section>'+heading(t.forms,'forms')+'<div class="ui-card"><form class="input-grid" aria-label="'+E(t.forms)+'" data-demo-form>'+['text','search','email','tel','url','password','number','color','date','datetime-local','month','week','time','file'].map(input).join('')+'<label class="ui-field">Datalist<input list="ui-data"><datalist id="ui-data"><option value="INFINITE"><option value="Rust"><option value="Python"></datalist></label><label class="ui-field">Textarea<textarea rows="3" placeholder="..."></textarea></label><label class="ui-field">Readonly<input readonly value="INFINITE"></label><label class="ui-field">Disabled<input disabled value="INFINITE"></label><fieldset><legend>Fieldset</legend><label><input type="checkbox" required> Required</label></fieldset><div class="ui-row"><button type="submit" class="ui-primary">Submit</button><button type="reset">Reset</button><output data-form-status></output></div></form></div></section>'+
    '<section>'+heading(t.typography,'typography')+cards([panel('HTML','<h2>Heading 2</h2><h3>Heading 3</h3><h4>Heading 4</h4><h5>Heading 5</h5><h6>Heading 6</h6><p><strong>Strong</strong> · <em>Emphasis</em> · <mark>Mark</mark> · <small>Small</small> · <del>Deleted</del> · <ins>Inserted</ins></p><p><abbr title="Application programming interface">API</abbr> · <code>fn main()</code> · <kbd>Enter</kbd> · <samp>stdout</samp> · H<sub>2</sub>O · x<sup>2</sup></p><blockquote>INFINITE UI</blockquote><p><ruby>無限<rt>むげん</rt></ruby> · <time datetime="2026-12-31">2026-12-31</time> · <data value="42">42</data></p>','docs'),panel(t.layout,'<div class="ui-stack"><ul><li>Item 1</li><li>Item 2</li></ul><ol><li>Step 1</li><li>Step 2</li></ol><dl><dt>INFINITE</dt><dd>.inf</dd></dl><hr><div class="ui-callout" data-variant="success">Success</div><div class="ui-callout" data-variant="warning">Warning</div><div class="ui-callout" data-variant="danger">Error</div></div>','uilibs')])+'</section>'+
    '<section>'+heading(t.tables,'tables')+'<div class="ui-table-wrap"><table><caption>HTML table</caption><thead><tr><th scope="col">Name</th><th scope="col">Type</th><th scope="col">Value</th></tr></thead><tbody><tr><th scope="row">radius</th><td>float</td><td>5.0</td></tr><tr><th scope="row">count</th><td>int</td><td>42</td></tr></tbody><tfoot><tr><td colspan="3">INFINITE</td></tr></tfoot></table></div></section>'+
    '<section>'+heading(t.media,'media')+cards([panel('Picture / figure','<figure><img src="'+prefix+'icon.svg" alt="INFINITE" width="120" height="120"><figcaption>INFINITE SVG</figcaption></figure>','applications'),panel('Canvas / iframe','<canvas data-demo-canvas width="280" height="100" aria-label="INFINITE graphic"></canvas><iframe title="Local UI example" sandbox srcdoc="&lt;p style=&quot;font:16px system-ui;padding:12px&quot;&gt;INFINITE&lt;/p&gt;" width="280" height="75"></iframe>','applications'),panel('Audio / video','<audio controls aria-label="Audio preview"></audio><video controls aria-label="Video preview" width="230" height="110" poster="'+prefix+'icon.svg"></video><p class="ui-muted">HTML audio / video</p>','applications')])+'</section>'+
    '<section>'+heading(t.legacy,'legacy')+notice(t.uiNote)+cards([panel('HTML 1–4','<p><span class="legacy-acronym" title="HTML">ACRONYM</span> · <span class="legacy-big">BIG</span> · <span class="legacy-font">FONT</span> · <span class="legacy-strike">STRIKE</span> · <span class="legacy-tt">TT</span></p><div class="legacy-center">CENTER</div><ul class="legacy-dir"><li>DIR</li></ul><pre class="legacy-listing">LISTING / XMP / PLAINTEXT</pre>','docs'),panel('Compatibility','<div class="ui-stack"><span class="legacy-marquee">MARQUEE — static</span><span class="legacy-blink">BLINK — static</span><span class="legacy-frame">FRAMESET / FRAME — inert</span><span class="legacy-applet">APPLET — inert</span><label class="ui-field">ISINDEX<input class="legacy-isindex" type="search" placeholder="Search"></label></div>','safety')])+'</section>'+
    '<section>'+heading('HTML / CSS / JSON','inventory')+inventory+'</section>';
  }
  function body(){
   if(route==='home')return '<section class="hero"><div class="hero-content"><p class="version"><span class="version-dot"></span>v'+data.version+' <span>· '+E(l.labels[20])+'</span></p><h1>INFINITE<span class="hero-dot">.</span></h1><p class="hero-tagline">'+E(l.tagline)+'</p><p class="lead">'+E(l.intro)+'</p><div class="ui-row hero-actions">'+btn(url('downloads'),l.labels[3],'downloads','ui-primary')+btn(url('docs'),l.labels[2],'docs')+btn(repo+'/fork',t.fork,'fork')+'</div></div><div class="hero-code">'+code(examples[1],'main.inf · INFINITE')+'</div></section>'+
    '<div class="stat-strip"><a href="'+url('libs')+'"><b>'+catalog.length+'</b><span>'+E(t.libs)+' (.inf)</span></a><a href="'+url('science')+'"><b>426</b><span>API</span></a><a href="'+url('editors')+'"><b>'+editors.length+'</b><span>'+E(t.editors)+'</span></a><a href="'+url('docs')+'"><b>'+ids.length+'</b><span>'+E(t.language)+'</span></a></div>'+
    '<section id="guide"><div class="section-title"><h2>'+E(l.labels[2])+'</h2>'+link(url('docs'),l.labels[7],'arrow')+'</div><div class="route-grid">'+['installation','language','build','projects','science','applications','libs','uilibs','tools','roadmap','comparison','editors'].map(r=>routeCard(r)).join('')+'</div></section>'+
    '<section id="downloads"><div class="section-title"><h2>'+E(t.download)+'</h2>'+link(url('downloads'),t.assets,'arrow')+'</div>'+platforms()+'</section>'+
    '<section id="new"><div class="section-title"><h2>'+E(l.labels[0])+' <span class="ui-badge">v'+data.version+'</span></h2>'+link(url('releases'),t.releases,'arrow')+'</div>'+releaseItems(l.new)+'</section>'+
    '<section id="systems"><div class="section-title"><h2>'+E(l.labels[1])+'</h2>'+link(url('releases'),l.labels[6],'arrow')+'</div>'+releaseItems(l.existing)+'</section>'+
    '<section id="license" class="license-strip">'+icon('license')+'<div><h2>MIT</h2><p>'+E(l.labels[5])+'</p></div>'+btn(url('license'),l.labels[5],'arrow')+'</section>';
   if(route==='docs')return intro(names.docs,l.intro)+'<section>'+heading(l.labels[7],'quick')+code(quick)+'</section><section>'+heading(l.labels[2],'guide')+'<div class="route-grid">'+topicRoutes.map((r,i)=>routeCard(r,split(l.sections[i])[0])).join('')+'</div></section><div class="ui-row">'+btn(repo+'/tree/main/docs/'+id,'Markdown','docs')+btn(canonical+'REFERENCE.md',t.api,'external')+'</div>';
   if(route==='installation')return install();
   if(route==='downloads')return intro(names.downloads,'')+platforms()+'<section>'+heading(t.verify,'verify')+cards(assets.map(([os,file,cmd])=>panel(os,code(['sh',cmd]),'safety')))+'</section><section>'+heading(t.installation,'setup')+routeCard('installation',split(l.sections[0])[0])+'</section><section>'+heading(t.editors,'editors')+editorCards()+'</section>'+btn(release,t.releases,'external');
   if(route==='editors')return intro(names.editors,'')+paragraphs(split(l.sections[6]).filter(s=>/VSIX|VS Code|VSCodium|Cursor|LSP|Sublime Text/.test(s)).join(' '),2)+editorCards()+'<section>'+heading(t.installation,'setup')+routeCard('installation')+link(repo+'/tree/main/Extension',t.source)+'</section>';
   if(route==='libs')return intro(names.libs,t.catalogNote)+'<div class="ui-row assets">'+btn(prefix+'assets/libraries.json','libraries.json','downloads','ui-primary','download')+btn(canonical+'REFERENCE.md',t.api,'docs')+'</div>'+code(['sh','inf new demo\ninf pkg list\ninf pkg builtin demo geomx\ninf lock demo\ninf check demo'])+'<div class="filter-bar"><label class="ui-field" for="lib-search">'+E(t.filter)+'</label><div class="search-wrap">'+icon('search')+'<input id="lib-search" type="search" placeholder="'+E(t.search)+'" autocomplete="off"></div><output id="lib-count" aria-live="polite">'+catalog.length+'</output></div><p id="lib-empty" hidden>'+E(t.noResults)+'</p><div class="library-grid">'+catalog.map(pkg=>'<article class="ui-card library" data-library="'+E(pkg.name+' '+pkg.description[id]+' '+pkg.signatures.join(' '))+'"><div class="library-title"><span class="route-icon">'+icon('libs')+'</span><div><h2>'+E(pkg.name)+'</h2><small>v'+E(pkg.version)+' · .inf</small></div></div><p>'+E(pkg.description[id])+'</p>'+code(['inf',pkg.signatures.join('\n')],pkg.name+' · API')+code(['sh','inf pkg builtin demo '+pkg.name])+link(repo+'/blob/main/'+pkg.source,t.source)+'</article>').join('')+'</div>';
   if(route==='uilibs')return gallery();
   if(route==='roadmap')return intro(names.roadmap,t.roadmapNote)+'<div class="roadmap-grid"><section>'+heading(t.available,'available')+'<div class="roadmap-track">'+l.existing.concat(l.new).map(s=>'<article class="ui-card roadmap-item"><span class="status-icon good">'+icon('check')+'</span><p>'+E(s)+'</p></article>').join('')+'</div></section><section>'+heading(t.planned,'planned')+'<div class="roadmap-track">'+roadmap[id].map(s=>'<article class="ui-card roadmap-item"><span class="status-icon">'+icon('roadmap')+'</span><p>'+E(s)+'</p></article>').join('')+'</div></section></div>'+btn(repo+'/blob/main/ROADMAP.md',t.source,'external');
   if(route==='comparison'){
    const rows=[['INFINITE',c.static,c.vm,c.move,c.alpha],['Rust',c.static,c.rust,c.ownership,c.mature],['Python',c.dynamic,c.python,c.runtime,c.mature],['JavaScript',c.dynamic,c.js,c.gc,c.mature],['Go',c.static,c.go,c.gc,c.mature]];
    return intro(names.comparison,t.comparisonNote)+'<div class="ui-table-wrap comparison"><table><thead><tr>'+[t.language,t.types,t.execution,t.memory,t.ecosystem].map(s=>'<th scope="col">'+E(s)+'</th>').join('')+'</tr></thead><tbody>'+rows.map((r,i)=>'<tr'+(i===0?' class="infinite-row"':'')+'><th scope="row">'+E(r[0])+'</th>'+r.slice(1).map(x=>'<td>'+E(x)+'</td>').join('')+'</tr>').join('')+'</tbody></table></div><section>'+heading(names.language,'language')+paragraphs(l.sections[1],3)+code(examples[1])+routeCard('language')+'</section><section>'+heading(names.safety,'safety')+notice(split(l.sections[7]).slice(0,3).join(' '))+routeCard('safety')+'</section>';
   }
   if(route==='releases')return intro(names.releases,'')+'<section id="new"><div class="release-heading"><span class="ui-badge">'+E(l.labels[0])+'</span><h2>v'+data.version+'</h2>'+btn(release,t.releases,'external')+'</div>'+releaseItems(l.new)+'</section><section id="systems">'+heading(l.labels[1],'existing')+releaseItems(l.existing)+'</section><section id="history">'+heading(l.labels[6],'old-releases')+'<div class="release-timeline">'+[...data.history].reverse().map(h=>'<article class="ui-card"><div class="section-title"><h3>v'+E(h.version)+'</h3>'+link(repo+'/releases/tag/v'+h.version,t.releases)+'</div>'+releaseItems(h.features[id])+'</article>').join('')+'</div></section>'+btn(repo+'/releases',l.labels[18],'external');
   if(route==='license')return intro(names.license,'MIT')+paragraphs(l.sections[7],3)+'<section class="ui-card"><pre dir="ltr">'+E(read('LICENSE'))+'</pre>'+btn(prefix+'LICENSE.txt','MIT License','downloads','ui-primary','download')+'</section>'+btn(repo+'/fork',t.fork,'fork');
   const index=topicRoutes.indexOf(route);
   if(index<0)throw Error('Unknown route '+route);
   const extra=route==='build'?code(['sh','inf new demo\ninf build-project demo -o demo-build --profile release --backend native\ninf verify-build demo-build']):route==='tools'?code(['sh','inf menu\ninf update check\ninf update download EXISTING-DIRECTORY']):route==='projects'?routeCard('libs'):route==='applications'?routeCard('uilibs'):route==='science'?routeCard('libs'):'';
   return intro(names[route],'')+'<section>'+paragraphs(l.sections[index],3)+'</section><section>'+heading(t.example,'example')+code(examples[index])+extra+'</section><section>'+heading(t.api,'reference')+refsFor(index)+'</section>';
  }
  const navItems=['docs','language','libs','uilibs','downloads','roadmap','comparison','releases'];
  const navLink=r=>'<a class="side-link" href="'+url(r)+'"'+(route===r?' aria-current="page"':'')+'>'+icon(r)+'<span>'+E(names[r])+'</span></a>';
  const sidebar='<aside class="sidebar" id="site-navigation"><nav aria-label="'+E(t.menu)+'"><div class="side-group">'+['home','docs','installation','language','build','projects','science','applications','tools'].map(navLink).join('')+'</div><div class="side-group">'+['libs','uilibs','editors','downloads'].map(navLink).join('')+'</div><div class="side-group">'+['roadmap','comparison','releases','safety','license'].map(navLink).join('')+'</div></nav></aside>';
  return '<!doctype html>\n<html lang="'+id+'" dir="'+l.dir+'"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light dark"><meta name="description" content="'+E(l.intro)+'"><title>INFINITE — '+E(route==='home'?l.tagline:names[route])+'</title><link rel="icon" href="'+prefix+'icon.svg" type="image/svg+xml"><link rel="stylesheet" href="'+prefix+'assets/uilibs/infinite.css"><link rel="stylesheet" href="'+prefix+'style.css">'+ids.map(k=>'<link rel="alternate" hreflang="'+k+'" href="'+website+k+'/'+(route==='home'?'':route+'/')+'">').join('')+'<script src="'+prefix+'assets/appearance.js"></script><script src="'+prefix+'assets/portal.js" defer></script></head><body>\n<a class="skip" href="#main">'+E(t.skip)+'</a><header class="top"><div class="top-inner"><a class="brand" href="'+url('home')+'"><img src="'+prefix+'icon.svg" width="38" height="38" alt=""><span>INFINITE</span></a><nav class="top-nav" aria-label="'+E(t.menu)+'">'+navItems.slice(0,5).map(r=>'<a href="'+url(r)+'"'+(route===r?' aria-current="page"':'')+'>'+E(names[r])+'</a>').join('')+'</nav><div class="header-actions"><a class="icon-action" href="'+repo+'" aria-label="'+E(l.labels[4])+'" title="'+E(l.labels[4])+'">'+icon('star')+'</a><a class="icon-action" href="'+repo+'/fork" aria-label="'+E(t.fork)+'" title="'+E(t.fork)+'">'+icon('fork')+'</a><label class="select-wrap">'+icon('globe')+'<span class="ui-visually-hidden">'+E(t.language)+'</span><select id="site-language" aria-label="'+E(t.language)+'">'+ids.map(k=>'<option lang="'+k+'" value="'+url(route,k)+'"'+(k===id?' selected':'')+'>'+E(data.locales[k].name)+'</option>').join('')+'</select></label><label class="select-wrap theme-control">'+icon('theme')+'<span class="ui-visually-hidden">'+E(t.theme)+'</span><select id="site-theme" aria-label="'+E(t.theme)+'"><option value="system">'+E(t.system)+'</option><option value="light">'+E(t.light)+'</option><option value="dark">'+E(t.dark)+'</option></select></label></div></div></header><div class="site-shell"><details class="mobile-menu"><summary>'+icon('menu')+E(t.menu)+'</summary><nav>'+routes.map(navLink).join('')+'</nav></details>'+(route==='home'?'':sidebar)+'<main id="main" class="'+(route==='home'?'home-main':'page-main')+'" tabindex="-1">'+body()+'</main></div><footer class="footer"><div class="footer-inner"><a class="brand" href="'+url('home')+'"><img src="'+prefix+'icon.svg" width="30" height="30" alt=""> INFINITE</a><div class="footer-links">'+['docs','libs','uilibs','roadmap','comparison','releases','license'].map(r=>'<a href="'+url(r)+'">'+E(names[r])+'</a>').join('')+link(repo+'/fork',t.fork,'fork')+link(repo+'/issues',l.labels[17])+'</div><small>© 2026 KBRDevUz &amp; INFINITE contributors · MIT</small></div></footer></body></html>';
 }
 for(const id of ids){
  set('page/'+id+'/index.html',render(id,'home'));
  if(full)for(const route of routes.slice(1))set('page/'+id+'/'+route+'/index.html',render(id,route));
 }
 set('page/index.html',render('en','home',true));
}
