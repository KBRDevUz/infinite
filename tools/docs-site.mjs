#!/usr/bin/env node
// Deterministic, zero-dependency documentation and GitHub Pages builder.
import fs from 'node:fs';
import {renderPortal} from './portal.mjs';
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
const topicIds=['install','language','engines','science','projects','applications','tools','safety'];
const refs=[['INSTALL.md','RELEASE.md'],['LANGUAGE.md','GENERICS.md','ERRORS_UZ.md'],['DIRECT_UI.md','BUILD.md'],['STDLIB.md','SCIENCE.md','REFERENCE.md'],['PROJECTS.md'],['APPLICATIONS.md','DIRECT_UI.md'],['DEVELOPER_TOOLS.md','STATE.md'],['RELEASE.md']];
const examples=[
 ['sh','inf version\ninf doctor\ninf shell'],
 ['inf','fn area(radius: float) -> float {\n    return geometry.circle_area(radius);\n}\n\nfn main() {\n    let mut count: int = 1;\n    while count < 4 {\n        print(count);\n        count = count + 1;\n    }\n    print(area(5.0));\n}'],
 ['sh','inf check examples/hello.infy\ninf run examples/hello.infy\ninf run-ir examples/hello.infy\ninf run-opt examples/hello.infy\ninf ir-opt examples/hello.infy\ninf build-native examples/hello.infy -o hello-native\ninf build-direct examples/direct_scalar.infy -o scalar\ninf build examples/hello.infy -o hello.infapp\ninf app-run hello.infapp --no-open'],
 ['inf','fn main() {\n    let samples: floats = [1.0, 2.0, 3.0];\n    print(stats.mean(samples));\n    print(int.factorial(10));\n    print(matrix.identity(2));\n}'],
 ['sh','inf new demo\ninf lib list\ninf lib install geomx\ninf pkg builtin demo geomx\ninf lock demo\ninf check demo\ninf run-opt demo'],
 ['sh','inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"\ninf web-build examples/web/main.infy examples/web/app.css -o web-dist\ninf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100'],
 ['sh','inf paths --init\ninf cache status\ninf cache list\ninf cache verify\ninf diagnostics status\ninf diagnostics list\ninf inspect examples/advanced.infy\ninf verify examples/native_full.infy --native\ninf supervise examples/hello.infy\ninf debug examples/hello.infy'],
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
 return '# INFINITE ∞\n\n**'+l.tagline+'**\n\n'+l.intro+'\n\n**'+tag(data.version)+' · '+l.labels[20]+'**\n\n'+badgeButtons(l)+'\n\n'+downloadTable(l)+'\n\n'+editorTable(l)+'\n\n'+links(l)+'\n\n'+languageLinks()+'\n\n'+newMd(l)+'\n\n'+existingMd(id)+'\n\n## '+l.labels[7]+'\n\n'+mdCode(quick)+'\n\n## '+l.labels[2]+'\n\n- ['+l.labels[7]+']('+p+'START.md)\n- ['+l.labels[2]+' — '+l.labels[8]+' / '+l.labels[9]+' / '+l.labels[10]+']('+p+'GUIDE.md)\n- ['+l.labels[0]+']('+p+'NEW.md)\n- ['+l.labels[1]+']('+p+'SYSTEMS.md)\n- ['+l.labels[16]+' (English, 426 API)]('+canonical+'REFERENCE.md)\n- ['+l.labels[6]+']('+releases+')\n\n'+(isRoot?'[Developer portal](https://kbrdevuz.github.io/infinite/en/docs/) · [UI Library](uilibs/) · [Libraries](https://kbrdevuz.github.io/infinite/en/libs/) · [Contributing](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md)\n\n':'')+'## '+l.labels[5]+'\n\n[MIT License]('+license+') © 2026 KBRDevUz and INFINITE contributors.';
}
for(const id of ids){
 const l=data.locales[id];
 set('docs/'+id+'/README.md',overview(id));
 set('docs/'+id+'/GUIDE.md',guide(id));
 set('docs/'+id+'/START.md','# INFINITE — '+l.labels[7]+'\n\n'+l.intro+'\n\n'+mdText(l.sections[0])+'\n\n'+downloadTable(l)+'\n\n'+mdCode(quick)+'\n\n'+l.sections[6]+'\n\n['+l.labels[2]+'](GUIDE.md) · ['+l.labels[0]+'](NEW.md) · ['+l.labels[1]+'](SYSTEMS.md)');
 set('docs/'+id+'/NEW.md','# INFINITE\n\n'+newMd(l)+'\n\n['+l.labels[1]+'](SYSTEMS.md) · ['+l.labels[6]+']('+releases+')');
 set('docs/'+id+'/SYSTEMS.md','# INFINITE\n\n'+existingMd(id)+'\n\n['+l.labels[0]+'](NEW.md) · ['+l.labels[2]+'](GUIDE.md)');
}
renderPortal({root,data,ids,repo,website,canonical,assets,editors,editorNames,examples,quick,refs,set,full:!args.includes('--check')});
set('page/LICENSE.txt',fs.readFileSync(path.join(root,'LICENSE'),'utf8'));
const demoDownloads='## Try the standalone desktop apps\n\nCalculator · Block Shift · Typing Practice. Each archive contains one standalone inf-examples launcher and the sources for all three apps. Windows x64, Linux x64 and Apple Silicon macOS; Linux requires GTK3/display; macOS is not notarized. No rustc, browser or installed INFINITE runtime is required to run these applications.\n\n'+[['Windows x64','infinite-desktop-examples-windows-x64.zip'],['Linux x64','infinite-desktop-examples-linux-x64.tar.gz'],['macOS Apple Silicon','infinite-desktop-examples-macos-arm64.tar.gz']].map(([platform,file])=>'- '+platform+': ['+file+']('+repo+'/releases/download/'+tag(data.version)+'/'+file+') · [SHA-256]('+repo+'/releases/download/'+tag(data.version)+'/'+file+'.sha256)').join('\n');
set('docs/lang/RELEASE_NOTES.md','# INFINITE '+tag(data.version)+'\n\n'+newMd(data.locales.en)+'\n\n'+demoDownloads+'\n\n'+data.locales.en.sections[7]+'\n\n'+data.locales.en.sections[0]+'\n\n[Full guide]('+repo+'/tree/main/docs/en) · [SHA-256 and installers]('+release+')');
set('README.md',overview('en',true));
set('docs/README.md','# INFINITE documentation · 10 languages\n\n'+ids.map(id=>'- ['+data.locales[id].name+']('+id+'/README.md) · [Guide]('+id+'/GUIDE.md) · [New]('+id+'/NEW.md)').join('\n')+'\n\n[Canonical technical manuals](lang/README.md) · [Complete API](lang/REFERENCE.md) · [Update policy](UPDATE_POLICY.md)\n\nJapanese remains available as an installer start guide: [日本語](ja/START.md).');
const check=args.includes('--check');
for(const [p,s] of out){
 const dest=path.join(root,p);
 if(check)assert(fs.existsSync(dest)&&fs.readFileSync(dest,'utf8')===s,'Generated file out of date: '+p);
 else{fs.mkdirSync(path.dirname(dest),{recursive:true});fs.writeFileSync(dest,s);}
}
console.log((check?'Verified ':'Generated ')+out.size+' documentation/site files in '+ids.length+' languages for '+tag(data.version));
