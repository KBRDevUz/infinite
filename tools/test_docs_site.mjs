import {splitPortable} from './ui-preview.mjs';
// Offline tests for generation, links and rolling New history.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const model=JSON.parse(fs.readFileSync(path.join(root,'docs/content.json'),'utf8'));
const ids=Object.keys(model.locales);
assert.equal(ids.length,10);
const localFiles=['README.md','GUIDE.md','START.md','NEW.md','SYSTEMS.md'];
import {routes,highlight} from './portal.mjs';
import {catalogCategories,catalogRoutes,sampleAliases} from './portal-catalog.mjs';
import {sampleDefinitions,buildSamples} from './portal-ui-samples.mjs';
import {compatibilityInventory,compatibilityGroups} from './portal-legacy.mjs';
import {extraLocale} from './portal-extra.mjs';
import {libraryCatalog,publishPackages} from './portal-libraries.mjs';
for(const id of ids)for(const p of localFiles)assert.ok(fs.existsSync(path.join(root,'docs',id,p)),id+'/'+p);
assert.ok(highlight('fn main() { print("<script>"); }','inf').includes('tok-keyword'));
assert.ok(!highlight('fn main() { print("<script>"); }','inf').includes('<script>'));
assert.ok(highlight('inf check --help','sh').includes('tok-type'));
assert.ok(highlight('<ruby>漢<rt>かん</rt></ruby>','html').includes('tok-keyword'));
assert.ok(!highlight('<plaintext>','html').includes('<plaintext>'));
function checkPortal(dir) {
 const page=path.join(dir,'page');
 const editors=JSON.parse(fs.readFileSync(path.join(dir,'Extension/extensions.json'),'utf8')).editors;
 const targetHtml=(file,href)=>{
  const [link,fragment]=href.split('#');
  const target=link?path.resolve(path.dirname(file),link):file;
  assert.ok(target===page||target.startsWith(page+path.sep),'link escapes Pages: '+href);
  assert.ok(fs.existsSync(target),'missing local target '+href+' in '+file);
  const dest=fs.statSync(target).isDirectory()?path.join(target,'index.html'):target;
  assert.ok(fs.existsSync(dest),'missing index '+dest);
  if(fragment)assert.ok(fs.readFileSync(dest,'utf8').includes('id="'+fragment+'"'),'missing fragment '+href);
 };
 for(const [id,route,file] of [['en','home',path.join(page,'index.html')],...ids.flatMap(id=>[...routes,...catalogRoutes,'studio','translator','ui-guide'].map(route=>[id,route,path.join(page,id,route==='home'?'':route,'index.html')]))]){
  const html=fs.readFileSync(file,'utf8');
  assert.ok(html.includes('<html lang="'+id+'" dir="'+model.locales[id].dir+'"'),file);
  assert.equal((html.match(/hreflang=/g)||[]).length,10);
  const select=html.match(/<select id="site-language"[^>]*>([\s\S]*?)<\/select>/)?.[1];
  assert.ok(select,'missing language select '+file);
  assert.equal((select.match(/<option /g)||[]).length,10);
  assert.equal((select.match(/ selected>/g)||[]).length,1);
  assert.ok(html.includes('https://github.com/KBRDevUz/infinite/fork'));
  assert.ok(html.includes('assets/uilibs/infinite.css'));
  assert.ok(html.includes('assets/portal.js'));assert.ok(html.includes('assets/uilibs/controls.js'));
  for(const component of ['ui-appbar','ui-command-bar','ui-navigation-surface','ui-icon-action'])assert.ok(html.includes(component),'shared shell '+component);
  const rev=html.match(/<meta name="infinite-ui-revision" content="([a-f0-9]{24})">/)?.[1];
  assert.ok(rev,'missing immutable UI revision '+file);
  const versioned='assets/revisions/'+rev+'/';
  for(const runtime of ['assets/uilibs/infinite.css','style.css','assets/appearance.js','assets/portal.js','assets/uilibs/controls.js']){
   assert.ok(html.includes(versioned+runtime),'missing versioned runtime '+runtime+' in '+file);
   assert.equal(fs.readFileSync(path.join(page,versioned,runtime),'utf8'),fs.readFileSync(path.join(page,runtime),'utf8'),'cached runtime mismatch '+runtime);
  }
  for(const url of html.matchAll(/(?:src|href)="([^"]*assets\/revisions\/[^"]+)"/g))assert.ok(url[1].includes(versioned),'mixed asset revisions in '+file);
  const domIds=Array.from(html.matchAll(/\sid="([^"]+)"/g),m=>m[1]);
  assert.equal(new Set(domIds).size,domIds.length,'duplicate ids '+file);
  for(const m of html.matchAll(/(?:href|src)="([^"]+)"/g)){
   if(m[1].startsWith('https://'))continue;
   if(m[1].startsWith('data:image/svg+xml,')){const decoded=decodeURIComponent(m[1].slice(19));assert.ok(!/script|onload|javascript:|foreignObject/i.test(decoded));continue;}
   targetHtml(file,m[1]);
  }
  for(const m of select.matchAll(/value="([^"]+)"/g))targetHtml(file,m[1]);
  if(['home','downloads','installation'].includes(route))assert.equal((html.match(/class="checksum"/g)||[]).length,3);
  if(route==='home'){assert.ok(html.includes('id="license"'));assert.ok(html.includes('id="new"'));}
  if(['editors','installation','downloads'].includes(route)){
   assert.equal(new Set(editors.map(e=>e.brand)).size,8,'unique editor brands');
   assert.equal((html.match(/class="editor-logo"/g)||[]).length,8,'editor logo count '+file);
   for(const e of editors){
    assert.ok(html.includes('/releases/download/'+e.tag+'/'+e.asset),'missing editor download '+file);
    assert.ok(html.includes(versioned+'assets/brands/'+e.brand),'missing editor brand '+e.id);
    const svg=fs.readFileSync(path.join(page,versioned,'assets/brands',e.brand),'utf8');
    assert.ok(svg.startsWith('<svg')&&!/<script|foreignObject|\son[a-z]+=/i.test(svg),'unsafe editor artwork '+e.id);
    assert.equal(svg.trim(),fs.readFileSync(path.join(page,'assets/brands',e.brand),'utf8').trim());
   }
  }
  if(route==='libs'){
   for(const lib of libraryCatalog(dir)){
    for(const cmd of ['install','verify','update'])assert.ok(html.includes('lib '+cmd+' '+lib.name),'missing '+cmd+' for '+lib.name);
    assert.ok(html.includes('packages/'+lib.name+'/'+lib.version+'/src/lib.infy'));
   }
   assert.ok(html.includes('packages/index.tsv')&&html.includes('packages/stdlib.tsv'));
   const plain=html.replace(/<[^>]*>/g,'');
   for(const {entries,digest} of publishPackages(dir,()=>{},false)){
    assert.ok(html.includes(digest),'missing registry digest');
    for(const {name,version} of entries){
     assert.ok(plain.includes('inf lib update '+name.replace(/^ext_/,'')+' '+version+' '+digest),'missing exact update for '+name);
    }
   }
   assert.ok(html.includes('id="lib-search"'));
  }
  if(route==='uilibs'||route.startsWith('uilibs/')){
   assert.ok(html.includes('id="ui-catalog-search"'));assert.ok(html.includes('data-catalog-result'));
   for(const group of catalogCategories)assert.ok(html.includes('/uilibs/'+group.slug+'/'),group.slug);
   const keys=Array.from(html.matchAll(/data-component-key="([^"]+)"/g),m=>m[1]);
   const group=catalogCategories.find(g=>route==='uilibs/'+g.slug);
   assert.deepEqual(keys,group?.keys||[],route+' canonical examples');
   for(const key of keys)for(const ext of ['css','infy','json','html'])assert.ok(html.includes('/samples/'+key+'.'+ext),key+' '+ext);
   if(route==='uilibs/resources')for(const asset of ['tokens.json','components.json','catalog.json'])assert.ok(html.includes(asset));
   if(route==='uilibs/forms')assert.ok(html.includes('type="password"'));
   if(route==='uilibs/chat')for(const marker of ['<textarea','data-ui-chat','data-chat-mic','data-chat-attach'])assert.ok(html.includes(marker),marker);
   if(route==='uilibs/media')for(const marker of ['data-ui-media','data-demo-frame','data-demo-canvas'])assert.ok(html.includes(marker),marker);
   if(route==='uilibs/loading')assert.ok(html.includes('data-ui-loading'));
   if(route==='uilibs/feedback')assert.ok(html.includes('data-ui-clock'));
  }
  if(route==='uilibs/legacy'){
   const required='acronym abbr strike s del tt code kbd samp var listing xmp pre dir ul ol menu frame applet iframe canvas object bgsound audio video nextid rb rtc button dialog menuitem command ruby noembed embed plaintext spacer multicol blink marquee nobr center big font basefont keygen isindex noframes frameset layer ilayer nolayer param svg math'.split(' ');
   const covered=new Set(Array.from(html.matchAll(/data-legacy-tags="([^"]+)"/g)).flatMap(m=>m[1].split(' ')));
   for(const tag of required)assert.ok(covered.has(tag),id+' missing legacy/native demo '+tag);
   assert.ok(!/<(?:plaintext|xmp|frameset|frame|applet|keygen|bgsound|blink|marquee)(?:[ >])/i.test(html),'unsafe legacy markup');
   assert.ok(html.includes('id="legacy-search"'));assert.ok(html.includes('data-sidebar-resize'));assert.ok(html.includes('<math display="block"'));
  }
  if(route==='applications'||route==='roadmap')assert.ok(html.includes('INFINITE in Shared Host')&&html.includes('id="shared-host"'),id+' hosting status');

 }
 for(const f of ['infinite.css','tokens.json','components.json','example.html','example.infy','infinite-css.infy','controls.js','README.md'])assert.equal(fs.readFileSync(path.join(page,'assets/uilibs',f),'utf8'),fs.readFileSync(path.join(dir,'uilibs',f),'utf8'),'shared asset differs '+f);
 const manifest=JSON.parse(fs.readFileSync(path.join(page,'assets/uilibs/catalog.json'),'utf8'));
 const keys=manifest.categories.flatMap(g=>g.keys);
 assert.equal(new Set(keys).size,keys.length);
 assert.deepEqual(manifest.aliases,sampleAliases);
 for(const k of Object.keys(sampleDefinitions))assert.ok(keys.includes(k)||keys.includes(sampleAliases[k]),'unassigned sample '+k);
 for(const id of ['',...ids])for(const suffix of ['',...catalogCategories.map(g=>g.slug+'/')]){
  const file=path.join(page,id,'uilib',suffix,'index.html');
  const html=fs.readFileSync(file,'utf8'),dest=html.match(/http-equiv="refresh" content="0;\s*url=([^"]+)"/i)?.[1];
  assert.ok(dest,'missing redirect '+file);targetHtml(file,dest);
 }
 const revision=fs.readFileSync(path.join(page,'index.html'),'utf8').match(/name="infinite-ui-revision" content="([a-f0-9]{24})"/)[1];
 const versioned=path.join(page,'assets/revisions',revision);
 const walk=(dir,prefix='')=>fs.readdirSync(dir,{withFileTypes:true}).flatMap(e=>e.isDirectory()?walk(path.join(dir,e.name),prefix+e.name+'/'):[prefix+e.name]);
 const hash=createHash('sha256');
 for(const f of walk(versioned).sort((a,b)=>a.localeCompare(b,'en')))hash.update(f+'\0').update(fs.readFileSync(path.join(versioned,f),'utf8')+'\0');
 assert.equal(hash.digest('hex').slice(0,24),revision,'revision is not content-addressed');
 const inventory=JSON.parse(fs.readFileSync(path.join(page,'assets/uilibs/components.json'),'utf8'));assert.deepEqual(inventory.compatibility,compatibilityInventory);
 const libs=JSON.parse(fs.readFileSync(path.join(page,'assets/libraries.json'),'utf8'));
 assert.deepEqual(libs,libraryCatalog(dir));
 assert.equal(libs.length,58);
 const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
 for(const [file,count] of [['index.tsv',58],['stdlib.tsv',23]]){
  const source=fs.readFileSync(path.join(dir,'registry',file),'utf8').replaceAll('\r\n','\n');
  const catalog=fs.readFileSync(path.join(page,'packages',file),'utf8');
  assert.equal(catalog,source,'published registry bytes');
  assert.equal(fs.readFileSync(path.join(page,'packages',file+'.sha256'),'utf8'),sha(catalog)+'  '+file+'\n');
  const lines=catalog.trimEnd().split('\n'),names=new Set();
  assert.equal(lines.shift(),'INFINITE-REGISTRY 1');
  assert.equal(lines.length,count);
  for(const line of lines){
   const fields=line.split('\t');
   assert.equal(fields.length,5);
   const [name,version,url,manifestHash,sourceHash]=fields;
   assert.ok(!names.has(name));names.add(name);
   assert.match(name,/^[a-z][a-z0-9_]*$/);assert.match(version,/^\d+\.\d+\.\d+$/);
   assert.equal(url,'https://kbrdevuz.github.io/infinite/packages/'+name+'/'+version);
   const base=path.join(page,'packages',name,version);
   const manifest=fs.readFileSync(path.join(base,'inf.toml'),'utf8');
   assert.ok(manifest.includes('name = "'+name+'"\n')&&manifest.includes('version = "'+version+'"\n'));
   assert.equal(sha(manifest),manifestHash);
   assert.equal(sha(fs.readFileSync(path.join(base,'src/lib.infy'))),sourceHash);
  }
 }
 const css=fs.readFileSync(path.join(dir,'uilibs/infinite.css'),'utf8');
 const emit=program=>Array.from(program.matchAll(/^    print\((".*")\);$/gm),m=>JSON.parse(m[1])).join('\n')+'\n';
 assert.equal(emit(fs.readFileSync(path.join(dir,'uilibs/infinite-css.infy'),'utf8')),css);
 assert.equal(emit(fs.readFileSync(path.join(dir,'uilibs/example.infy'),'utf8')),fs.readFileSync(path.join(dir,'uilibs/example.html'),'utf8'));
 const samples=buildSamples(css);
 for(const [key,sample] of Object.entries(samples)){
  const asset=ext=>fs.readFileSync(path.join(page,'assets/uilibs/samples',key+'.'+ext),'utf8');
  assert.equal(emit(asset('infy')),asset('html'));assert.deepEqual(JSON.parse(asset('json')),{html:asset('html'),css:asset('css')});
  const nativeKey=sampleAliases[key]||key;
  const source=path.join(dir,'uilibs/native-samples',nativeKey,'main.infy');
  if(fs.existsSync(source)){
   assert.deepEqual(splitPortable(asset('infinite')),{source:fs.readFileSync(source,'utf8'),config:fs.readFileSync(path.join(path.dirname(source),'ui/native.conf'),'utf8')});
   assert.ok(asset('infinite').includes('fn view('));
  }else assert.ok(!fs.existsSync(path.join(page,'assets/uilibs/samples',key+'.infinite')));
  assert.ok(!fs.existsSync(path.join(page,'assets/uilibs/samples',key+'.inf')));assert.equal(asset('css'),sample.css);
  assert.ok(sample.css.length>100,key);
 }
 for(const [asset,source] of [['native-kit/inf.toml','uilibs/native-kit/inf.toml'],['native-kit/src/lib.infy','uilibs/native-kit/src/lib.infy'],['native-kit/src/lib.infinite','uilibs/native-kit/src/lib.infy'],['native-theme.rs','uilibs/native-theme.rs'],['native-tokens.rs','uilibs/native-tokens.rs'],['native-components.json','uilibs/native-components.json'],['native/main.infy','examples/native_counter/main.infy'],['native/main.infinite','examples/native_counter/main.infy'],['native/ui/native.conf','examples/native_counter/ui/native.conf']]){
  assert.equal(fs.readFileSync(path.join(page,'assets/uilibs',asset),'utf8'),fs.readFileSync(path.join(dir,source),'utf8'));
 }
 const nativeCatalog=JSON.parse(fs.readFileSync(path.join(dir,'uilibs/native-samples/catalog.json'),'utf8'));
 assert.equal(Object.keys(nativeCatalog).length,catalogCategories.flatMap(c=>c.keys).length);
 for(const category of catalogCategories)for(const key of category.keys){
  const record=nativeCatalog[key],url='assets/uilibs/native-samples/'+key+'/';
  assert.ok(record,key);
  const categoryPage=fs.readFileSync(path.join(page,'uz/uilibs',category.slug,'index.html'),'utf8');
  if(record.path){
   assert.ok(categoryPage.includes(url+'main.infy')&&categoryPage.includes(url+'ui/native.conf'),key);
   const nativeFile=f=>fs.readFileSync(path.join(dir,'uilibs/native-samples',key,f),'utf8');
   assert.deepEqual(splitPortable(fs.readFileSync(path.join(page,url,'main.infinite'),'utf8')),{source:nativeFile('main.infy'),config:nativeFile('ui/native.conf')});
   for(const f of ['main.infy','ui/native.conf'])assert.equal(fs.readFileSync(path.join(page,url,f),'utf8'),fs.readFileSync(path.join(dir,'uilibs/native-samples',key,f==='main.infinite'?'main.infy':f),'utf8'));
  }else assert.equal(record.support,'web');
 }
 const nativePage=fs.readFileSync(path.join(page,'uz/uilibs/resources/index.html'),'utf8');
 assert.ok(nativePage.replace(/<[^>]*>/g,'').includes('emit-ui-rust')&&nativePage.includes('Native INFINITE UI')&&nativePage.includes('native.conf'));
 const tokens=JSON.parse(fs.readFileSync(path.join(dir,'uilibs/tokens.json'),'utf8'));
 for(const colors of Object.values(tokens.colors))for(const [key,value] of Object.entries(colors))assert.ok(css.includes('--ui-'+key+': '+value+';'),'token mismatch '+key);
 assert.equal(tokens.colors.light.bg,'#fafaf8');assert.equal(tokens.colors.dark.bg,'#111210');
 for(const feature of ['::selection','scrollbar-color','prefers-reduced-motion','focus-visible','--ui-cursor','--ui-pointer'])assert.ok(css.includes(feature),feature);
 console.log('Verified '+(ids.length*(routes.length+catalogRoutes.length+3)+1)+' localized pages, links, selects, checksums, '+libs.length+' real libraries and shared UI assets.');
}
const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'infinite-docs-'));
try{
 const cp=p=>{const dest=path.join(tmp,p);fs.mkdirSync(path.dirname(dest),{recursive:true});fs.copyFileSync(path.join(root,p),dest)};
 for(const p of ['tools/docs-site.mjs','tools/portal.mjs','tools/portal-locales.mjs','tools/portal-libraries.mjs','tools/portal-ui-samples.mjs','tools/portal-components.mjs','tools/portal-catalog.mjs','docs/content.json','Cargo.toml','LICENSE','Extension/extensions.json','page/style.css','page/icon.svg','page/assets/appearance.js','page/assets/portal.js','page/assets/media/test-tone.wav','page/assets/media/preview.webm','uilibs/infinite.css','uilibs/tokens.json','uilibs/components.json','uilibs/example.html','uilibs/example.infy','uilibs/infinite-css.infy','uilibs/controls.js','uilibs/README.md','uilibs/native-theme.rs','uilibs/native-tokens.rs','uilibs/native-components.json','examples/native_counter/main.infy','examples/native_counter/ui/native.conf',...['NOTICE.md','material-web-LICENSE.txt','reui-LICENSE.md','material-elevation.scss','reui-button.tsx','reui-badge.tsx','reui-carousel.tsx','reui-slider.tsx'].map(f=>'uilibs/third-party/'+f)])cp(p);
 fs.cpSync(path.join(root,'uilibs/native-kit'),path.join(tmp,'uilibs/native-kit'),{recursive:true});
 fs.cpSync(path.join(root,'uilibs/native-samples'),path.join(tmp,'uilibs/native-samples'),{recursive:true});
 for(const app of ['calculator','block-shift','typing-practice'])for(const file of ['main.infy','ui/native.conf'])cp('examples/desktop/'+app+'/'+file);
 for(const p of ['portal-legacy.mjs','portal-extra.mjs','ui-workbench.mjs','ui-convert.mjs','ui-studio.mjs','ui-studio.css','ui-preview.mjs'])cp('tools/'+p);
 for(const p of fs.readdirSync(path.join(root,'page/assets/brands')))cp('page/assets/brands/'+p);
 for(const file of ['registry/index.tsv','registry/stdlib.tsv'])cp(file);
 for(const name of fs.readdirSync(path.join(root,'stdlib')))if(name.endsWith('.infy'))cp('stdlib/'+name);
 for(const lib of libraryCatalog(root)){cp(lib.source);cp('packages/'+lib.name+'/inf.toml');}
 const run=(args=[],ok=true)=>{
  const r=spawnSync(process.execPath,['tools/docs-site.mjs',...args],{cwd:tmp,encoding:'utf8'});
  assert.equal(r.status===0,ok,r.stdout+'\n'+r.stderr);
 };
 const pinned=path.join(tmp,'packages/geomx/src/lib.infy');
 const originalBytes=fs.readFileSync(pinned);
 fs.appendFileSync(pinned,'// unexpected content\n');
 assert.throws(()=>publishPackages(tmp,()=>{},false),/Stale registry/);
 fs.writeFileSync(pinned,originalBytes);
 run();run(['--check']);checkPortal(tmp);
 const firstRevision=fs.readFileSync(path.join(tmp,'page/index.html'),'utf8').match(/name="infinite-ui-revision" content="([a-f0-9]{24})"/)[1];
 fs.appendFileSync(path.join(tmp,'page/style.css'),'\n/* simulate a deploy with changed CSS */\n');
 run(['--check'],false);run();run(['--check']);checkPortal(tmp);
 const nextRevision=fs.readFileSync(path.join(tmp,'page/index.html'),'utf8').match(/name="infinite-ui-revision" content="([a-f0-9]{24})"/)[1];
 assert.notEqual(firstRevision,nextRevision,'cache identity must change with CSS bytes');
 assert.ok(fs.existsSync(path.join(tmp,'page/assets/revisions',firstRevision,'style.css')),'old immutable file unexpectedly changed');
 fs.appendFileSync(path.join(tmp,'README.md'),'\nstale');run(['--check'],false);run();
 const original=JSON.parse(fs.readFileSync(path.join(tmp,'docs/content.json'),'utf8'));
 const put=d=>fs.writeFileSync(path.join(tmp,'docs/content.json'),JSON.stringify(d,null,2)+'\n');
 let bad=structuredClone(original);delete bad.locales.ar;put(bad);run([],false);
 bad=structuredClone(original);bad.locales.en.new[0]=bad.locales.en.existing[0];put(bad);run([],false);put(original);
 const nextVersion='99.0.0-alpha.1';
 const cargo=fs.readFileSync(path.join(tmp,'Cargo.toml'),'utf8');
 fs.writeFileSync(path.join(tmp,'Cargo.toml'),cargo.replace(/^version\s*=\s*"[^"]+"/m,'version = "'+nextVersion+'"'));
 const git=(args)=>{const r=spawnSync('git',args,{cwd:tmp,encoding:'utf8'});assert.equal(r.status,0,r.stderr);return r.stdout.trim()};
 git(['init','-q']);git(['add','docs/content.json']);git(['-c','user.email=ci@example.invalid','-c','user.name=CI','commit','-qm','base']);
 const sha=git(['rev-parse','HEAD']);
 const next={version:nextVersion,features:Object.fromEntries(ids.map(id=>[id,['test-only '+id]]))};
 fs.writeFileSync(path.join(tmp,'next.json'),JSON.stringify(next));
 run(['--roll','next.json']);run(['--check','--base-ref',sha]);
 let rolled=JSON.parse(fs.readFileSync(path.join(tmp,'docs/content.json'),'utf8'));
 assert.equal(rolled.history.at(-1).version,original.version);
 for(const id of ids){
  assert.deepEqual(rolled.history.at(-1).features[id],original.locales[id].new);
  const old=fs.readFileSync(path.join(tmp,'docs',id,'SYSTEMS.md'),'utf8');
  assert.ok(old.includes(original.locales[id].new[0]));
  const fresh=fs.readFileSync(path.join(tmp,'docs',id,'NEW.md'),'utf8');
  assert.ok(fresh.includes('test-only '+id));
  assert.ok(!fresh.includes(original.locales[id].new[0]));
 }
 rolled.history.pop();put(rolled);run();run(['--check','--base-ref',sha],false);
 console.log('All ten locales, local links, stale outputs, mismatched locale, duplicate features, rolling New and immutable history passed.');
}finally{fs.rmSync(tmp,{recursive:true,force:true})}
