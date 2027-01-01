// Small, deterministic fragment grammar shared by the portal and CLI tests.
// Never create DOM elements from input, resolve URLs or evaluate user code.
const quote=JSON.stringify;
const fail=message=>{throw Error(message)};
const clean=s=>s.replace(/\s+/gu,' ').trim();
const decode=s=>s.replace(/&(lt|gt|amp|quot|apos|nbsp|#39);/g,(_,id)=>({lt:'<',gt:'>',amp:'&',quot:'"',apos:"'",nbsp:' ','#39':"'"}[id]));
const tags='div main section article header footer nav h1 h2 h3 h4 h5 h6 form input select option ul ol li table thead tbody tr th td pre p span small strong code button hr progress label br time ruby rt rp aside figure figcaption blockquote em b mark kbd samp'.split(' ');
function parse(html){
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

  if(!tags.includes(tag)||++count>90||stack.length>8)fail('HTML: '+tag+' (max 90 / depth 8)');
  const node={tag,children:[]};
  let rest=['hr','br','input'].includes(tag)?attrs.replace(/\/\s*$/,''):attrs;
  while(rest.trim()){
   const flag=/^\s+(checked|selected)(?=\s|$)/.exec(rest);
   if(flag){node[flag[1]]='';rest=rest.slice(flag[0].length);continue}
   const attr=/^\s+(id|class|style|value|max|min|name|role|aria-label|placeholder|type|checked|selected)\s*=\s*(?:"([^"]*)"|'([^']*)')/.exec(rest);
   if(!attr||Object.hasOwn(node,attr[1]))fail('Attribute: '+rest);
   node[attr[1]]=decode(attr[2]??attr[3]);rest=rest.slice(attr[0].length);
  }
  parent.children.push(node);
  if(!['hr','br','input'].includes(tag))stack.push(node);
 }
 if(stack.length!==1)fail('</'+stack.at(-1).tag+'>');
 return root;
}
function declarations(source){
 const result={};
 for(const part of source.split(';')){
  if(!part.trim())continue;
  const m=/^\s*([a-z-]+)\s*:\s*([a-z0-9#-]+)\s*$/i.exec(part);
  const options={display:['block','flex','grid','none'],'flex-direction':['row','column'],'font-weight':['normal','bold','700'],'color-scheme':['dark','light'],background:['#111210','#eeefe9','#191b18','#22241f'],color:['#ff9ba8']};
  if(m&&m[1]==='width'&&/^\d{3,4}px$/.test(m[2])){
   const px=parseInt(m[2],10);if(px<360||px>1200)fail('width · 360–1200px');
   result.width=px;continue;
  }
  if(m&&m[1]==='background-color')m[1]='background';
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
   const s=raw.trim();
   if(!/^(?:[a-zA-Z_][\w-]*)?(?:[.#][a-zA-Z_][\w-]*)*$/.test(s)||!s||list.length>=128)fail('CSS: '+s);
   const parts=s.match(/[.#]?[\w-]+/g);
   const rank=parts.reduce((n,v)=>n+(v.startsWith('#')?65536:v.startsWith('.')?2:1),0);
   list.push({parts,rank,props});
  }
  rest=rest.slice(m[0].length).trim();
 }
 return list.sort((a,b)=>a.rank-b.rank);
}
function computed(n,sheet){
 const classes=(n.class||'').split(/\s+/);
 const match=s=>s[0]==='#'?s.slice(1)===n.id:s[0]==='.'?classes.includes(s.slice(1)):s.toLowerCase()===n.tag;
 return Object.assign({},...sheet.filter(r=>r.parts.every(match)).map(r=>r.props),declarations(n.style||''));
}
// The host exposes a single scalar state. Give each field a separate bounded slot.
function formBuilder(events,handlers,lines){
 const initial=[],data=[],refs=[];
 function field(n){
  const options=n.children.filter(child=>child.tag==='option');
  const type=n.tag==='select'?'select':n.type||'text';
  const kind=type==='checkbox'&&(n.role==='switch'||n.class?.split(/\s+/).includes('ui-switch'))?'switch':
   ({text:'input',search:'input',tel:'input',email:'input',url:'input',range:'slider',password:'password',checkbox:'checkbox',number:'number',date:'date',time:'time',color:'color',select:'select'})[type];
  if(typeof kind!=='string'||events.length>=32)fail('input · '+type);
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

export function convert(html,css='',target='infinite'){
 if(new TextEncoder().encode(html+css).length>32768||/[\x00-\x08\x0b\x0c\x0e-\x1f]/.test(html+css))fail('Input: 32 KiB / control characters');
 const root=parse(html),sheet=rules(css);
 if(target==='infy'){
  const doc='<style>\n'+css+'\n</style>\n'+html;
  if(/</.test(css))fail('CSS: <');
  return {source:'fn main() {\n'+doc.split(/\r?\n/).map(s=>'    print('+quote(s)+');').join('\n')+'\n}\n',json:JSON.stringify({html,css},null,2)};
 }
 if(target!=='infinite')fail('Target');
 const events=[],handlers=[],lines=['INFINITE-UI 1'];
 let theme='dark',nodes=0,width=720;
 const form=formBuilder(events,handlers,lines);
 function visit(n,depth){
  if(typeof n==='string')n={tag:'span',children:[n]};
  const {tag,children}=n,classes=(n.class||'').split(/\s+/);
  const style=computed(n,sheet);
  if(style.display==='none')return;
  if(++nodes>120)fail('Max 120 nodes');
  const group=['aside','figure','div','main','section','article','header','footer','nav','ul','ol','table','thead','tbody','tr','form'].includes(tag);
  for(const k of Object.keys(style)){
   if(k==='width'&&depth===0&&group)width=style.width;
   else if(k==='color-scheme'&&depth===0)theme=style[k];
   else if(group&&(k==='display'||k==='flex-direction'&&style.display==='flex'))continue;
   else if(tag==='button'&&['color','background'].includes(k))continue;
   else if(!group&&k==='font-weight'&&['p','span'].includes(tag))continue;
   else fail(tag+' / '+k);
  }
  if(group){
   if(depth>=7)fail('Native group depth > 7');
   const kind=tag==='tr'||classes.includes('ui-row')?'row':['ul','ol'].includes(tag)?'list':tag==='table'?'card':style.display==='grid'?'grid':style.display==='flex'?(style['flex-direction']||'row'):tag==='article'||classes.includes('ui-card')?'card':tag==='nav'?'navigation':'column';
   lines.push(kind);
   const start=lines.length;
   children.forEach(child=>visit(child,depth+1));
   if(lines.length===start)fail('Empty '+tag);
   lines.push('end');return;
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
   if(depth>=7||!base||!rt.length||children.some(x=>typeof x!=='string'&&(!['rt','rp'].includes(x.tag)||x.children.some(y=>typeof y!=='string'))))fail('ruby · rt');
   lines.push('column','caption\t'+rt.map(x=>x.children.join('')).join(' '),'heading\t'+base,'end');return;
  }
  if(tag==='rt'||tag==='rp')fail('ruby · rt');
  if(tag==='br'){lines.push('spacer');return}
  if(['input','select'].includes(tag)){form.field(n);return}
  if(tag==='option')fail('option / select');
  if(children.some(c=>typeof c!=='string')){
   if(!['p','span','blockquote','li'].includes(tag))fail('Nested '+tag);
   for(const child of children)visit(child,depth);
   return;
  }
  const label=children.join(' ');
  if(tag==='hr'){lines.push('divider');return}
  if(tag==='progress'){
   const value=Number(n.value),max=Number(n.max??1);
   if(!Number.isFinite(value)||!Number.isFinite(max)||max<=0||value<0||value>max)fail('progress');
   lines.push('progress\t'+Math.round(100*(value/max)));return;
  }
  if(!label||label.length>120)fail(tag+' (1–120)');
  if(tag==='button'){
   if(events.length>=32||label.length>60)fail('button (32 / 60)');
   const id='action'+events.length;
   const role=style.color==='#ff9ba8'?'danger':({'#111210':'outline','#eeefe9':'primary','#191b18':'secondary','#22241f':'chip'}[style.background]||['secondary','outline','ghost','danger','chip'].find(v=>classes.includes('ui-'+v))||'primary');
   events.push(['event',id,id,'bool',label].join('\t'));
   handlers.push('fn '+id+'(state: string, input: bool) -> string { if input { return '+quote(label)+'; } return state; }');
   lines.push('button\t'+id+'\t'+role);
  }else{
   const kind=tag==='li'?'list-item':tag==='pre'?'code':tag==='th'?'heading':/^h\d$/.test(tag)||['strong','b'].includes(tag)||['bold','700'].includes(style['font-weight'])?'heading':['small','figcaption'].includes(tag)?'caption':['code','kbd','samp'].includes(tag)?'code':['blockquote','mark'].includes(tag)?'callout':classes.includes('ui-badge')?'badge':'text';
   lines.push(kind+'\t'+label);
  }
 }
 root.children.forEach(n=>visit(n,0));
 if(!nodes)fail('Empty UI');
 const interactive=handlers.some(h=>h.includes('if input'));
 if(!events.length){
  events.push('event\trefresh\trefresh\tbool\tRefresh');
  handlers.push('fn refresh(state: string, input: bool) -> string { return state; }');
 }
 const view=form.emit(interactive);
 const prefix=form.usesSlots()?'let values = fields(state);\n    ':'';
 return {source:['fn view(state: string) -> string { '+prefix+'return '+view+'; }',...handlers,'fn main() {}',''].join('\n'),
 config:['INFINITE-NATIVE 1','state\tstring\tReady','view\tview',...events,'title\tINFINITE','width\t'+width,'theme\t'+theme,''].join('\n')};
}
