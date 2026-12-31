#!/usr/bin/env node
// Deterministic, zero-dependency documentation and GitHub Pages builder.
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {execFileSync} from 'node:child_process';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const source='docs/content.json';
const ids=['en','uz','ru','zh','es','hi','ar','fr','pt','de'];
const repo='https://github.com/KBRDevUz/infinite';
const website='https://kbrdevuz.github.io/infinite/';
const canonical=repo+'/blob/main/docs/lang/';
const data=JSON.parse(fs.readFileSync(path.join(root,source),'utf8'));
const assert=(v,m)=>{if(!v)throw new Error(m)};
const tag=v=>'v'+v;
const versionPattern=/^\d+\.\d+\.\d+-(alpha|beta|rc)\.\d+(?:\.\d+){0,2}$/;
const assets=[
 ['Windows x64','infinite-windows-x64-setup.exe','Get-FileHash .\\infinite-windows-x64-setup.exe -Algorithm SHA256','windows'],
 ['Linux x64','infinite-linux-x64.run','sha256sum infinite-linux-x64.run\nchmod +x infinite-linux-x64.run\n./infinite-linux-x64.run','linux'],
 ['macOS ARM64','infinite-macos-arm64.command','shasum -a 256 infinite-macos-arm64.command\nchmod +x infinite-macos-arm64.command\n./infinite-macos-arm64.command','apple']
];
const editorNames={'code':'VS Code','cursor':'Cursor','codium':'VSCodium','subl':'Sublime Text','vim':'Vim','nvim':'Neovim','emacs':'Emacs','notepad++':'Notepad++'};
const editors=JSON.parse(fs.readFileSync(path.join(root,'Extension/extensions.json'),'utf8')).editors;
const editorDownload=e=>repo+'/releases/download/'+e.tag+'/'+e.asset;
const editorTable=l=>'| Extension | '+l.labels[3]+' | SHA-256 |\n|---|---|---|\n'+editors.map(e=>'| '+editorNames[e.id]+' · '+e.tag+' | ['+e.asset+']('+editorDownload(e)+') | [SHA-256]('+editorDownload(e)+'.sha256) |').join('\n');
const editorWeb=l=>'<h3>Extension</h3><ul>'+editors.map(e=>'<li><strong>'+esc(editorNames[e.id])+'</strong> · '+esc(e.tag)+' · <a href="'+editorDownload(e)+'">'+esc(l.labels[3])+'</a> · <a href="'+editorDownload(e)+'.sha256">SHA-256</a></li>').join('')+'</ul><a href="'+repo+'/tree/main/Extension">Extension/README.md</a>';
const topicIds=['install','language','engines','science','projects','applications','tools','safety'];
const refs=[['INSTALL.md','RELEASE.md'],['LANGUAGE.md','GENERICS.md','ERRORS_UZ.md'],['DIRECT_UI.md','BUILD.md'],['STDLIB.md','SCIENCE.md','REFERENCE.md'],['PROJECTS.md'],['APPLICATIONS.md','DIRECT_UI.md'],['DEVELOPER_TOOLS.md','STATE.md'],['RELEASE.md']];
const examples=[
 ['sh','inf version\ninf doctor\ninf shell'],
 ['inf','fn area(radius: float) -> float {\n    return geometry.circle_area(radius);\n}\n\nfn main() {\n    let mut count: int = 1;\n    while count < 4 {\n        print(count);\n        count = count + 1;\n    }\n    print(area(5.0));\n}'],
 ['sh','inf check examples/hello.inf\ninf run examples/hello.inf\ninf run-ir examples/hello.inf\ninf run-opt examples/hello.inf\ninf ir-opt examples/hello.inf\ninf build-native examples/hello.inf -o hello-native\ninf build-direct examples/direct_scalar.inf -o scalar\ninf build examples/hello.inf -o hello.infapp\ninf app-run hello.infapp --no-open'],
 ['inf','fn main() {\n    let samples: floats = [1.0, 2.0, 3.0];\n    print(stats.mean(samples));\n    print(int.factorial(10));\n    print(matrix.identity(2));\n}'],
 ['sh','inf new demo\ninf pkg list\ninf pkg builtin demo geomx\ninf lock demo\ninf check demo\ninf run-opt demo'],
 ['sh','inf ui-native examples/ui_tree.inf int 0 view --event increment add int "Change counter"\ninf web-build examples/web/main.inf examples/web/app.css -o web-dist\ninf serve examples/backend/main.inf 8080 --route GET /health health text --max-requests 100'],
 ['sh','inf paths --init\ninf cache status\ninf cache list\ninf cache verify\ninf diagnostics status\ninf diagnostics list\ninf inspect examples/advanced.inf\ninf verify examples/native_full.inf --native\ninf supervise examples/hello.inf\ninf debug examples/hello.inf'],
 ['sh','inf cache prune\ninf diagnostics prune']
];
const quick=['sh','inf version\ninf new demo\ninf check demo\ninf run demo\ninf run-opt demo\ninf shell'];
function validate(d) {
 assert(versionPattern.test(d.version),'Invalid prerelease version');
 assert(JSON.stringify(Object.keys(d.locales).sort())===JSON.stringify([...ids].sort()),'Exactly ten complete guide languages required');
 assert(Array.isArray(d.history),'History must be an array');
 const versions=new Set([d.version]);
 for(const entry of d.history){
  assert(versionPattern.test(entry.version)&&!versions.has(entry.version),'Duplicate/invalid history version');
  versions.add(entry.version);
  assert(JSON.stringify(Object.keys(entry.features).sort())===JSON.stringify([...ids].sort()),'History localization mismatch');
  assert(ids.every(id=>Array.isArray(entry.features[id])&&entry.features[id].length===entry.features.en.length&&entry.features[id].every(x=>typeof x==='string'&&x.trim())),'Incomplete historical features');
 }
 for(const id of ids){
  const l=d.locales[id];assert(l.name&&l.tagline&&l.intro&&['ltr','rtl'].includes(l.dir),'Missing locale metadata: '+id);
  for(const [key,n] of [['labels',21],['sections',8],['existing',d.locales.en.existing.length],['new',d.locales.en.new.length]]) {
   assert(Array.isArray(l[key])&&l[key].length===n&&n>0&&l[key].every(x=>typeof x==='string'&&x.trim()),id+' incomplete '+key);
  }
  const archived=d.history.flatMap(h=>h.features[id]);
  assert(new Set([...l.existing,...archived,...l.new]).size===l.existing.length+archived.length+l.new.length,id+' duplicate New/existing/history item');
 }
}
function checkTransition(before,after) {
 validate(before);validate(after);
 const same=JSON.stringify;
 if(before.version===after.version){
  assert(same(before.history)===same(after.history),'History is immutable within a release');
 } else {
  const prev={version:before.version,features:Object.fromEntries(ids.map(id=>[id,before.locales[id].new]))};
  assert(same(after.history)===same([...before.history,prev]),'Archive all previous New features, in every locale, before replacing New');
 }
}
function readBase(ref) {
 if(!ref||/^0+$/.test(ref))return null;
 assert(/^[a-f0-9]{40}$/.test(ref),'Base ref must be an exact Git commit SHA');
 execFileSync('git',['cat-file','-e',ref+'^{commit}'],{cwd:root});
 const listed=execFileSync('git',['ls-tree',ref,'--',source],{cwd:root,encoding:'utf8'});
 return listed.trim()?JSON.parse(execFileSync('git',['show',ref+':'+source],{cwd:root,encoding:'utf8'})):null;
}
const args=process.argv.slice(2);
const cargo=fs.readFileSync(path.join(root,'Cargo.toml'),'utf8').match(/^version\s*=\s*"([^"]+)"/m)?.[1];
if(args[0]==='--roll'){
 const next=JSON.parse(fs.readFileSync(args[1],'utf8'));
 assert(next.version!==data.version,'New version must differ');
 assert(next.version===cargo,'Update Cargo version before rolling documentation');
 const before=structuredClone(data);
 data.history.push({version:data.version,features:Object.fromEntries(ids.map(id=>[id,data.locales[id].new]))});
 data.version=next.version;
 assert(Object.keys(next.features).length===ids.length,'Provide features in all ten languages');
 for(const id of ids)data.locales[id].new=next.features[id];
 checkTransition(before,data);
 fs.writeFileSync(path.join(root,source),JSON.stringify(data,null,2)+'\n');
} else if(args.length&&args[0]!=='--check')throw new Error('Use --check [--base-ref SHA] or --roll next.json');
validate(data);
assert(cargo===data.version,'Synchronize current New version with Cargo.toml');
const baseIndex=args.indexOf('--base-ref');
if(baseIndex!==-1){const b=readBase(args[baseIndex+1]);if(b)checkTransition(b,data);}
const out=new Map();
const set=(p,s)=>{assert(!out.has(p),'duplicate '+p);out.set(p,s.trimEnd()+'\n')};
const mdCode=([lang,code])=>'~~~'+lang+'\n'+code+'\n~~~';
const mdText=s=>s.replace(/</g,'&lt;').replace(/>/g,'&gt;');
const mdList=a=>a.map(x=>'- '+mdText(x)).join('\n');
const esc=s=>String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&#39;');
const htmlList=a=>'<ul>'+a.map(x=>'<li>'+esc(x)+'</li>').join('')+'</ul>';
const htmlCode=([lang,code])=>'<div class="code"><div class="code-head"><span>'+esc(lang)+'</span></div><pre dir="ltr"><code>'+esc(code)+'</code></pre></div>';
const download=(file)=>repo+'/releases/download/'+tag(data.version)+'/'+file;
const releases=repo+'/releases';
const release=releases+'/tag/'+tag(data.version);
const license=repo+'/blob/main/LICENSE';
const languageLinks=()=>ids.map(id=>'['+data.locales[id].name+']('+repo+'/tree/main/docs/'+id+')').join(' · ');
const downloadTable=l=>'| OS | '+l.labels[3]+' | '+l.labels[19]+' |\n|---|---|---|\n'+assets.map(([os,file])=>'| '+os+' | ['+file+']('+download(file)+') | [SHA-256]('+download(file+'.sha256')+') |').join('\n');
const badgeButtons=l=>assets.map(([os,file])=>'[![ '+l.labels[3]+' '+os+' ](https://img.shields.io/badge/'+encodeURIComponent(os.replace(/-/g,' '))+'-Download-141414?style=for-the-badge)]('+download(file)+')').join('\n');
const links=l=>'['+l.labels[18]+']('+releases+') · ['+l.labels[4]+']('+repo+') · ['+l.labels[5]+']('+license+') · ['+l.labels[17]+']('+repo+'/issues) · [INFINITE Web]('+website+')';
function newMd(l){return '## '+l.labels[0]+' — '+tag(data.version)+'\n\n'+mdList(l.new)}
function existingMd(id){
 const l=data.locales[id];
 return '## '+l.labels[1]+'\n\n'+mdList(l.existing)+data.history.map(h=>'\n\n### '+tag(h.version)+'\n\n'+mdList(h.features[id])).join('');
}
function historyMd(){return data.history.map(h=>'- ['+tag(h.version)+']('+releases+'/tag/'+tag(h.version)+')').join('\n')}
function guide(id){
 const l=data.locales[id];return '# INFINITE — '+l.labels[2]+'\n\n'+l.intro+'\n\n'+links(l)+'\n\n'+languageLinks()+'\n\n'+newMd(l)+'\n\n'+existingMd(id)+'\n\n## '+l.labels[7]+'\n\n'+mdCode(quick)+'\n\n'+topicIds.map((topic,i)=>'## '+l.labels[i+8]+'\n\n'+mdText(l.sections[i])+'\n\n'+(i===0?downloadTable(l)+'\n\n'+assets.map(([os,file,cmd])=>'### '+os+'\n\n'+mdCode(['sh',cmd])).join('\n\n')+'\n\n':'')+mdCode(examples[i])+'\n\n'+(i===6?editorTable(l)+'\n\n':'')+refs[i].map(f=>'['+f+']('+canonical+f+')').join(' · ')).join('\n\n')+'\n\n## '+l.labels[6]+'\n\n- ['+tag(data.version)+']('+release+')\n'+historyMd()+'\n\n## '+l.labels[16]+'\n\n[API (426)]('+canonical+'REFERENCE.md) · [Spec]('+canonical+'LANGUAGE.md) · [MIT]('+license+')';
}
function overview(id,isRoot=false){
 const l=data.locales[id],p=isRoot?'docs/'+id+'/':'';
 return '# INFINITE ∞\n\n**'+l.tagline+'**\n\n'+l.intro+'\n\n**'+tag(data.version)+' · '+l.labels[20]+'**\n\n'+badgeButtons(l)+'\n\n'+downloadTable(l)+'\n\n'+editorTable(l)+'\n\n'+links(l)+'\n\n'+languageLinks()+'\n\n'+newMd(l)+'\n\n'+existingMd(id)+'\n\n## '+l.labels[7]+'\n\n'+mdCode(quick)+'\n\n## '+l.labels[2]+'\n\n- ['+l.labels[7]+']('+p+'START.md)\n- ['+l.labels[2]+' — '+l.labels[8]+' / '+l.labels[9]+' / '+l.labels[10]+']('+p+'GUIDE.md)\n- ['+l.labels[0]+']('+p+'NEW.md)\n- ['+l.labels[1]+']('+p+'SYSTEMS.md)\n- ['+l.labels[16]+' (English, 426 API)]('+canonical+'REFERENCE.md)\n- ['+l.labels[6]+']('+releases+')\n\n'+(isRoot?'[Contributing](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md)\n\n':'')+'## '+l.labels[5]+'\n\n[MIT License]('+license+') © 2026 KBRDevUz and INFINITE contributors.';
}
function web(id,home=false){
 const l=data.locales[id],p=home?'':'../';
 const languageNav=ids.map(k=>'<a hreflang="'+k+'" lang="'+k+'" href="'+p+k+'/"'+(id===k?' aria-current="page"':'')+'>'+esc(data.locales[k].name)+'</a>').join('');
 const navigation=[['new',l.labels[0]],['systems',l.labels[1]],['downloads',l.labels[3]],['guide',l.labels[2]],['license',l.labels[5]]];
 return '<!doctype html>\n<html lang="'+id+'" dir="'+l.dir+'"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light dark"><meta name="description" content="'+esc(l.intro)+'"><title>INFINITE — '+esc(l.tagline)+'</title><link rel="icon" href="'+p+'icon.svg" type="image/svg+xml"><link rel="stylesheet" href="'+p+'style.css"></head><body>\n<a class="skip" href="#main">'+esc(l.labels[2])+'</a><header class="top"><div class="wrap top-inner"><a class="brand" href="'+p+'"><span class="symbol">∞</span> INFINITE</a><nav aria-label="'+esc(l.labels[2])+'">'+navigation.map(([a,b])=>'<a href="#'+a+'">'+esc(b)+'</a>').join('')+'</nav><a class="star" href="'+repo+'">☆ '+esc(l.labels[4])+'</a></div></header><div class="wrap"><nav class="languages" aria-label="Language">'+languageNav+'</nav><main id="main"><section class="hero"><div><p class="version">'+tag(data.version)+' <span>· '+esc(l.labels[20])+'</span></p><h1>INFINITE<span class="hero-dot">.</span></h1><h2>'+esc(l.tagline)+'</h2><p>'+esc(l.intro)+'</p><div class="actions"><a href="#downloads" class="primary">'+esc(l.labels[3])+' ↓</a><a href="#guide" class="secondary">'+esc(l.labels[2])+'</a></div></div><div class="hero-code">'+htmlCode(examples[3])+'</div></section>\n<section id="downloads"><div class="section-head"><h2>'+esc(l.labels[3])+'</h2><a href="'+releases+'">'+esc(l.labels[18])+' ↗</a></div><div class="downloads">'+assets.map(([os,file,_,icon])=>'<article><div class="platform">'+esc(os)+'</div><p class="filename" dir="ltr">'+file+'</p><a class="primary" href="'+download(file)+'">'+esc(l.labels[3])+' ↓</a><a class="checksum" href="'+download(file+'.sha256')+'">SHA-256 ↗</a></article>').join('')+'</div><p class="subtle">'+esc(l.sections[0])+'</p>'+editorWeb(l)+'</section>\n<section id="new"><div class="section-head"><h2>'+esc(l.labels[0])+'</h2><a href="'+release+'">'+tag(data.version)+' ↗</a></div><div class="features">'+l.new.map(x=>'<article><span class="feature-icon">↗</span><p>'+esc(x)+'</p></article>').join('')+'</div></section>\n<section id="systems"><h2>'+esc(l.labels[1])+'</h2>'+htmlList(l.existing)+data.history.map(h=>'<h3>'+tag(h.version)+'</h3>'+htmlList(h.features[id])).join('')+'</section>\n<section class="guide" id="guide"><div class="section-head"><h2>'+esc(l.labels[2])+'</h2><a href="'+repo+'/tree/main/docs/'+id+'">'+esc(l.labels[16])+' ↗</a></div><div class="guide-layout"><aside><nav aria-label="'+esc(l.labels[2])+'"><a href="#quick">'+esc(l.labels[7])+'</a>'+topicIds.map((topic,i)=>'<a href="#'+topic+'">'+esc(l.labels[i+8])+'</a>').join('')+'</nav></aside><div><article id="quick"><h3>'+esc(l.labels[7])+'</h3>'+htmlCode(quick)+'</article>'+topicIds.map((topic,i)=>'<article id="'+topic+'"><h3>'+esc(l.labels[i+8])+'</h3><p>'+esc(l.sections[i])+'</p>'+(i===0?assets.map(([os,file,cmd])=>'<h4>'+os+'</h4>'+htmlCode(['sh',cmd])).join(''):'')+htmlCode(examples[i])+'<div class="refs">'+refs[i].map(f=>'<a href="'+canonical+f+'">'+f+' ↗</a>').join('')+'</div></article>').join('')+'</div></div></section>\n<section id="history"><div class="section-head"><h2>'+esc(l.labels[6])+'</h2><a href="'+releases+'">'+esc(l.labels[18])+' ↗</a></div><ul><li><a href="'+release+'">'+tag(data.version)+'</a></li>'+data.history.map(h=>'<li><a href="'+releases+'/tag/'+tag(h.version)+'">'+tag(h.version)+'</a></li>').join('')+'</ul></section><section id="license"><h2>'+esc(l.labels[5])+'</h2><p>'+esc(l.sections[7])+'</p><a class="secondary" href="'+license+'">MIT License ↗</a></section></main><footer><a class="brand" href="'+p+'"><span class="symbol">∞</span> INFINITE</a><p>© 2026 KBRDevUz &amp; INFINITE contributors</p><div><a href="'+repo+'">GitHub</a><a href="'+repo+'/issues">'+esc(l.labels[17])+'</a><a href="'+releases+'">'+esc(l.labels[18])+'</a></div></footer></div></body></html>';
}
for(const id of ids){
 const l=data.locales[id];
 set('docs/'+id+'/README.md',overview(id));
 set('docs/'+id+'/GUIDE.md',guide(id));
 set('docs/'+id+'/START.md','# INFINITE — '+l.labels[7]+'\n\n'+l.intro+'\n\n'+mdText(l.sections[0])+'\n\n'+downloadTable(l)+'\n\n'+mdCode(quick)+'\n\n'+l.sections[6]+'\n\n['+l.labels[2]+'](GUIDE.md) · ['+l.labels[0]+'](NEW.md) · ['+l.labels[1]+'](SYSTEMS.md)');
 set('docs/'+id+'/NEW.md','# INFINITE\n\n'+newMd(l)+'\n\n['+l.labels[1]+'](SYSTEMS.md) · ['+l.labels[6]+']('+releases+')');
 set('docs/'+id+'/SYSTEMS.md','# INFINITE\n\n'+existingMd(id)+'\n\n['+l.labels[0]+'](NEW.md) · ['+l.labels[2]+'](GUIDE.md)');
 set('page/'+id+'/index.html',web(id));
}
set('page/index.html',web('en',true));
set('page/LICENSE.txt',fs.readFileSync(path.join(root,'LICENSE'),'utf8'));
set('docs/lang/RELEASE_NOTES.md','# INFINITE '+tag(data.version)+'\n\n'+newMd(data.locales.en)+'\n\n'+data.locales.en.sections[7]+'\n\n'+data.locales.en.sections[0]+'\n\n[Full guide]('+repo+'/tree/main/docs/en) · [SHA-256 and installers]('+release+')');
set('README.md',overview('en',true));
set('docs/README.md','# INFINITE documentation · 10 languages\n\n'+ids.map(id=>'- ['+data.locales[id].name+']('+id+'/README.md) · [Guide]('+id+'/GUIDE.md) · [New]('+id+'/NEW.md)').join('\n')+'\n\n[Canonical technical manuals](lang/README.md) · [Complete API](lang/REFERENCE.md) · [Update policy](UPDATE_POLICY.md)\n\nJapanese remains available as an installer start guide: [日本語](ja/START.md).');
const check=args.includes('--check');
for(const [p,s] of out){
 const dest=path.join(root,p);
 if(check)assert(fs.existsSync(dest)&&fs.readFileSync(dest,'utf8')===s,'Generated file out of date: '+p);
 else{fs.mkdirSync(path.dirname(dest),{recursive:true});fs.writeFileSync(dest,s);}
}
console.log((check?'Verified ':'Generated ')+out.size+' documentation/site files in '+ids.length+' languages for '+tag(data.version));
