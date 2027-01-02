// Small, deterministic fragment grammar shared by the portal and CLI tests.
// Never create DOM elements from input, resolve URLs or evaluate user code.
const quote=JSON.stringify;
const fail=message=>{throw Error(message)};
const clean=s=>s.replace(/\s+/gu,' ').trim();
const decode=s=>s.replace(/&(lt|gt|amp|quot|apos|nbsp|#39);/g,(_,id)=>({lt:'<',gt:'>',amp:'&',quot:'"',apos:"'",nbsp:' ','#39':"'"}[id]));
const tags='div main section article header footer nav h1 h2 h3 h4 h5 h6 form input select option ul ol li table thead tbody tr th td pre p span small strong code button hr progress meter output dialog label br time ruby rt rp aside figure figcaption blockquote em b mark kbd samp fieldset legend address details summary dl dt dd tfoot caption i u s sub sup abbr cite q var del ins textarea audio video svg title g path line rect circle ellipse polyline polygon math mi mn mtext mo mrow msqrt mroot mfrac msup msub msubsup iframe embed object'.split(' ');
function parse(html,native=false){
 const root={tag:'root',children:[]}, stack=[root];
 let count=0;
 for(const token of html.replace(/<!--[^]*?-->/g,'').match(/<[^<>]*>|[^<]+|</g)||[]){
  const parent=stack.at(-1);
  if(!token.startsWith('<')){
   if(clean(token))parent.children.push(clean(decode(token)));
   continue;
  }
  const match=/^<(\/?)([a-z][a-z0-9]*)([^<>]*)>$/i.exec(token);
  if(!match)fail('HTML: '+token);
  const [,close,name,attrs]=match,tag=name.toLowerCase();
  if(close){
   if(stack.length===1||parent.tag!==tag||attrs.trim())fail('HTML: '+token);
   stack.pop();continue;
  }

  if(!tags.includes(tag)||++count>320||stack.length>20)fail('HTML: '+tag+' (max 320 / depth 20)');
  if(!native&&['embed','iframe','object','audio','video','svg','math'].includes(tag))fail('Native only · '+tag);
  const node={tag,children:[]};
  const empty=['hr','br','input','embed'].includes(tag)||/\/\s*$/.test(attrs);
  let rest=empty?attrs.replace(/\/\s*$/,''):attrs;
  while(rest.trim()){
   const flag=/^\s+(checked|selected|controls)(?=\s|$)/.exec(rest);
   if(flag){node[flag[1]]='';rest=rest.slice(flag[0].length);continue}
   const attr=/^\s+(id|class|style|value|max|min|name|role|aria-label|placeholder|type|checked|selected|controls|viewBox|xmlns|width|height|x|y|x1|x2|y1|y2|cx|cy|rx|ry|r|points|d|stroke|fill|stroke-width|stroke-linecap|display|srcdoc|src|data|title|for|aria-hidden)\s*=\s*(?:"([^"]*)"|'([^']*)')/.exec(rest);
   if(!attr||Object.hasOwn(node,attr[1]))fail('Attribute: '+rest);
   if(['src','data','srcdoc'].includes(attr[1])&&(!native||!['embed','object','iframe'].includes(tag)))fail('Local embeds only');
   node[attr[1]]=decode(attr[2]??attr[3]);rest=rest.slice(attr[0].length);
  }
  parent.children.push(node);
  if(!empty)stack.push(node);
 }
 if(stack.length!==1)fail('</'+stack.at(-1).tag+'>');
 return root;
}
// Lower static SVG outlines to a compact 2:1 coordinate space shared by all hosts.
function drawing(svg){
 const box=(svg.viewBox||('0 0 '+(svg.width||200)+' '+(svg.height||100))).trim().split(/[\s,]+/).map(Number);
 const [left,top,width,height]=box;
 if(box.length!==4||!box.every(Number.isFinite)||width<=0||height<=0)fail('SVG viewBox');
 const scale=Math.min(1000/width,500/height),paths=[];
 let count=0,line;
 function point(x,y,move=false){
  if(!Number.isFinite(x+y)||++count>256)fail('SVG · max 256 points');
  if(move){line=[];paths.push(line)}
  if(!line)fail('SVG · M');
  const coord=n=>Math.round(Math.min(1000,Math.max(0,n)));
  line.push(coord(500+(x-left-width/2)*scale)+','+coord(500+(y-top-height/2)*scale*2));
 }
 function path(d){
  const a=d.match(/[a-z]|[-+]?(?:\d*\.?\d+)(?:e[+-]?\d+)?/ig)||[];
  if(/[^\sa-z0-9.,+-]/i.test(d))fail('SVG path');
  let i=0,x=0,y=0,bx,by,cmd,cx,cy;
  const number=()=>{const n=Number(a[i++]);if(!Number.isFinite(n))fail('SVG coordinate');return n};
  while(i<a.length){
   if(/^[a-z]$/i.test(a[i]))cmd=a[i++];
   if(!cmd||bx===undefined&&!/[Mm]/.test(cmd))fail('SVG path · M');
   const op=cmd.toUpperCase(),dx=op===cmd?0:x,dy=op===cmd?0:y;
   let u,v;
   if(op==='Z'){u=bx;v=by;cmd=null}
   else if(op==='H'){u=number()+dx;v=y}
   else if(op==='V'){u=x;v=number()+dy}
   else if(op==='M'||op==='L'){u=number()+dx;v=number()+dy}
   else if(['C','S','Q'].includes(op)){
    const ax=op==='S'?2*x-(cx??x):number()+dx,ay=op==='S'?2*y-(cy??y):number()+dy;
    cx=op==='Q'?ax:number()+dx;cy=op==='Q'?ay:number()+dy;
    u=number()+dx;v=number()+dy;
    for(let j=1;j<16;j++){
     const t=j/16,r=1-t;
     const curve=(a,b,c,d)=>op==='Q'?r*r*a+2*r*t*b+t*t*d:r**3*a+3*r*r*t*b+3*r*t*t*c+t**3*d;
     point(curve(x,ax,cx,u),curve(y,ay,cy,v));
    }
   }else fail('SVG · '+op);
   if(op==='M'){bx=u;by=v;cmd=cmd==='M'?'L':'l'}
   if(!['C','S'].includes(op))cx=cy=undefined;
   point(u,v,op==='M');x=u;y=v;
  }
 }
 function shape(n){
  const x=+(n.x||0),y=+(n.y||0),w=+n.width,h=+n.height;
  if(n.tag==='g')n.children.forEach(shape);
  else if(n.tag==='path')path(n.d||'');
  else if(n.tag==='line'){point(+(n.x1||0),+(n.y1||0),true);point(+(n.x2||0),+(n.y2||0))}
  else if(n.tag==='rect'){
   if(!(w>0&&h>0))fail('SVG rect');
   point(x,y,true);point(x+w,y);point(x+w,y+h);point(x,y+h);point(x,y);
  }else if(['polygon','polyline'].includes(n.tag)){
   const list=(n.points||'').trim().split(/[\s,]+/).map(Number);
   for(let i=0;i<list.length;i+=2)point(list[i],list[i+1],!i);
   if(n.tag==='polygon')point(list[0],list[1]);
  }else if(['circle','ellipse'].includes(n.tag)){
   const rx=+(n.r??n.rx),ry=+(n.r??n.ry);
   if(!(rx>0&&ry>0))fail('SVG radius');
   for(let i=0;i<=40;i++)point(+(n.cx||0)+rx*Math.cos(i*Math.PI/20),+(n.cy||0)+ry*Math.sin(i*Math.PI/20),!i);
  }else if(n.tag!=='title')fail('SVG · '+n.tag);
 }
 svg.children.forEach(shape);
 const name='draw:'+paths.map(p=>p.join(' ')).join('/');
 if(!paths.length||paths.some(p=>p.length<2)||name.length>2048)fail('SVG complexity');
 return name;
}

function formula(n){
 if(typeof n==='string')return n;
 const a=n.children.map(formula);
 const arity={msqrt:1,mfrac:2,msup:2,msub:2,mroot:2,msubsup:3};
 if(arity[n.tag]&&a.length!==arity[n.tag])fail('MathML · '+n.tag);
 function script(v,up){
  const glyphs=up?'⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻':'₀₁₂₃₄₅₆₇₈₉₊₋';
  return /^[0-9+-]+$/.test(v)?Array.from(v,c=>glyphs['0123456789+-'.indexOf(c)]).join(''):(up?'^':'_')+'('+v+')';
 }
 const [v,b,c]=a;
 switch(n.tag){
  case 'math':case 'mrow':case 'mi':case 'mn':case 'mtext':return a.join('');
  case 'mo':return ' '+a.join('')+' ';
  case 'msqrt':return '√('+v+')';
  case 'mroot':return script(b,true)+'√('+v+')';
  case 'msup':return v+script(b,true);
  case 'msub':return v+script(b,false);
  case 'msubsup':return v+script(b,false)+script(c,true);
  case 'mfrac':return '('+v+') ⁄ ('+b+')';
  default:fail('MathML · '+n.tag);
 }
}
function declarations(source){
 const result={};
 for(const part of source.split(';')){
  if(!part.trim())continue;
  const rgb=/^\s*([a-z-]+)\s*:\s*rgb\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)\s*$/i.exec(part);
  if(rgb&&rgb.slice(2).some(n=>Number(n)>255))fail('CSS · RGB');
  const normalized=rgb?rgb[1]+':#'+rgb.slice(2).map(n=>Number(n).toString(16).padStart(2,'0')).join(''):part
   .replace(/#([a-f0-9]{3})\s*$/i,(_,v)=>'#'+[...v].map(c=>c+c).join(''))
   .replace(/(:\s*)(\d*\.?\d+)rem\s*$/i,(_,prefix,n)=>prefix+Math.round(Number(n)*16)+'px');
  const m=/^\s*([a-z-]+)\s*:\s*([a-z0-9#-]+)\s*$/i.exec(normalized);
  if(m)m[1]=m[1].toLowerCase();
  const options={display:['block','flex','inline-flex','grid','none'],'flex-direction':['row','column'],'font-weight':['normal','bold','700'],'color-scheme':['dark','light'],background:['#111210','#eeefe9','#191b18','#22241f'],color:['#ff9ba8']};
  if(m&&m[1]==='width'&&/^\d{3,4}px$/.test(m[2])){
   const px=parseInt(m[2],10);if(px<360||px>1200)fail('width · 360–1200px');
   result.width=px;continue;
  }
  if(m&&m[1]==='gap'&&/^(?:0|[0-9]{1,2}px)$/.test(m[2])){
   result.gap=parseInt(m[2],10);continue;
  }
  if(m&&m[1]==='font-weight'&&/^[1-9]00$/.test(m[2]))m[2]=+m[2]>=600?'bold':'normal';
  if(m&&m[1]==='background-color')m[1]='background';
  const ranges={height:[32,2400],padding:[0,48],'border-radius':[0,48],'font-size':[10,32]};
  if(m&&Object.hasOwn(ranges,m[1])&&/^(?:0|\d+px)$/.test(m[2])){
   const px=parseInt(m[2]),[lo,hi]=ranges[m[1]];
   if(px<lo||px>hi)fail('CSS · '+part);
   result[m[1]]=px;continue;
  }
  if(m&&['color','background','border-color','accent-color'].includes(m[1])&&/^#[0-9a-f]{6}$/i.test(m[2])){
   result[m[1]]=m[2].toLowerCase();continue;
  }
  if(!m||!options[m[1]]?.includes(m[2].toLowerCase()))fail('CSS: '+part);
  result[m[1]]=m[2].toLowerCase();
 }
 return result;
}
function rules(css){
 const list=[];
 let rest=css.replace(/\/\*[\s\S]*?\*\//g,'').trim();
 while(rest){
  const m=/^([^{}]+)\{([^{}]*)\}/.exec(rest);
  if(!m)fail('CSS: '+rest.slice(0,64));
  const props=declarations(m[2]);
  for(const raw of m[1].split(',')){
   const selector=raw.trim().replace(/\s*>\s*/g,' > ').split(/\s+/);
   const s=selector.at(-1);
   if(!/^(?:[a-zA-Z_][\w-]*)?(?:[.#][a-zA-Z_][\w-]*)*$/.test(s)||!s||list.length>=512)fail('CSS: '+s);
   const parts=s.match(/[.#]?[\w-]+/g);
   const rank=parts.reduce((n,v)=>n+(v.startsWith('#')?65536:v.startsWith('.')?2:1),0);
   const chain=selector.slice(0,-1);
   if(chain[0]==='>'||chain.some((v,i)=>v==='>'&&chain[i-1]==='>')||chain.length>16||chain.some(v=>v!=='>'&&!/^(?:[a-zA-Z_][\w-]*)?(?:[.#][a-zA-Z_][\w-]*)*$/.test(v)))fail('CSS: '+raw);
   list.push({parts,chain,rank:rank+chain.reduce((sum,v)=>sum+(v==='>'?0:v.startsWith('#')?65536:v.startsWith('.')?2:1),0),props});
  }
  rest=rest.slice(m[0].length).trim();
 }
 return list.sort((a,b)=>a.rank-b.rank);
}
function computed(n,sheet,parents=[]){
 function matches(node,parts){
  const classes=(node.class||'').split(/\s+/);
  return parts.every(s=>s[0]==='#'?s.slice(1)===node.id:s[0]==='.'?classes.includes(s.slice(1)):s.toLowerCase()===node.tag);
 }
 function applies(r){
  if(!matches(n,r.parts))return false;
  let cursor=parents.length-1;
  for(let i=r.chain.length-1;i>=0;i--){
   const direct=r.chain[i]==='>';
   if(direct&&--i<0)return false;
   const parts=r.chain[i].match(/[.#]?[\w-]+/g);
   while(cursor>=0&&!matches(parents[cursor],parts)){if(direct)return false;cursor--}
   if(cursor--<0)return false;
  }
  return true;
 }
 return Object.assign({},...sheet.filter(applies).map(r=>r.props),declarations(n.style||''));
}
// The host exposes a single scalar state. Give each field a separate bounded slot.
function formBuilder(events,handlers,lines){
 const initial=[],data=[],refs=[],radios=new Map();
 function field(n){
  const options=n.children.filter(child=>child.tag==='option');
  const type=n.tag==='select'?'select':n.type||'text';
  if(type==='radio'){
   if(!n.name||events.length>=64)fail('Radio requires name and available event');
   const id='field'+events.length;
   const label=clean(n['aria-label']||n.value||n.id||n.name);
   if(!label||label.length>60)fail('Radio label');
   if(!radios.has(n.name)){
    radios.set(n.name,initial.length);initial.push(' '.repeat(64));
    if(radios.size===1)data.push('fn radio_role(selected: string, option: string) -> string { if selected == option { return "primary"; } return "outline"; }');
   }
   const slot=radios.get(n.name),start=slot*64;
   if('checked' in n)initial[slot]=id.padEnd(64);
   events.push(['event',id,id,'bool',label].join('\t'));
   data.push('fn '+id+'(state: string, input: bool) -> string { if input { return store_field(state, '+start+', '+quote(id)+'); } return state; }');
   lines.push('button\t'+id+'\t');
   refs.push([lines.length-1,'radio_role(text.trim(text.slice(values, '+start+', '+(start+64)+')), '+quote(id)+')','']);
   return;
  }
  const kind=type==='checkbox'&&(n.role==='switch'||n.class?.split(/\s+/).includes('ui-switch'))?'switch':
   ({text:'input',search:'input',tel:'input',email:'input',url:'input',range:'slider',password:'password',checkbox:'checkbox',number:'number',date:'date',time:'time',color:'color',select:'select'})[type];
  if(typeof kind!=='string'||events.length>=64)fail('input · '+type);
  const id='field'+events.length;
  const label=clean(n['aria-label']||n.placeholder||n.name||n.id||type);
  if(!label||label.length>60)fail('Field label');
  const bool=['switch','checkbox'].includes(kind),int=['number','slider'].includes(kind);
  const valueType=bool?'bool':int?'int':'string';
  const choices=options.map(o=>clean(o.children.join(' ')));
  if(kind==='select'&&(!choices.length||choices.length>20||choices.length!==n.children.length||new Set(choices).size!==choices.length||choices.some(x=>!x||x.length>32)))fail('select · 1–20 unique options');
  const fallback=({date:'2000-01-01',time:'12:00',color:'#6b7461',number:'0',slider:'50'})[kind]||'';
  const v=bool?String('checked' in n):kind==='select'?choices[Math.max(0,options.findIndex(o=>'selected' in o))]:clean(n.value??fallback);
  if(Array.from(v).length>64||kind==='password'&&v||int&&(!/^\d+$/.test(v)||+v>100||n.min&&n.min!=='0'||n.max&&n.max!=='100')||
    kind==='color'&&!/^#[0-9a-f]{6}$/i.test(v)||kind==='time'&&!/^([01]\d|2[0-3]):[0-5]\d$/.test(v)||
    kind==='date'&&(!/^\d{4}-\d\d-\d\d$/.test(v)||+v.slice(0,4)<1601||!Number.isFinite(Date.parse(v))||new Date(v).toISOString().slice(0,10)!==v))fail('Invalid '+type+' value');
  events.push(['event',id,id,valueType,label].join('\t'));
  const i=initial.length*64;
  if(kind==='password'){
   handlers.push('fn '+id+'(state: string, input: string) -> string { return state; }');
   lines.push('password\t'+id);return;
  }
  initial.push(v+' '.repeat(64-Array.from(v).length));
  const rhs=int?'convert.int_string(input)':bool?'flag(input)':'text.replace(text.replace(text.replace(input, "\\n", " "), "\\r", " "), "\\t", " ")';
  data.push('fn '+id+'(state: string, input: '+valueType+') -> string { return store_field(state, '+i+', '+rhs+'); }');
  lines.push(kind+'\t'+id+'\t');
  refs.push([lines.length-1,'text.trim(text.slice(values, '+i+', '+(i+64)+'))',choices.length?'\t'+choices.join('\t'):'']);
 }
 function emit(interactive){
  let view=quote(lines.join('\n')+(interactive?'\ntext\t':''))+(interactive?' + state':'');
  if(!initial.length)return view;
  const size=initial.length*64;
  const parts=[];let chunk='';
  for(const [i,line] of lines.entries()){
   chunk+=(i?'\n':'')+line;
   const ref=refs.find(([index])=>index===i);
   if(ref){parts.push(quote(chunk),ref[1]);chunk=ref[2]}
  }
  if(handlers.length){
   for(let i=0;i<handlers.length;i++)if(handlers[i].includes('if input'))handlers[i]=handlers[i].replace('if input { return ','if input { return text.slice(fields(state), 0, '+size+') + ');
   chunk+='\ncaption\t';
  }
  if(chunk)parts.push(quote(chunk));
  if(handlers.length)parts.push('text.slice(values, '+size+', text.len(values))');
  handlers.push('fn fields(state: string) -> string { if state == "Ready" { return '+quote(initial.join('')+'Ready')+'; } return state; }',
   'fn flag(input: bool) -> string { if input { return "true"; } return "false"; }',
   'fn store_field(state: string, start: int, value: string) -> string {\n    let values = fields(state);\n    if text.len(value) > 64 { return state; }\n    return text.slice(values, 0, start) + value + text.repeat(" ", 64 - text.len(value)) + text.slice(values, start + 64, text.len(values));\n}',...data);
  return parts.join(' +\n        ');
 }
 return {field,emit,usesSlots:()=>initial.length>0};
}

// Translate a token stream. User input is never installed as a script.
function scriptTokens(source){
 const tokens=[],lex=/\s+|\/\/[^\n]*|\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|[A-Za-z_]\w*|\d+(?:\.\d+)?|===|!==|==|!=|<=|>=|&&|\|\||=>|\+\+|--|[+*/%-]=|[-+*/%<>=!(){};,.\[\]]/gy;
 for(let i=0;i<source.length;){
  lex.lastIndex=i;
  const word=lex.exec(source)?.[0];
  if(!word||tokens.length>16000)fail('JavaScript · '+i);
  i+=word.length;
  if(/^(?:\s|\/\/|\/\*)/.test(word))continue;
  if(word.startsWith("'")){
   const body=word.slice(1,-1).replace(/\\.|"/g,t=>t==="\\'"?"'":t==='"'?'\\"':t);
   tokens.push(quote(JSON.parse('"'+body+'"')));
  }else tokens.push(word);
 }
 return tokens;
}
// Translate a closed subset. Never evaluate user JavaScript or copy raw identifiers
// into a qualified host call. The INFINITE type checker checks the emitted body.
function consoleScript(tokens){
 let i=0;
 let expanded=0;
 const names=new Set(),defs=[],ident=/^[a-zA-Z_]\w*$/;
 const peek=()=>tokens[i],eat=t=>peek()===t&&Boolean(++i);
 function need(t){if(!eat(t))fail('JavaScript · expected '+t+' at token '+(i+1))}
 function name(){
  const n=tokens[i++];
  if(!n||!ident.test(n)||['main','print','fn','use','return','while','if','else','true','false','let','mut','console','Math','function','var','const','for'].includes(n))fail('JavaScript · identifier '+n);
  return n;
 }
 function exp(scope,depth=0){
  if(depth>48)fail('JavaScript · expression depth');
  const words=[];
  while(i<tokens.length&&![';',',',')','}',']'].includes(peek())){
   const t=tokens[i++];
   if(t==='('){
    words.push('('+exp(scope,depth+1)+')');need(')');
   }else if(t==='Math'||names.has(t)){
    let call=t;
    if(t==='Math'){
     need('.');const op=name();
     if(!['abs','max','min','pow'].includes(op))fail('JavaScript · Math.'+op);
     call='int.'+op;
    }
    need('(');const args=[];
    if(peek()!==')')do{args.push(exp(scope,depth+1))}while(eat(','));
    need(')');
    if(call==='int.max'||call==='int.min'){
     if(!args.length||args.length>32)fail('JavaScript · expected 1–32 numbers');
     words.push(args.reduce((a,b)=>call+'('+a+', '+b+')'));
    }else words.push(call+'('+args.join(', ')+')');
   }else if(t.startsWith('"'))words.push(quote(JSON.parse(t)));
   else if(t==='==='||t==='!==')words.push(t.slice(0,2));
   else if(scope.has(t)||['true','false'].includes(t)||/^\d/.test(t)||/^(?:[-+*/%<>!]|==|!=|<=|>=|&&|\|\|)$/.test(t))words.push(t);
   else fail('JavaScript · unsupported expression '+t);
   if(t.startsWith('"')||scope.has(t)||t==='('||names.has(t)){
    const methods={trim:['trim',0],toUpperCase:['upper',0],toLowerCase:['lower',0],includes:['contains',1],startsWith:['starts_with',1],endsWith:['ends_with',1],repeat:['repeat',1],replaceAll:['replace',2]};
    let chain=0;
    while(eat('.')){
     if(++chain>32)fail('JavaScript · method depth');
     const method=name(),receiver=words.pop();
     if(method==='length'){words.push('text.len('+receiver+')');continue}
     if(!Object.hasOwn(methods,method))fail('JavaScript · unsupported method '+method);
     const [fn,count]=methods[method],args=[receiver];need('(');
     for(let k=0;k<count;k++){if(k)need(',');args.push(exp(scope,depth+1))}
     need(')');words.push('text.'+fn+'('+args.join(', ')+')');
    }
   }
  }
  if(!words.length)fail('JavaScript · missing expression');
  return words.join(' ');
 }
 function assignment(scope){
  if(['let','var','const'].includes(peek())){
   const mutable=tokens[i++]!=='const',id=name();need('=');
   if(scope.has(id)||names.has(id))fail('JavaScript · duplicate '+id);
   const value=exp(scope);scope.set(id,mutable);
   return (mutable?'let mut ':'let ')+id+' = '+value+';';
  }
  const prefix=['++','--'].includes(peek())?tokens[i++]:null;
  const id=name(),op=prefix||tokens[i++];
  if(!scope.get(id))fail('JavaScript · expected mutable '+id);
  if(op==='++'||op==='--')return id+' = '+id+' '+op[0]+' 1;';
  if(!['=','+=','-=','*=','/=','%='].includes(op))fail('JavaScript · assignment');
  const value=exp(scope);
  return id+' = '+(op==='='?value:id+' '+op[0]+' ('+value+')')+';';
 }
 function block(scope,depth,func){
  need('{');const body=statements(new Map(scope),depth+1,func);need('}');return body;
 }
 function statements(scope,depth,func){
  if(depth>32)fail('JavaScript · block depth');
  const out=[];
  while(i<tokens.length&&peek()!=='}'){
   if(eat(';'))continue;
   const arrow=peek()==='const'&&tokens[i+2]==='='&&(
    tokens[i+4]==='=>'||tokens[i+3]==='('&&tokens[tokens.indexOf(')',i+4)+1]==='=>');
   if(arrow||eat('function')){
    if(arrow)i++;
    if(depth)fail('JavaScript · nested function');
    const id=name(),params=new Map();
    if(names.has(id)||scope.has(id))fail('JavaScript · duplicate '+id);
    names.add(id);
    if(arrow)need('=');
    const parens=eat('(');
    if(!parens&&!arrow)fail('Expected (');
    if(peek()!==')')do{
     const p=name();if(params.has(p)||names.has(p))fail('JavaScript · parameter '+p);
     params.set(p,false);
    }while(eat(','));
    if(parens)need(')');
    if(arrow)need('=>');
    const body=arrow&&peek()!=='{'?'return '+exp(params)+';':block(params,depth,true);
    defs.push('fn '+id+'('+[...params.keys()].map(k=>k+': int').join(', ')+') -> int {\n'+body+'\n}');
    continue;
   }
   if(eat('for')){
    need('(');
    if(['const','let'].includes(peek())&&tokens[i+2]==='of'){
     const mutable=tokens[i++]==='let',id=name();
     if(names.has(id)||scope.has(id))fail('JavaScript · duplicate '+id);
     need('of');need('[');
     // Only literal elements can be expanded without changing evaluation order.
     const items=[];
     while(peek()!==']'){
      const minus=eat('-'),value=tokens[i++];
      if(!value||items.length>=64||(!/^\d+$/.test(value)&&(minus||!/^("|true$|false$)/.test(value))))fail('JavaScript · expected up to 64 literal values');
      items.push((minus?'-':'')+(value.startsWith('"')?quote(JSON.parse(value)):value));
      if(!eat(','))break;
     }
     need(']');need(')');
     const local=new Map(scope);local.set(id,mutable);
     const body=block(local,depth,func);
     for(const value of items){
      expanded+=body.length+id.length+value.length+32;
      if(expanded>128000)fail('JavaScript · loop expansion limit');
      out.push('if true {\nlet '+(mutable?'mut ':'')+id+' = '+value+';\n'+body+'\n}');
     }
     continue;
    }
    if(!['let','var'].includes(peek()))fail('JavaScript · for requires let counter');
    const local=new Map(scope),init=assignment(local);need(';');
    const test=exp(local);need(';');const step=assignment(local);need(')');
    const body=block(local,depth,func);
    // A one-shot branch gives the induction variable its own lexical scope.
    out.push('if true {\n'+init+'\nwhile '+test+' {\n'+body+'\n'+step+'\n}\n}');continue;
   }
   if(['if','while'].includes(peek())){
    function branch(level){
    if(level>32)fail('JavaScript · branch depth');
    const kind=tokens[i++];need('(');const cond=exp(scope);need(')');
    let line=kind+' '+cond+' {\n'+block(scope,level,func)+'\n}';
    if(kind==='if'&&eat('else'))line+=' else {\n'+(peek()==='if'?branch(level+1):block(scope,level,func))+'\n}';
    return line;
    }
    out.push(branch(depth));continue;
   }
   if(eat('console')){
    need('.');need('log');need('(');out.push('print('+exp(scope)+');');need(')');
   }else if(func&&eat('return'))out.push('return '+exp(scope)+';');
   else out.push(assignment(scope));
   if(i<tokens.length&&peek()!=='}')need(';');
  }
  return out.join('\n');
 }
 const main=statements(new Map(),0,false);
 if(i!==tokens.length)fail('JavaScript · extra closing brace');
 let indent=0;
 const source=[...defs,'fn main() {\n'+main+'\n}\n'].join('\n\n').split('\n').map(line=>{
  if(line.startsWith('}'))indent--;
  const result=line?'    '.repeat(indent)+line:'';
  if(line.endsWith('{'))indent++;
  return result;
 }).join('\n');
 return {source,script:true};
}
function counterScript(tokens){
 let i=0;
 const take=t=>{if(tokens[i++]!==t)fail('Expected '+t)};
 const refs=new Map();
 const element=(definition=false)=>{
  if(!definition&&refs.has(tokens[i])){const id=refs.get(tokens[i++]);take('.');return id}
  take('document');take('.');
  const query=tokens[i]==='querySelector';take(query?'querySelector':'getElementById');take('(');
  let id=JSON.parse(tokens[i++]);
  if(query){if(typeof id!=='string'||!id.startsWith('#'))fail('Expected #id');id=id.slice(1)}take(')');if(!definition)take('.');
  if(typeof id!=='string'||!id)fail('Expected id');
  return id;
 };
 const semi=()=>{if(tokens[i]===';')i++};
 function ref(){
  take('const');const key=tokens[i++];
  if(!/^[A-Za-z_]\w*$/.test(key)||refs.has(key)||key==='document')fail('Expected unique DOM alias');
  take('=');refs.set(key,element(true));semi();
 }
 while(tokens[i]==='const')ref();
 if(!['let','var'].includes(tokens[i++]))fail('Expected let or var');const name=tokens[i++];take('=');const initial=(tokens[i]==='-'?(i++,'-'):'')+tokens[i++];semi();
 if(!/^[a-zA-Z_]\w*$/.test(name)||refs.has(name)||!/^-?\d{1,9}$/.test(initial))fail('Expected integer counter');
 const actions=new Map();let output;
 while(i<tokens.length){
  if(tokens[i]==='const'){ref();if(refs.has(name))fail('Duplicate counter alias');continue}
  const button=element();
  const direct=tokens[i]==='onclick';
  if(direct){take('onclick');take('=')}
  else for(const t of ['addEventListener','(','"click"',','])take(t);
  const classic=tokens[i]==='function';if(classic)i++;
  take('(');take(')');if(!classic)take('=>');take('{');
  const prefix=['++','--'].includes(tokens[i])?tokens[i++]:null;
  take(name);
  let op=prefix||tokens[i++];
  if(op==='='&&tokens[i]===name&&['+','-','*'].includes(tokens[i+1])){i++;op=tokens[i++]+'='}
  if(!['++','--','+=','-=','*=','='].includes(op)||actions.has(button))fail('Expected counter update');
  const amount=['++','--'].includes(op)?'1':tokens[i++];
  if(!/^\d{1,9}$/.test(amount))fail('Expected integer');
  const rhs=op==='='?amount:'state '+op[0]+' '+amount;
  semi();const id=element();
  if(output&&output!==id)fail('Expected one output');
  output=id;take(tokens[i]==='innerText'?'innerText':'textContent');take('=');take(name);semi();take('}');if(!direct)take(')');semi();
  actions.set(button,rhs);
 }
 return {actions,output,initial};
}
export function convert(html,css='',target='infinite',script=''){
 if(script.length>65536)fail('JavaScript · 64 KiB');
 const tokens=scriptTokens(script);
 if(tokens.length&&!html.trim()){
  if(css.trim())fail('CSS requires HTML');
  return consoleScript(tokens);
 }
 if(tokens.length&&target!=='infinite')fail('Use .infinite for UI events');
 const counter=tokens.length?counterScript(tokens):null;
 const styles=new Map();
 function uniform(k,v){
  if(styles.has(k)&&styles.get(k)!==v)fail('Native theme · conflicting '+k);
  styles.set(k,v);
 }

 if(new TextEncoder().encode(html+css).length>131072||/[\x00-\x08\x0b\x0c\x0e-\x1f]/.test(html+css))fail('Input: 128 KiB / control characters');
 const root=parse(html,target==='infinite'),sheet=rules(css);
 if(target==='infy'){
  const doc='<style>\n'+css+'\n</style>\n'+html;
  if(/</.test(css))fail('CSS: <');
  return {source:'fn main() {\n'+doc.split(/\r?\n/).map(s=>'    print('+quote(s)+');').join('\n')+'\n}\n',json:JSON.stringify({html,css},null,2)};
 }
 if(target!=='infinite')fail('Target');
 const events=[],handlers=[],lines=['INFINITE-UI 1'];
 let theme='dark',nodes=0,width=720;
 const form=formBuilder(events,handlers,lines);
 const labels=new Map(),fields=new Map();
 function associate(n){
  if(typeof n==='string')return;
  if(n.tag==='label'&&n.for&&n.children.every(c=>typeof c==='string'))labels.set(n.for,n.children.join(' '));
  if(n.id&&['textarea','input','select'].includes(n.tag))fields.set(n.id,n);
  n.children.forEach(associate);
 }
 associate(root);
 for(const [id,name] of labels){
  if(!fields.has(id))fail('label · '+id);
  fields.get(id)['aria-label']??=name;
 }
 function visit(n,depth,parents=[]){
  if(typeof n==='string')n={tag:'span',children:[n]};
  const {tag,children}=n,classes=(n.class||'').split(/\s+/);
  const style=computed(n,sheet,parents);
  if(style.display==='none')return;
  if(++nodes>256)fail('Max 256 nodes');
  if(tag==='svg'){lines.push('widget\t'+drawing(n));return}
  if(tag==='math'){
   const text=clean(formula(n));
   if(!text||new TextEncoder().encode(text).length>2048)fail('MathML length');
   // Stack a leading equation's final fraction. Deeper expressions keep
   // explicit grouping in linear notation, including on narrow layouts.
   let terms=children;
   while(terms.length===1&&terms[0].tag==='mrow')terms=terms[0].children;
   const fraction=terms.at(-1);
   if(fraction?.tag==='mfrac'&&depth<=5){
    const prefix=clean(terms.slice(0,-1).map(formula).join(''));
    const [top,bottom]=fraction.children.map(v=>clean(formula(v)));
    if(!top||!bottom)fail('MathML fraction');
    if(prefix)lines.push('row','text\t'+prefix);
    const width=Math.min(40,Math.max([...top].length,[...bottom].length));
    const centered=v=>'code\t'+' '.repeat(Math.max(0,Math.floor((width-[...v].length)/2)))+v;
    lines.push('column',centered(top),'divider',centered(bottom),'end');
    if(prefix)lines.push('end');
   }else lines.push('code\t'+text);
   return;
  }
  if(['iframe','object','embed'].includes(tag)){
   if(depth>=11)fail('Embed depth');
   let content=children;
   const src=n.src??n.data;
   if(src!=null){
    if(!/^data:(?:image\/svg\+xml|text\/html),/i.test(src))fail('Local embed · srcdoc / data');
    content=parse(decodeURIComponent(src.slice(src.indexOf(',')+1)),true).children;
   }else if(n.srcdoc!=null)content=parse(n.srcdoc,true).children;
   if(!content.length)fail('Empty embed');
   lines.push('panel');
   for(const child of content)visit(child,depth+1,[]);
   lines.push('end');return;
  }
  if(['audio','video'].includes(tag)){lines.push('widget\tmedia');return}
  if(tag==='textarea'){form.field({...n,type:'text',value:children.join(' ')});return}
  const group=['dialog','fieldset','address','details','dl','tfoot','aside','figure','div','main','section','article','header','footer','nav','ul','ol','table','thead','tbody','tr','form'].includes(tag);
  for(const k of Object.keys(style)){
   if(k==='width'&&depth===0&&group)width=style.width;
   else if(k==='color-scheme'&&depth===0)theme=style[k];
   else if(group&&depth===0&&['height','font-size','border-radius','background','color','padding','accent-color','border-color','gap'].includes(k)){
    if(k==='height'&&style[k]<100)fail('height · 100–2400');
    if(k==='gap'&&style[k]>48)fail('gap · 0–48');
    styles.set(({'border-radius':'radius',color:'foreground','border-color':'border','accent-color':'accent'})[k]||k,style[k]);
   }
   else if(group&&(k==='gap'||k==='display'||k==='flex-direction'&&['flex','inline-flex'].includes(style.display)))continue;
   else if(['button','input','select'].includes(tag)&&k==='height'){
    if(style[k]>128)fail('control-height · 32–128');
    uniform('control-height',style[k]);
   }
   else if(/^h[1-6]$/.test(tag)&&k==='font-size'){
    if(style[k]<12)fail('heading-size · 12–48');
    uniform('heading-size',style[k]);
   }
   else if(tag==='button'&&k==='background'&&!['#111210','#eeefe9','#191b18','#22241f'].includes(style[k]))uniform('accent',style[k]);
   else if(tag==='button'&&k==='color'&&style[k]!=='#ff9ba8')uniform('on-accent',style[k]);
   else if(tag==='button'&&['color','background'].includes(k))continue;
   else if(!group&&k==='font-weight'&&['p','span'].includes(tag))continue;
   else fail(tag+' / '+k);
  }
  if(group){
   if(depth>=11)fail('Native group depth > 11');
   const kind=tag==='tr'||classes.includes('ui-row')?'row':['ul','ol'].includes(tag)?'list':tag==='table'?'card':style.display==='grid'?'grid':style.display==='inline-flex'?(style['flex-direction']==='column'?'column':'inline'):style.display==='flex'?(style['flex-direction']||'row'):['dialog','fieldset','article','details'].includes(tag)||classes.includes('ui-card')?'card':tag==='nav'?'navigation':'column';
   lines.push(kind);
   const start=lines.length;
   for(const child of children){
    const before=lines.length;
    visit(child,depth+1,[...parents,n]);
    if(before!==start&&before!==lines.length&&depth>0&&style.gap>17&&['column','list','card'].includes(kind)){
     lines.splice(before,0,...Array(Math.min(4,Math.round((style.gap-10)/26)||1)).fill('spacer'));
    }
   }
   if(lines.length===start)fail('Empty '+tag);
   lines.push('end');return;
  }
  if(tag==='label'&&n.for&&children.every(x=>typeof x==='string')){
   if(!labels.has(n.for))fail('label · for');
   return;
  }
  if(tag==='label'){
   const controls=children.filter(x=>x.tag==='input'||x.tag==='select');
   if(controls.length!==1||children.some(x=>typeof x!=='string'&&x!==controls[0]))fail('label · input / select');
   const control=controls[0],name=children.filter(x=>typeof x==='string').join(' ');
   visit({...control,'aria-label':name||control['aria-label']},depth);return;
  }
  if(tag==='input'&&n.type==='file'){
   if(n['aria-label'])lines.push('caption\t'+clean(n['aria-label']));
   lines.push('widget\tfile');return;
  }
  if(tag==='time'&&!children.length){lines.push('widget\tclock');return}
  if(tag==='ruby'){
   const base=children.filter(x=>typeof x==='string').join(''),rt=children.filter(x=>x.tag==='rt');
   if(depth>=11||!base||!rt.length||children.some(x=>typeof x!=='string'&&(!['rt','rp'].includes(x.tag)||x.children.some(y=>typeof y!=='string'))))fail('ruby · rt');
   lines.push('column','caption\t'+rt.map(x=>x.children.join('')).join(' '),'heading\t'+base,'end');return;
  }
  if(tag==='rt'||tag==='rp')fail('ruby · rt');
  if(tag==='br'){lines.push('spacer');return}
  if(['input','select'].includes(tag)){form.field(n);return}
  if(tag==='option')fail('option / select');
  if(children.some(c=>typeof c!=='string')){
   if(!['p','span','blockquote','li'].includes(tag))fail('Nested '+tag);
   for(const child of children)visit(child,depth,[...parents,n]);
   return;
  }
  const label=children.join(' ');
  if(tag==='hr'){lines.push('divider');return}
  if(tag==='meter'||tag==='progress'){
   const value=Number(n.value),max=Number(n.max??1);
   if(!Number.isFinite(value)||!Number.isFinite(max)||max<=0||value<0||value>max)fail('progress');
   lines.push('progress\t'+Math.round(100*(value/max)));return;
  }
  if(!(counter&&n.id&&n.id===counter.output)&&!label||new TextEncoder().encode(label).length>2048)fail(tag+' (1–2048 bytes)');
  if(tag==='button'){
   if(events.length>=64||label.length>60)fail('button (64 / 60)');
   const id='action'+events.length;
   const role=style.color==='#ff9ba8'?'danger':({'#111210':'outline','#eeefe9':'primary','#191b18':'secondary','#22241f':'chip'}[style.background]||['secondary','outline','ghost','danger','chip'].find(v=>classes.includes('ui-'+v))||'primary');
   events.push(['event',id,id,'bool',label].join('\t'));
   if(counter){
    const op=counter.actions.get(n.id);if(!op)fail('Missing click listener');
    counter.actions.delete(n.id);
    handlers.push('fn '+id+'(state: int, input: bool) -> int { if input { return '+op+'; } return state; }');
   }else if(n.type==='reset')handlers.push('fn '+id+'(state: string, input: bool) -> string { return "Ready"; }');
   else handlers.push('fn '+id+'(state: string, input: bool) -> string { if input { return '+quote(label)+'; } return state; }');
   lines.push('button\t'+id+'\t'+role);
  }else{
   const kind=tag==='li'?'list-item':tag==='pre'?'code':['legend','summary','dt','th'].includes(tag)?'heading':/^h\d$/.test(tag)||['strong','b'].includes(tag)||['bold','700'].includes(style['font-weight'])?'heading':['small','figcaption'].includes(tag)?'caption':['code','kbd','samp'].includes(tag)?'code':['output','blockquote','mark'].includes(tag)?'callout':classes.includes('ui-badge')?'badge':'text';
   if(counter&&n.id&&n.id===counter.output){
    if(counter.index)fail('Duplicate output');counter.index=lines.length;
    lines.push(kind+'\t');
   }else lines.push(kind+'\t'+label);
  }
 }
 root.children.forEach(n=>visit(n,0));
 if(lines.filter(x=>x!=='end').length-1+Number(handlers.some(h=>h.includes('if input')))>256)fail('Max 256 nodes');
 if(!nodes)fail('Empty UI');
 const interactive=handlers.some(h=>h.includes('if input'));
 if(!events.length){
  events.push('event\trefresh\trefresh\tbool\tRefresh');
  handlers.push('fn refresh(state: string, input: bool) -> string { return state; }');
 }
 if(new TextEncoder().encode(lines.join('\n')).length>60000)fail('Native tree · 60 KiB');
 let view=form.emit(interactive);
 if(counter){
  if(!counter.index||counter.actions.size||form.usesSlots()||events.length!==handlers.length||lines.some(x=>x.startsWith('password\t')))fail('Expected button and counter output');
  view=quote(lines.slice(0,counter.index+1).join('\n'))+' + convert.int_string(state)'+(counter.index+1<lines.length?' + '+quote('\n'+lines.slice(counter.index+1).join('\n')):'');
 }
 const prefix=form.usesSlots()?'let values = fields(state);\n    ':'';
 return {source:['fn view(state: '+(counter?'int':'string')+') -> string { '+prefix+'return '+view+'; }',...handlers,'fn main() {}',''].join('\n'),
 config:['INFINITE-NATIVE 1',counter?'state\tint\t'+counter.initial:'state\tstring\tReady','view\tview',...events,'title\tINFINITE','width\t'+width,'theme\t'+theme,...Array.from(styles,([k,v])=>k+'\t'+v),''].join('\n')};
}
