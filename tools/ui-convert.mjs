// Small, deterministic fragment grammar shared by the portal and CLI tests.
// Never create DOM elements from input, resolve URLs or evaluate user code.
const quote=JSON.stringify;
const fail=message=>{throw Error(message)};
const clean=s=>s.replace(/\s+/gu,' ').trim();
const decode=s=>s.replace(/&(lt|gt|amp|quot|apos|nbsp|#39);/g,(_,id)=>({lt:'<',gt:'>',amp:'&',quot:'"',apos:"'",nbsp:' ','#39':"'"}[id]));
const tags='div main section article header footer nav h1 h2 h3 p span small strong code button hr progress'.split(' ');
function parse(html){
 const root={tag:'root',children:[]}, stack=[root];
 let count=0;
 for(const token of html.match(/<[^<>]*>|[^<]+|</g)||[]){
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
  let rest=tag==='hr'?attrs.replace(/\/\s*$/,''):attrs;
  while(rest.trim()){
   const attr=/^\s+(id|class|style|value|max)\s*=\s*(?:"([^"]*)"|'([^']*)')/.exec(rest);
   if(!attr||Object.hasOwn(node,attr[1]))fail('Attribute: '+rest);
   node[attr[1]]=decode(attr[2]??attr[3]);rest=rest.slice(attr[0].length);
  }
  parent.children.push(node);
  if(tag!=='hr')stack.push(node);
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
  if(!m||!options[m[1]]?.includes(m[2].toLowerCase()))fail('CSS: '+part);
  result[m[1]]=m[2].toLowerCase();
 }
 return result;
}
function rules(css){
 const list=[];
 let rest=css.replace(/\/\*[\s\S]*?\*\//g,'').trim();
 while(rest){
  const m=/^([.#]?[a-zA-Z_][\w-]*)\s*\{([^{}]*)\}/.exec(rest);
  if(!m||list.length>=128)fail('CSS: '+rest.slice(0,64));
  const s=m[1],rank=s.startsWith('#')?2:s.startsWith('.')?1:0;
  list.push({s,rank,props:declarations(m[2])});rest=rest.slice(m[0].length).trim();
 }
 return list.sort((a,b)=>a.rank-b.rank);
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
 let theme='dark',nodes=0;
 function visit(n,depth){
  if(typeof n==='string')n={tag:'span',children:[n]};
  const {tag,children}=n,classes=(n.class||'').split(/\s+/);
  const style=Object.assign({},...sheet.filter(({s})=>s===tag||s==='#'+(n.id||'')||s.startsWith('.')&&classes.includes(s.slice(1))).map(r=>r.props),declarations(n.style||''));
  if(style.display==='none')return;
  if(++nodes>120)fail('Max 120 nodes');
  const group=['div','main','section','article','header','footer','nav'].includes(tag);
  for(const k of Object.keys(style)){
   if(k==='color-scheme'&&depth===0)theme=style[k];
   else if(group&&(k==='display'||k==='flex-direction'&&style.display==='flex'))continue;
   else if(tag==='button'&&['color','background'].includes(k))continue;
   else if(!group&&k==='font-weight'&&['p','span'].includes(tag))continue;
   else fail(tag+' / '+k);
  }
  if(group){
   if(depth>=7)fail('Native group depth > 7');
   const kind=style.display==='grid'?'grid':style.display==='flex'?(style['flex-direction']||'row'):tag==='article'||classes.includes('ui-card')?'card':tag==='nav'?'navigation':'column';
   lines.push(kind);
   const start=lines.length;
   children.forEach(child=>visit(child,depth+1));
   if(lines.length===start)fail('Empty '+tag);
   lines.push('end');return;
  }
  if(children.some(c=>typeof c!=='string'))fail('Nested '+tag);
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
   const kind=/^h\d$/.test(tag)||tag==='strong'||['bold','700'].includes(style['font-weight'])?'heading':tag==='small'?'caption':tag==='code'?'code':classes.includes('ui-badge')?'badge':'text';
   lines.push(kind+'\t'+label);
  }
 }
 root.children.forEach(n=>visit(n,0));
 if(!nodes)fail('Empty UI');
 const interactive=events.length>0;
 if(!interactive){
  events.push('event\trefresh\trefresh\tbool\tRefresh');
  handlers.push('fn refresh(state: string, input: bool) -> string { return state; }');
 }
 const view=quote(lines.join('\n')+(interactive?'\ntext\t':''))+(interactive?' + state':'');
 return {source:['fn view(state: string) -> string { return '+view+'; }',...handlers,'fn main() {}',''].join('\n'),
 config:['INFINITE-NATIVE 1','state\tstring\tReady','view\tview',...events,'title\tINFINITE','width\t720','theme\t'+theme,''].join('\n')};
}
