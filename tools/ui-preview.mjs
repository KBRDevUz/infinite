// A line-prefixed manifest survives copying the source without its sidecar.
export function splitPortable(source){
 const match=/^\s*((?:\/\/ @ui [^\r\n]*(?:\r?\n|$))+)/.exec(source);
 if(!match)return {source,config:''};
 const config=match[1].replace(/^\/\/ @ui /gm,'').replaceAll('\r\n','\n');
 return {source:source.slice(match[0].length),config};
}
export function portableSource(source,config){
 if(!config.trim())return source;
 if(new TextEncoder().encode(config).length>32768)throw Error('native.conf · 32 KiB');
 const text=config.replaceAll('\r\n','\n').replace(/\n+$/,'');
 return text.split('\n').map(line=>'// @ui '+line+'\n').join('')+splitPortable(source).source;
}
// Bounded interpreter for the scalar UI subset. No generated JS or user HTML.
export function previewProgram(source,config=''){
 if(!config.trim())config=splitPortable(source).config;
 const error=message=>{throw Error(message)};
 if(source.length>262144||config.length>32768)error('Source limit');
 const lex=/\s+|\/\/[^\n]*|"(?:[^"\\\n]|\\.)*"|[a-zA-Z_][\w.]*|\d+|->|==|!=|>=|<=|[{}();,:=+<>*-]/gy;
 const tokens=[];
 for(let i=0;i<source.length;){
  lex.lastIndex=i;
  const m=lex.exec(source);
  if(!m||tokens.length>12000)error('Line '+source.slice(0,i).split('\n').length+' · invalid token or size');
  if(!/^\s|^\/\//.test(m[0]))tokens.push({value:m[0],i});
  i=lex.lastIndex;
 }
 let pos=0,budget=0,chars=0,output='';
 const peek=()=>tokens[pos]?.value;
 const syntax=expected=>error('Line '+source.slice(0,tokens[pos]?.i??source.length).split('\n').length+' · expected '+expected+' · '+(peek()||'EOF'));
 function take(expected){
  const t=peek();
  if(!t||expected&&expected!==t)syntax(expected||'token');
  pos++;return t;
 }
 function accept(t){if(peek()===t){pos++;return true}return false}
 function id(){if(!/^[a-zA-Z_]\w*$/.test(peek()||''))syntax('name');return take()}
 function type(){if(!['int','bool','string'].includes(peek()))syntax('int / bool / string');return take()}
 const types={int:'number',bool:'boolean',string:'string',unit:'undefined'};
 function check(value,kind){
  if(typeof value!==types[kind]||kind==='int'&&!Number.isSafeInteger(value))error('Expected '+kind);
  return value;
 }
 const bounded=v=>{
  if(typeof v==='string')chars+=v.length;
  if(--budget<0||chars>2000000||typeof v==='string'&&v.length>65536)error('Preview limit');
  if(typeof v==='number')check(v,'int');
  return v;
 };
 const functions=new Map(),priority=new Map([['==',1],['!=',1],['<',2],['>',2],['<=',2],['>=',2],['+',3],['-',3],['*',4]]);
 function binary(op,a,b){
  if(typeof a!==typeof b)error('Mismatched operands '+op);
  if(op==='==')return a===b;
  if(op==='!=')return a!==b;
  if(op==='+'&&typeof a==='string')return bounded(a+b);
  check(a,'int');
  return bounded(op==='+'?a+b:op==='-'?a-b:op==='*'?a*b:op==='<'?a<b:op==='>'?a>b:op==='<='?a<=b:a>=b);
 }
 function expression(min=0,depth=0){
  if(depth>40)error('Expression depth');
  const t=take();let left;
  if(t==='('){left=expression(0,depth+1);take(')')}
  else if(t==='-')left={op:'-',a:{literal:0},b:expression(5,depth+1)};
  else if(t.startsWith('"')||/^\d+$/.test(t)||t==='true'||t==='false')left={literal:JSON.parse(t)};
  else if(/^[a-zA-Z_]/.test(t)){
   if(accept('(')){
    const args=[];
    if(!accept(')')){do{args.push(expression(0,depth+1))}while(accept(','));take(')')}
    left={call:t,args};
   }else left={name:t};
  }else syntax('expression');
  while(priority.has(peek())&&priority.get(peek())>=min){
   const op=take();left={op,a:left,b:expression(priority.get(op)+1,depth+1)};
  }
  return left;
 }
 function block(depth=0){
  if(depth>24)error('Block depth');
  take('{');const statements=[];
  while(!accept('}')){
   if(accept('if')){
    const test=expression(),yes=block(depth+1),no=accept('else')?block(depth+1):[];
    statements.push({test,yes,no});continue;
   }
   if(accept('return'))statements.push({ret:expression()});
   else if(accept('let')){
    const mutable=accept('mut'),name=id(),kind=accept(':')?type():null;
    take('=');statements.push({name,kind,mutable,init:expression()});
   }else if(accept('print')){
    take('(');statements.push({print:expression()});take(')');
   }else{const name=id();take('=');statements.push({name,set:expression()})}
   take(';');
  }
  return statements;
 }
 while(peek()){
  take('fn');const name=id(),args=[];take('(');
  if(!accept(')')){
   do{const key=id();take(':');args.push([key,type()])}while(accept(','));
   take(')');
  }
  const result=accept('->')?type():'unit';
  if(functions.has(name)||new Set(args.map(a=>a[0])).size!==args.length)error('Duplicate '+name);
  functions.set(name,{args,result,body:block()});
 }
 function call(name,args,depth=0){
  if(depth>24||--budget<0)error('Preview call limit');
  const [a,b,c]=args;
  if(name==='convert.int_string'&&args.length===1)return String(check(a,'int'));
  if(name==='text.trim'&&args.length===1)return check(a,'string').trim();
  if(name==='text.len'&&args.length===1)return Array.from(check(a,'string')).length;
  if(name==='text.repeat'&&args.length===2){
   if(check(a,'string').length*check(b,'int')>65536||b<0||b>65536)error('Repeat limit');
   return bounded(a.repeat(b));
  }
  if(name==='text.slice'&&args.length===3){
   const chars=Array.from(check(a,'string'));
   if(check(b,'int')<0||check(c,'int')>chars.length||b>c)error('Slice bounds');
   return chars.slice(b,c).join('');
  }
  if(name==='text.lower'&&args.length===1)return check(a,'string').toLowerCase();
  if(name==='text.contains'&&args.length===2)return check(a,'string').includes(check(b,'string'));
  if(name==='text.replace'&&args.length===3){
   args.forEach(v=>check(v,'string'));
   if(!b||a.length+Math.floor(a.length/b.length)*Math.max(0,c.length-b.length)>65536)error('Replacement limit');
   return bounded(a.replaceAll(b,()=>c));
  }
  const fn=functions.get(name);
  if(!fn||args.length!==fn.args.length)error('Function / arity · '+name);
  const vars=new Map(fn.args.map(([key,t],i)=>[key,{value:check(args[i],t)}]));
  function value(e,d=0){
   if(d>64||--budget<0)error('Expression limit');
   if('literal' in e)return bounded(e.literal);
   if(e.op)return binary(e.op,value(e.a,d+1),value(e.b,d+1));
   if(e.call)return call(e.call,e.args.map(item=>value(item,d+1)),depth+1);
   if(!vars.has(e.name))error('Unknown variable · '+e.name);
   return vars.get(e.name).value;
  }
  function execute(body){
   for(const s of body){
    if(s.test){const result=execute(check(value(s.test),'bool')?s.yes:s.no);if(result!==undefined)return result}
    else if(s.ret)return value(s.ret);
    else if(s.print)output=bounded(output+value(s.print)+'\n');
    else if(s.init){
     const v=value(s.init);if(s.kind)check(v,s.kind);
     if(vars.has(s.name))error('Duplicate '+s.name);
     vars.set(s.name,{mutable:s.mutable,value:v});
    }else{
     const slot=vars.get(s.name),v=value(s.set);
     if(!slot?.mutable||typeof slot.value!==typeof v)error('Assignment · '+s.name);
     slot.value=v;
    }
   }
  }
  return check(execute(fn.body),fn.result);
 }
 if(!functions.has('main'))error('fn main() {}');
 if(!functions.has('view')&&!config.trim()){
  budget=15000;call('main',[]);
  return {output};
 }
 const lines=config.trim().split(/\r?\n/),events=new Map();
 if(lines.shift()!=='INFINITE-NATIVE 1')error('ui/native.conf · INFINITE-NATIVE 1');
 let initial,stateType,view,theme='light',width=640,title='INFINITE';
 for(const line of lines){
  const [k,a,b,c,d]=line.split('\t');
  if(k==='state'){stateType=a;initial=a==='string'?b:JSON.parse(b);check(initial,a)}
  else if(k==='event'){
   if(!a||!d||events.has(a)||events.size>=64)error('event · '+a);
   events.set(a,{fn:b,type:c,label:d});
  }else if(k==='view')view=a;
  else if(k==='theme')theme=a;
  else if(k==='width')width=Number(a);
  else if(k==='title')title=a;
  else if(k&&!k.startsWith('#')&&!/^(background|foreground|border|accent|on-accent|raised|surface|muted|height|padding|gap|radius|shadow|control-height|font-size|heading-size)$/.test(k))error('native.conf · '+k);
 }
 if(!Number.isInteger(width)||width<360||width>1200||!['light','dark'].includes(theme)||!view||!stateType)error('native.conf · width / theme / view / state');
 for(const {fn,type} of events.values()){
  const f=functions.get(fn);
  if(!f||f.args.length!==2||f.args[0][1]!==stateType||f.args[1][1]!==type||f.result!==stateType)error('Event signature · '+fn);
 }
 function draw(state){
  const tree=check(call(view,[state]),'string');
  const rows=tree.split('\n');if(rows.shift()!=='INFINITE-UI 1')error('INFINITE-UI 1');
  const root=[],stack=[root];let count=0,controls=0;
  for(const line of rows){
   const [kind,arg,...rest]=line.split('\t');
   if(kind==='end'){if(stack.length<2)error('Extra end');stack.pop();continue}
   if(++count>256||line.length>2056)error('Node limits');
   const node={kind,arg,rest};stack.at(-1).push(node);
   if(['card','column','grid','row','inline','panel','list','toolbar','navigation'].includes(kind)){
    if(stack.length>=12||arg!==undefined)error('Group · '+kind);
    node.children=[];stack.push(node.children);
   }else if(['button','input','password','select','checkbox','switch','date','color','number','slider','time'].includes(kind)){
    const event=events.get(arg);
    if(!event||++controls>64)error('event · '+arg);
    const t=['button','checkbox','switch'].includes(kind)?'bool':['number','slider'].includes(kind)?'int':'string';
    if(event.type!==t)error('Input type · '+arg);
    if(kind==='select'&&!rest.slice(1).includes(rest[0]))error('select · '+arg);
    if(['switch','checkbox'].includes(kind)&&!['true','false'].includes(rest[0]))error('bool · '+arg);
    node.label=event.label;
   }else if(kind==='badge'&&rest.length){
    if(rest.length!==1||!['primary','success','danger','warning','outline'].includes(arg))error('Badge role');
    node.arg=rest[0];node.rest=[arg];
   }else if(!['heading','text','caption','list-item','code','badge','callout','divider','spacer','progress','widget'].includes(kind)||rest.length)error('Component · '+kind);
   if(kind==='widget'&&arg?.startsWith('draw:')){
    const paths=arg.slice(5).split('/').map(line=>line.split(' '));
    if(arg.length>2048||paths.flat().length>256||paths.some(line=>line.length<2||line.some(pt=>!/^\d{1,4},\d{1,4}$/.test(pt)||pt.split(',').some(x=>+x>1000))))error('SVG coordinates');
   }else if(kind==='widget'&&!['media','file','clock','utc','vector','scroll','motion','tone','video','poster','still','fade','slide','scale','pulse','spin','bounce','flip','shimmer'].includes(arg))error('Widget · '+arg);
   if(kind==='progress'&&(!/^\d+$/.test(arg)||Number(arg)>100))error('progress');
  }
  if(stack.length!==1||!count)error('Empty tree / missing end');
  return {tree,root};
 }
 let state=initial;
 budget=15000;
 return {theme,title,width,...draw(state),dispatch(id,input){
  const e=events.get(id);if(!e)error('event · '+id);
  budget=15000;chars=0;output='';
  const next=check(call(e.fn,[state,check(input,e.type)]),stateType);
  const result=draw(next);state=next;return result;
 }};
}

// Only the converter's bounded HTML subset is previewed. No innerHTML,
// navigation, URLs or page scripts. Treat any other printed output as text.
function paintOutput(area,output){
 const doc=/^<style>\n([\s\S]*?)\n<\/style>\n([\s\S]*)$/.exec(output);
 if(!doc){
  const text=document.createElement('pre');text.textContent=output;area.append(text);return;
 }
 const sheet=rules(doc[1]),root=parse(doc[2]);
 const host=document.createElement('div'),shadow=host.attachShadow({mode:'open'});
 const style=document.createElement('style');
 style.textContent='*{max-width:100%;box-sizing:border-box;overflow-wrap:anywhere}div,form,section,article{gap:.6rem;flex-wrap:wrap}button,input,select{font:inherit;padding:.5rem;border-radius:8px;border:1px solid #888}button{background:#eeefe9;color:#111210}button+button{color:inherit}';
 shadow.append(style);
 function create(n,parents=[]){
  if(typeof n==='string')return document.createTextNode(n);
  const el=document.createElement(n.tag==='form'?'div':n.tag);
  const props=computed(n,sheet,parents);
  for(const [key,value] of Object.entries(props))el.style.setProperty(key,typeof value==='number'?value+'px':value);
  if(n.tag==='input'&&['file','text','tel','email','url','password','checkbox','range','search','date','time','color','number'].includes(n.type))el.type=n.type;
  for(const key of ['min','max','value','placeholder','aria-label','checked','selected'])if(Object.hasOwn(n,key))el.setAttribute(key,n[key]);
  el.append(...n.children.map(c=>create(c,[...parents,n])));return el;
 }
 shadow.append(...root.children.map(c=>create(c)));area.append(host);
}

export function bindStudio(base){
 const studio=document.querySelector('#ui-studio');
 if(!studio)return ()=>{};
 const get=id=>studio.querySelector('#studio-'+id);
 const source=get('source'),config=get('config'),status=get('status'),area=get('preview'),select=get('sample'),width=get('width');
 let version=0,converted,links=[],extension='infinite';
 function message(text,error=false){status.dataset.error=error?'1':'0';status.textContent=text}
 function node(tag,text,cls){
  const el=document.createElement(tag);
  if(cls)el.className=cls;
  if(text!=null)el.textContent=text;
  return el;
 }
 function releaseMedia(scope){
  for(const player of scope.querySelectorAll('video[src^="blob:"],audio[src^="blob:"]')){
   player.pause();URL.revokeObjectURL(player.src);player.removeAttribute('src');
  }
 }
 function discard(){
  for(const url of links)URL.revokeObjectURL(url);
  links=[];get('files').replaceChildren();
 }
 function save(name,body){
  const a=node('a','↓ '+name,'ui-button ui-secondary');
  a.href=URL.createObjectURL(new Blob([body],{type:'text/plain;charset=utf-8'}));
  links.push(a.href);a.download=name.split('/').at(-1);get('files').append(a);
 }
 function resize(){
  area.style.width=width.value+'px';
  get('pixels').textContent=Math.round(area.getBoundingClientRect().width)+' px';
 }
 let reflow;
 width.oninput=()=>{area.style.maxWidth='none';resize();reflow?.()};
 let fitting=false;
 function fit(){
  const parent=area.parentNode,style=getComputedStyle(parent);
  const available=parent.clientWidth-parseFloat(style.paddingLeft)-parseFloat(style.paddingRight);
  const previous=width.value;
  width.value=Math.floor(available);
  resize();
  if(previous!==width.value)reflow?.();
 }
 get('fit').onclick=()=>{fitting=true;fit()};
 width.addEventListener('input',()=>{fitting=false});
 new ResizeObserver(()=>fitting?fit():resize()).observe(area.parentNode);
 function workerMain(){
  let wasm;
  self.onmessage=async({data:{url,parts}})=>{
   try{
    if(!wasm){
     const response=await fetch(url);
     if(!response.ok)throw Error('Studio VM · '+response.status);
     wasm=(await WebAssembly.instantiate(await response.arrayBuffer(),{})).instance.exports;
    }
    const bytes=new TextEncoder().encode(parts.join('\0'));
    const ptr=wasm.input(bytes.length);
    if(!ptr)throw Error('Source too large');
    new Uint8Array(wasm.memory.buffer,ptr,bytes.length).set(bytes);
    const n=wasm.execute();
    const reply=new TextDecoder().decode(new Uint8Array(wasm.memory.buffer,wasm.output(),n));
    if(reply[0]!=='+')throw Error(reply.slice(1));
    self.postMessage({result:reply.slice(1)});
   }catch(e){self.postMessage({error:e.message})}
  };
 }
 let worker,pending;
 function stop(reason='Stopped'){
  reflow=null;worker?.terminate();worker=null;
  pending?.(Error(reason));pending=null;get('stop').disabled=true;
 }
 function invoke(...parts){
  if(pending||parts.some(x=>x.includes('\0')))throw Error('Invalid or busy VM');
  if(!worker){
   const blob=URL.createObjectURL(new Blob(['('+workerMain.toString()+')()'],{type:'text/javascript'}));
   try{worker=new Worker(blob)}finally{URL.revokeObjectURL(blob)}
  }
  get('stop').disabled=false;
  return new Promise((resolve,reject)=>{
   const timer=setTimeout(()=>stop('VM timeout'),30000);
   pending=err=>{clearTimeout(timer);reject(err)};
   const owner=worker;
   worker.onerror=e=>{if(owner===worker)stop(e.message)};
   worker.onmessage=({data})=>{
    if(owner!==worker)return;
    clearTimeout(timer);pending=null;
    if(data.error)reject(Error(data.error));else resolve(data.result);
   };
   worker.postMessage({url:new URL('../../../studio.wasm',base).href,parts});
  });
 }
 function settings(value){
  return new Map(value.split(/\r?\n/).map(line=>line.split('\t')));
 }
 function restyle(value){
  for(const k of [...area.style])if(k.startsWith('--'))area.style.removeProperty(k);
  const colors={background:'bg',foreground:'text',border:'line',surface:'surface',muted:'muted',raised:'raised',accent:'accent','on-accent':'on-accent'};
  for(const [k,v] of settings(value)){
   if(Object.hasOwn(colors,k)&&/^#[0-9a-f]{6}$/i.test(v))area.style.setProperty('--ui-'+colors[k],v);
   if(['gap','radius','padding','control-height','shadow','font-size','heading-size','height'].includes(k)&&/^\d{1,4}$/.test(v))area.style.setProperty('--pv-'+k,v+'px');
  }
 }
 function adapt(n){
  if(n.children.length||['row','inline','column','card','list','navigation','toolbar','panel','grid'].includes(n.kind))return {kind:n.kind,children:n.children.map(adapt)};
  if(!n.input)return {kind:n.kind,arg:n.text,rest:n.kind==='badge'?[n.variant]:[]};
  const [arg,type]=n.input.split(':');
  const kind=n.kind;
  return {kind,arg,label:n.text,rest:kind==='button'?[n.variant]:[kind==='action'&&type==='bool'?'true':n.value,...n.options]};
 }
 function setConfig(text){
  config.value=text;config.dispatchEvent(new Event('highlight'));get('fields').hidden=false;
 }
 function isUI(code,conf){
  const mode=get('target').value;
  if(mode!=='auto')return mode==='ui';
  const fn=settings(conf).get('view')||'view';
  const clean=code.replace(/"(?:\\.|[^"\\])*"|\/\/[^\n]*/g,' ');
  return [...clean.matchAll(/\bfn\s+([A-Za-z_]\w*)\s*\(/g)].some(m=>m[1]===fn||m[1]==='view');
 }
 function toggleWide(){
  const wide=studio.classList.toggle('studio-wide');
  get('expand').setAttribute('aria-pressed',String(wide));
  document.body.classList.toggle('studio-expanded',wide);resize();
 }
 get('expand').onclick=toggleWide;
 document.addEventListener('keydown',e=>{
  if(e.key==='Escape'&&studio.classList.contains('studio-wide'))toggleWide();
 });
 get('target').onchange=()=>{
  version++;stop();discard();releaseMedia(area);area.replaceChildren();
  get('fields').hidden=!isUI(source.value,config.value);message(studio.dataset.edited);
 };
 async function fullRun(code,conf){
  if(!isUI(code,conf))return {output:await invoke('run',code)};
  if(!conf.trim()){conf=await invoke('config',code);setConfig(conf)}
  const opts=settings(conf);
  const tree=reply=>({root:[adapt(JSON.parse(reply))]});
  return {...tree(await invoke('open',conf,code)),width:Number(opts.get('width')||640),theme:opts.get('theme')||'light',title:opts.get('title')||'INFINITE',
   measure:async w=>JSON.parse(await invoke('layout',String(w),conf)),
   dispatch:async(id,value)=>tree(await invoke('event',id,String(value)))};
 }
 get('run').onclick=()=>render('run');
 get('stop').onclick=()=>{version++;stop();releaseMedia(area);area.replaceChildren();message('Stopped')};
 get('infer').onclick=async()=>{
  if(config.value.trim()&&!confirm('Replace ui/native.conf?'))return;
  const rev=++version;stop();
  get('target').value='ui';
  try{setConfig(await invoke('config',source.value));render('run')}catch(e){if(rev===version)message(e.message,true)}
 };
 async function render(mode){
  stop();

  const rev=++version;
  discard();releaseMedia(area);area.replaceChildren();delete area.dataset.layout;message('');
  delete status.dataset.loaded;
  try{
   const pair=splitPortable(source.value);
   if(pair.config){
    source.value=pair.source;source.dispatchEvent(new Event('highlight'));setConfig(pair.config);
   }
   get('fields').hidden=!isUI(source.value,config.value);
   message('Running…');
   const program=await fullRun(source.value,config.value);
   if(rev!==version)return;
   let started;
   restyle('output' in program?'':config.value);
   if('output' in program){
    area.style.maxWidth='100%';area.removeAttribute('data-theme');
    if(mode==='run')area.append(node('pre',program.output));
    else paintOutput(area,program.output);
    stop();message('Done');resize();return;
   }
   area.style.maxWidth='100%';width.value=program.width;if(fitting)fit();area.dataset.theme=program.theme;
   let queue=Promise.resolve(),boxes=[],layoutVersion=0;
   async function measure(){
    if(rev!==version)return;
    const w=Number(width.value),seq=++layoutVersion;
    const [height,rects]=await program.measure(w);
    if(rev!==version||seq!==layoutVersion||w!==Number(width.value))return;
    if(rects.length!==boxes.length)throw Error('Native layout tree mismatch');
    area.style.maxWidth='none';
    area.firstElementChild.style.height=height+'px';
    boxes.forEach(({el,parent},i)=>{
     const [x,y,width,height]=rects[i];
     const [px,py]=parent<0?[0,0]:rects[parent];
     Object.assign(el.style,{left:(x-px)+'px',top:(y-py)+'px',width:width+'px',height:height+'px'});
    });
    area.dataset.layout='native';
    resize();
   }
   reflow=()=>{
    const current=++layoutVersion;
    queue=queue.then(()=>{if(current===layoutVersion)return measure()}).catch(e=>{if(rev===version)message(e.message,true)});
   };
   function dispatch(id,value){
    queue=queue.then(()=>applyEvent(id,value));return queue;
   }
   async function applyEvent(id,value){
    if(version!==rev)return;
    try{
     const result=await program.dispatch(id,value);
     if(version!==rev)return;
     show(result.root);await measure();if(version!==rev)return;
     message(program.title+' · '+id);
     area.querySelectorAll('[data-event]').forEach(el=>{if(el.dataset.event===id)el.focus({preventScroll:true})});
    }catch(e){if(version===rev)message(e.message,true)}
   }
   function widget(name){
    if(['still','fade','slide','scale','pulse','spin','bounce','flip','shimmer'].includes(name)){
     const stage=node('div',null,'ui-animation-stage'),shape=node('span','∞','ui-animation-shape');
     shape.dataset.motion=name;stage.append(shape);return stage;
    }
    if(name.startsWith('draw:')){
     const canvas=node('canvas');canvas.width=220;canvas.height=112;
     const ctx=canvas.getContext('2d');ctx.strokeStyle=getComputedStyle(area).color;ctx.lineWidth=3;
     ctx.beginPath();
     for(const line of name.slice(5).split('/'))line.split(' ').forEach((point,i)=>{
      const [x,y]=point.split(',').map(Number);
      ctx[i?'lineTo':'moveTo'](4+x*.212,3+y*.106);
     });
     ctx.stroke();return canvas;
    }
    if(name==='media'){
     const box=node('div'),file=node('input');file.type='file';file.setAttribute('aria-label','Local media');
     box.append(file);
     file.onchange=()=>{
      const item=file.files[0];if(!item)return;
      const player=node(item.type.startsWith('audio/')?'audio':'video');
      player.controls=true;player.preload='metadata';
      player.onerror=()=>message('Unsupported media · '+item.name,true);
      player.src=URL.createObjectURL(item);
      releaseMedia(box);box.replaceChildren(file,player);
     };
     return box;
    }
    if(name==='file'){
     const file=node('input');file.type='file';file.setAttribute('aria-label','File');return file;
    }
    if(name==='clock'||name==='utc'){
     const clock=node('time',null,'ui-clock');
     const format=new Intl.DateTimeFormat('en-GB',{timeStyle:'medium',hour12:false,timeZone:name==='utc'?'UTC':undefined});
     const tick=()=>{clock.textContent=format.format(new Date())};
     tick();
     const timer=setInterval(()=>{if(!clock.isConnected)clearInterval(timer);else tick()},1000);
     return clock;
    }
    if(name==='scroll'){
     const box=node('div',null,'ui-scroll-demo');box.tabIndex=0;
     for(let i=1;i<=7;i++)box.append(node('p','INFINITE '+i));
     return box;
    }
    if(name==='vector'){
     const canvas=node('canvas');canvas.width=320;canvas.height=112;
     const ctx=canvas.getContext('2d');ctx.strokeStyle=getComputedStyle(area).color;ctx.lineWidth=7;
     ctx.beginPath();ctx.moveTo(160,56);
     for(let i=0;i<=100;i++){const t=i*Math.PI/50;ctx.lineTo(160+70*Math.sin(t),56+27*Math.sin(2*t))}
     ctx.stroke();return canvas;
    }
    if(name==='motion')return node('div','●','pv-motion');
    const audio=name==='tone',media=node(audio?'audio':'video');
    media.src=new URL('../../../media/'+(audio?'test-tone.wav':'preview.webm'),base);
    media.controls=audio;media.preload='metadata';
    if(!audio){media.playsInline=true;media.muted=true;media.loop=media.autoplay=name==='video'}
    return media;
   }
   function paint({kind,arg,rest,label}){
    if(kind==='widget')return widget(arg);
    if(kind==='spacer')return node('div',null,'pv-spacer');
    if(kind==='progress'){const el=node('progress');el.max=100;el.value=Number(arg);return el}
    if(kind==='button'){
     const role=['secondary','outline','ghost','danger','chip'].includes(rest[0])?rest[0]:'primary';
     const el=node('button',label,'ui-'+role);el.type='button';el.title=label;el.dataset.event=arg;el.onclick=()=>dispatch(arg,true);return el;
    }
    if(label!==undefined){
     const timed=kind==='timed-input',action=kind==='action';if(timed||action)kind='input';
     const toggle=kind==='checkbox'||kind==='switch';
     const wrap=node('label',null,toggle?'pv-check':'pv-field');
     const el=node(kind==='select'?'select':'input');
     el.dataset.event=arg;el.autocomplete='off';
     if(kind==='select')for(const option of rest.slice(1))el.add(new Option(option,option));
     else el.type=toggle?'checkbox':kind==='slider'?'range':kind==='input'?'text':kind;
     if(kind==='switch'){el.className='ui-switch';el.setAttribute('role','switch')}
     if(toggle){el.checked=rest[0]==='true';wrap.append(el,node('span',label))}
     else{
      if(kind==='number'||kind==='slider'){el.min=0;el.max=100}
      el.value=rest[0]||'';wrap.append(node('span',label),el);
     }
     const submit=()=>{
      if(!el.reportValidity()||!el.isConnected)return;
      if(kind==='number'&&!Number.isInteger(el.valueAsNumber)){message('Expected integer',true);return}
      dispatch(arg,timed?String(Math.min(99999999,Math.max(1,Math.round(performance.now()-started)))).padStart(8,'0')+el.value:toggle?el.checked:['number','slider'].includes(kind)?el.valueAsNumber:el.value);
     };
     if(timed||action||['time','date'].includes(kind)){
      const fid='studio-input-'+arg;el.id=fid;wrap.htmlFor=fid;
      const apply=node('button','Apply','ui-primary');apply.type='button';apply.onclick=e=>{e.preventDefault();submit()};
      wrap.classList.add('pv-submit');wrap.append(apply);
     }
     if(['input','password','time','date'].includes(kind)){
      el.placeholder='↵ Enter';
      el.onkeydown=e=>{if(e.key==='Enter'&&!e.isComposing){e.preventDefault();submit()}};
     }else el.onchange=submit;
     return wrap;
    }
    const tag={heading:'h3',text:'p',caption:'small',divider:'hr',code:'pre',badge:'span',callout:'div','list-item':'div'}[kind];
    return node(tag,arg,kind==='badge'?'ui-x-badge'+(rest[0]&&rest[0]!=='primary'?' ui-x-badge-'+rest[0]:''):kind==='callout'?'ui-callout':'');
   }
   function show(nodes){
    started=performance.now();
    const container=node('div',null,'pv-stack');
    boxes=[];
    function place(n,parent){
     const index=boxes.length,el=node('div',null,'pv-box');
     boxes.push({el,parent});el.dataset.kind=n.kind;
     if(n.children){
      el.append(...n.children.map(child=>place(child,index)));
     }else el.append(paint(n));
     return el;
    }
    container.classList.add('pv-native');
    container.append(...nodes.map(n=>place(n,-1)));
    releaseMedia(area);area.replaceChildren(container);resize();
   }
   show(program.root);queue=measure();await queue;
   if(rev===version)message(program.title+' · '+program.theme);
  }catch(e){if(version===rev){stop();message(e.message,true)}}
 }
 function load(result,mode){
  get('target').value='auto';
  extension=result.config?'infinite':'infy';
  const pair=splitPortable(result.source);
  source.value=pair.source;config.value=result.config||pair.config;
  for(const el of [source,config])el.dispatchEvent(new Event('highlight'));
  get('fields').hidden=!config.value;get('name').textContent='main.'+extension;
  return render(result.script?'run':mode);
 }
 get('app').onchange=async e=>{
  const key=e.target.value;if(!key)return;
  e.target.value='';const rev=++version;stop();
  try{
   const [source,config]=await Promise.all(['main.infy','ui/native.conf'].map(async file=>{
    const res=await fetch(new URL('apps/'+key+'/'+file,base));if(!res.ok)throw Error(key);return res.text();
   }));
   if(rev===version){select.value='';load({source,config},'run')}
  }catch(e){if(rev===version)message(e.message,true)}
 };
 async function sample(key){
  if(!key){if(converted)load(converted);return}
  if(!Array.from(select.options).some(option=>option.value===key&&key))return;
  const rev=++version;stop();
  try{
   const [code,conf]=await Promise.all(['main.infinite','ui/native.conf'].map(async name=>{
    const res=await fetch(new URL('uilibs/native-samples/'+key+'/'+name,base));
    if(!res.ok)throw Error(key+' · '+res.status);return res.text();
   }));
   if(rev===version){select.value=key;const loading=load({source:code,config:conf});const current=version;await loading;if(current===version)status.dataset.loaded=key}
  }catch(e){if(rev===version)message(e.message,true)}
 }
 const fromHash=()=>{if(location.hash.startsWith('#studio-'))sample(location.hash.slice(8))};
 window.addEventListener('hashchange',fromHash);
 select.onchange=()=>sample(select.value);
 get('render').onclick=()=>render('preview');
 get('open').onchange=async e=>{
  const files=[...e.target.files];e.target.value='';
  if(!files.length)return;
  const rev=++version;stop();
  try{
   const program=files.find(f=>/\.(infy|infinite)$/i.test(f.name));
   const conf=files.find(f=>f.name.toLowerCase()==='native.conf');
   if(!program||files.length!==(conf?2:1)||files.some(f=>f.size>1000000)||conf&&conf.size>32768)throw Error('main.infinite + native.conf / main.infy');
   const [code,settings]=await Promise.all([program.text(),conf?.text()]);
   if(rev!==version)return;

   select.value='';load({source:code,config:settings},'run');extension=program.name.split('.').at(-1).toLowerCase();
   get('name').textContent='main.'+extension;
  }catch(error){if(rev===version)message(error.message,true)}
 };
 get('save').onclick=()=>{
  const conf=isUI(source.value,config.value)?config.value:'';
  discard();
  try{
   const code=portableSource(source.value,conf);
   if(new TextEncoder().encode(code).length>1000000)throw Error('Source · 1 MB');
   save('main.'+extension,code);
   if(conf)save('ui/native.conf',conf);
  }catch(e){message(e.message,true)}
 };
 for(const el of [source,config]){
  el.oninput=()=>{stop();delete status.dataset.loaded;version++;discard();releaseMedia(area);area.replaceChildren();message(studio.dataset.edited)};
  el.onkeydown=e=>{
   if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='s'){e.preventDefault();get('save').click();return}
   if((e.ctrlKey||e.metaKey)&&e.key==='Enter'){e.preventDefault();render('run')}
   if(e.key==='Tab'&&!e.shiftKey&&!e.ctrlKey&&!e.altKey&&!e.metaKey){
    e.preventDefault();el.setRangeText(el===config?'\t':'    ',el.selectionStart,el.selectionEnd,'end');
    el.dispatchEvent(new Event('input',{bubbles:true}));
   }
  };
 }
 return result=>{
  const first=!converted;
  converted=result;select.value='';load(result);
  if(first)fromHash();
 };
}
