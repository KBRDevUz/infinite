// Offline tests for generation, links and rolling New history.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const model=JSON.parse(fs.readFileSync(path.join(root,'docs/content.json'),'utf8'));
const ids=Object.keys(model.locales);
assert.equal(ids.length,10);
const localFiles=['README.md','GUIDE.md','START.md','NEW.md','SYSTEMS.md'];
for(const id of ids){
 for(const p of localFiles)assert.ok(fs.existsSync(path.join(root,'docs',id,p)),id+'/'+p);
 const html=fs.readFileSync(path.join(root,'page',id,'index.html'),'utf8');
 assert.ok(html.includes('<html lang="'+id+'" dir="'+model.locales[id].dir+'"'));
 assert.equal((html.match(/hreflang=/g)||[]).length,10);
 assert.equal((html.match(/class="checksum"/g)||[]).length,3);
 assert.ok(html.includes('id="license"'));
 assert.ok(html.includes('id="new"'));
 const editors=JSON.parse(fs.readFileSync(path.join(root,'Extension/extensions.json'),'utf8')).editors;
 for(const e of editors)assert.ok(html.includes('/releases/download/'+e.tag+'/'+e.asset),'missing editor download link');
 for(const m of html.matchAll(/href="([^"]+)"/g)){
  const link=m[1];
  if(link.startsWith('https://'))continue;
  if(link.startsWith('#')){assert.ok(html.includes('id="'+link.slice(1)+'"'),'missing anchor '+link);continue;}
  const target=path.resolve(root,'page',id,link);
  assert.ok(target.startsWith(path.join(root,'page')+path.sep)||target===path.join(root,'page'));
  assert.ok(fs.existsSync(target),'broken local link '+link);
 }
}
const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'infinite-docs-'));
try{
 const cp=p=>{const dest=path.join(tmp,p);fs.mkdirSync(path.dirname(dest),{recursive:true});fs.copyFileSync(path.join(root,p),dest)};
 for(const p of ['tools/docs-site.mjs','docs/content.json','Cargo.toml','LICENSE','Extension/extensions.json'])cp(p);
 const run=(args=[],ok=true)=>{
  const r=spawnSync(process.execPath,['tools/docs-site.mjs',...args],{cwd:tmp,encoding:'utf8'});
  assert.equal(r.status===0,ok,r.stdout+'\n'+r.stderr);
 };
 run();run(['--check']);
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
