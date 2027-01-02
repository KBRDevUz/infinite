import fs from 'node:fs';
import assert from 'node:assert/strict';
const read=file=>fs.readFileSync(file,'utf8');
const {instance:{exports:w}}=await WebAssembly.instantiate(fs.readFileSync('page/assets/studio.wasm'),{});
function invoke(...parts){
 const bytes=new TextEncoder().encode(parts.join('\0'));
 const ptr=w.input(bytes.length);
 new Uint8Array(w.memory.buffer,ptr,bytes.length).set(bytes);
 const n=w.execute();
 return new TextDecoder().decode(new Uint8Array(w.memory.buffer,w.output(),n));
}
assert.equal(invoke('run','fn main(){ let mut n=0; while n<6 { n=n+1; } print(n*7); }'),'+42\n');
assert.ok(invoke('run','fn main(){ unknown(); }').startsWith('-'));
for(const name of ['calculator','typing-practice','block-shift']){
 const root='examples/desktop/'+name+'/';
 const response=invoke('open',read(root+'ui/native.conf'),read(root+'main.infy'));
 assert.ok(response.startsWith('+{'),response);
 if(name==='calculator'){
  for(const key of ['digit7','plus','digit5'])assert.ok(invoke('event',key,'true').startsWith('+{'));
  assert.match(invoke('event','equal','true'),/"text":"12"/);
 }
}
assert.equal(invoke('run','use ringx; fn main(){ print(ringx.previous(0,4)); }'),'+3\n');
import {convert} from './ui-convert.mjs';
assert.equal(invoke('run',convert('','','infinite','let n=0; while(n<6){n++;} console.log(n*7);').source),'+42\n');
const counter=convert('<output id="value">0</output><button id="inc">+</button>','','infinite','let n=0; document.getElementById("inc").addEventListener("click",()=>{n++;document.getElementById("value").textContent=n;});');
assert.match(invoke('open',counter.config,counter.source),/\"text\":\"0\"/);
assert.match(invoke('event','action0','true'),/\"text\":\"1\"/);
const buttons=convert('<button>x</button>'.repeat(64));
assert.match(invoke('open',buttons.config,buttons.source),/"input":"action63:bool"/);
assert.match(invoke('event','action63','true'),/"text":"x"/);
const dashboard='use ui; fn view(n:int)->string {return "INFINITE-UI 1\\n"+ui.metric("Count",convert.int_string(n))+"\\n"+ui.gauge("Power",n)+"\\nbutton\\tadd";} fn add(n:int,b:bool)->int{return n+1;} fn main(){}';
const cfg=invoke('config',dashboard);
assert.match(cfg,/event\tadd\tadd\tbool\tadd/);
assert.match(invoke('open',cfg.slice(1),dashboard),/"kind":"progress","text":"0"/);
assert.match(invoke('event','add','true'),/"kind":"progress","text":"1"/);
const loops='function twice(n){return n*2;} let total=0; for(let i=1;i<=6;++i){total+=twice(i);} console.log(Math.max(1,total));';
assert.equal(invoke('run',convert('','','infinite',loops).source),'+42\n');
import {portableSource} from './ui-preview.mjs';
const entries=JSON.parse(read('uilibs/native-samples/catalog.json'));
assert.equal(Object.keys(entries).length,52);
for(const [key,{path}] of Object.entries(entries)){
 const root='uilibs/native-samples/'+path+'/';
 const settings=read(root+'ui/native.conf');
 const source=portableSource(read(root+'main.infy'),settings);
 assert.equal(invoke('config',source),'+'+settings,key);
 const result=invoke('open',settings,source);
 assert.equal(result[0],'+',key+': '+result);
 const tree=JSON.parse(result.slice(1));
 const count=n=>1+n.children.reduce((total,c)=>total+count(c),0);
 for(const w of [360,Number(settings.match(/width\t(\d+)/)[1]),1200]){
  const response=invoke('layout',String(w),settings);
  assert.equal(response[0],'+',key+': '+response);
  const [h,boxes]=JSON.parse(response.slice(1));
  assert.equal(boxes.length,count(tree),key);
  for(const [x,y,width,height] of boxes){
   assert.ok(x>=0&&y>=0&&width>0&&height>=0&&x+width<=w&&y+height<=h,key+' bounds at '+w);
  }
 }
}
assert.equal(invoke('run',convert('','','infinite','const twice=x=>x*2; console.log(twice(21));').source),'+42\n');
const iterable='let sum=0; for(const n of [10,12,20]){sum+=n;} console.log(sum);';
assert.equal(invoke('run',convert('','','infinite',iterable).source),'+42\n');
