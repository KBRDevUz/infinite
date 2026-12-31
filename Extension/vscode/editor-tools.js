'use strict';
// Bounded lexical assistance. The compiler remains authoritative for syntax and types.
const MAX_SOURCE = 1024 * 1024;
const MAX_TOKENS = 20000;
const WORD = /^[A-Za-z_][A-Za-z_0-9]*$/;
const TYPES = ['int','float','bool','string','floats','bigint','decimal','matrix','rational','complex','array','unit'];
const KEYWORDS = ['fn','let','mut','move','return','if','else','while','print','class','record','try','catch','throw','true','false'];
function scan(text) {
  if (Buffer.byteLength(text, 'utf8') > MAX_SOURCE) return {tokens:[], ignored:[], symbols:[]};
  const tokens=[], ignored=[];
  const re = /\/\/[^\r\n]*|"(?:\\[^\r\n]|[^"\\\r\n])*(?:"|(?=\r?\n|$))|[A-Za-z_][A-Za-z_0-9]*|[0-9]+(?:\.[0-9]*)?(?:[eE][+-]?[0-9]+)?|::|->|==|!=|<=|>=|&&|\|\||[^\s]/g;
  for(const m of text.matchAll(re)) {
    const t={value:m[0], start:m.index, end:m.index+m[0].length};
    if(t.value.startsWith('//')||t.value.startsWith('"')) ignored.push(t);
    else tokens.push(t);
    if(tokens.length+ignored.length>MAX_TOKENS) return {tokens:[], ignored:[], symbols:[]};
  }
  const scopes=[{start:0,end:text.length,depth:0}], stack=[scopes[0]], symbols=[];
  const byOpen=new Map();
  for(const t of tokens) {
    t.scope=stack.at(-1);
    if(t.value==='{') {
      const child={start:t.end,end:text.length,depth:stack.length};
      scopes.push(child); byOpen.set(t.start,child); stack.push(child);
    } else if(t.value==='}' && stack.length>1) {
      stack.pop().end=t.start;
    }
  }
  function add(t,kind,scope,from,signature,qualified) {
    if(!t||!WORD.test(t.value)||KEYWORDS.includes(t.value)) return;
    symbols.push({name:t.value,kind,start:t.start,end:t.end,scopeStart:scope.start,scopeEnd:scope.end,depth:scope.depth,from,signature,qualified});
  }
  for(let i=0;i<tokens.length;i++) {
    const t=tokens[i], next=tokens[i+1];
    if(t.value==='let') {
      const n=next?.value==='mut'?tokens[i+2]:next;
      add(n,'variable',t.scope,n?.end,'let '+(n?.value||''));
    } else if(t.value==='class'||t.value==='record') {
      if(t.scope.depth===0) add(next,'type',t.scope,0,t.value+' '+(next?.value||''));
    } else if(t.value==='fn'&&next&&WORD.test(next.value)) {
      let open=i+2, angle=0;
      for(;open<tokens.length;open++) {
        const v=tokens[open].value;
        if(v==='<')angle++;
        else if(v==='>')angle--;
        else if(v==='('&&angle===0)break;
        else if(v==='{'||v===';'||v==='}')break;
      }
      if(tokens[open]?.value!=='(')continue;
      let end=open+1,depth=1;
      for(;end<tokens.length;end++){
        if(tokens[end].value==='(')depth++;
        if(tokens[end].value===')'&&--depth===0)break;
        // Only ')' changes that branch's depth.
      }
      if(end>=tokens.length)continue;
      let body=end+1;
      while(body<tokens.length&&!['{',';','}'].includes(tokens[body].value))body++;
      const bodyScope=byOpen.get(tokens[body]?.start);
      const signature=text.slice(next.start,tokens[body]?.start??tokens[end].end).trim();
      if(t.scope.depth===0) add(next,'function',t.scope,0,signature);
      else {
        // Only a method in the immediate class scope is exposed as Class.method.
        const owner=symbols.filter(x=>x.kind==='type'&&x.start<t.start).at(-1);
        const ownerOpen=owner&&tokens.find((x,j)=>x.value==='{'&&tokens[j-1]?.start===owner.start);
        if(ownerOpen&&byOpen.get(ownerOpen.start)===t.scope)
          add(next,'function',scopes[0],0,signature,owner.name+'.'+next.value);
      }
      if(bodyScope) {
        let generic=0;
        for(let j=open+1;j<end;j++){
          const v=tokens[j].value;
          if(v==='<')generic++;
          if(v==='>')generic--;
          if(generic===0&&tokens[j+1]?.value===':'&&(j===open+1||tokens[j-1]?.value===','))
            add(tokens[j],'parameter',bodyScope,bodyScope.start,text.slice(tokens[j].start,tokens[j+1].end));
        }
      }
    } else if(t.value==='catch'&&next?.value==='('&&tokens[i+3]?.value===')') {
      const body=tokens[i+4];
      if(body?.value==='{') {
        const scope=byOpen.get(body.start);
        if(scope)add(tokens[i+2],'parameter',scope,scope.start,'catch '+tokens[i+2].value);
      }
    }
  }
  return {tokens,ignored,symbols};
}
function ignoredAt(analysis,offset) {
  return analysis.ignored.some(x=>offset>=x.start&&(offset<x.end||(offset===x.end&&x.value.startsWith("//"))));
}
function visible(analysis,offset) {
  const result=new Map();
  for(const s of analysis.symbols) {
    if(offset<s.scopeStart||offset>s.scopeEnd||offset<s.from)continue;
    const key=s.qualified||s.name, previous=result.get(key);
    if(!previous||s.depth>previous.depth||(s.depth===previous.depth&&s.from>previous.from))
      result.set(key,s);
  }
  return [...result.values()];
}
function symbolAt(analysis,offset,word) {
  if(ignoredAt(analysis,offset))return undefined;
  const own=analysis.symbols.find(s=>offset>=s.start&&offset<=s.end);
  if(own&&own.name===word)return own;
  return visible(analysis,offset).find(s=>(s.qualified||s.name)===word);
}
// Local references only: resolve each plain identifier to the same lexical
// declaration; never treat a record field, string or comment as a reference.
function referencesAt(analysis,offset,word,includeDeclaration=true) {
  if(!WORD.test(word))return [];
  const declaration=symbolAt(analysis,offset,word);
  if(!declaration||declaration.qualified)return [];
  const positions=[];
  for(let i=0;i<analysis.tokens.length;i++){
    const t=analysis.tokens[i];
    if(t.value!==word||analysis.tokens[i-1]?.value==='.'||analysis.tokens[i+1]?.value==='.')continue;
    if(!includeDeclaration&&t.start===declaration.start)continue;
    if(symbolAt(analysis,t.start,word)===declaration)positions.push({start:t.start,end:t.end});
    if(positions.length>=1000)break;
  }
  return positions;
}
// Match real braces only, ignoring literal/comment braces and incomplete blocks.
function foldingRanges(analysis) {
  const stack=[],ranges=[];
  for(const t of analysis.tokens){
    if(t.value==='{')stack.push(t.start);
    else if(t.value==='}'&&stack.length)ranges.push({start:stack.pop(),end:t.end});
  }
  return ranges.sort((a,b)=>a.start-b.start||b.end-a.end);
}
function parseCatalog(text) {
  return text.split(/\r?\n/).flatMap(line=>{
    const cut=line.indexOf(' — ');
    const signature=(cut>=0?line.slice(0,cut):line).trim();
    const name=/^([A-Za-z_][A-Za-z_0-9]*(?:\.[A-Za-z_][A-Za-z_0-9]*)*)/.exec(signature)?.[1];
    if(!name||!signature.includes('('))return [];
    return [{name,signature,description:cut>=0?line.slice(cut+3):''}];
  });
}
function callAt(analysis,offset) {
  if(ignoredAt(analysis,offset))return undefined;
  const tokens=analysis.tokens.filter(t=>t.start<offset);
  let depth=0, comma=0, open=-1, square=0, curly=0;
  for(let i=tokens.length-1;i>=0;i--){
    const v=tokens[i].value;
    if(v===')')depth++;
    else if(v==='('){if(depth===0&&square===0&&curly===0){open=i;break;}depth=Math.max(0,depth-1);}
    else if(v===']')square++;
    else if(v==='[')square=Math.max(0,square-1);
    else if(v==='}')curly++;
    else if(v==='{')curly=Math.max(0,curly-1);
    else if(v===','&&depth===0&&square===0&&curly===0)comma++;
  }
  if(open<1)return undefined;
  let i=open-1;
  if(tokens[i].value==='>'){
    let generic=1;
    for(i--;i>=0;i--){
      if(tokens[i].value==='>')generic++;
      if(tokens[i].value==='<'&&--generic===0)break;
    }
    if(i<1||tokens[i-1].value!=='::')return undefined;
    i-=2;
  }
  if(!tokens[i]||!WORD.test(tokens[i].value))return undefined;
  let name=tokens[i].value;
  while(i>=2&&tokens[i-1].value==='.'&&WORD.test(tokens[i-2].value)){name=tokens[i-2].value+'.'+name;i-=2;}
  return {name,parameter:comma};
}
function parameters(signature) {
  const start=signature.indexOf('('),end=signature.lastIndexOf(')');
  if(start<0||end<=start)return [];
  const value=signature.slice(start+1,end), parts=[];
  let angle=0,bracket=0,begin=0;
  for(let i=0;i<value.length;i++){
    if(value[i]==='<')angle++;else if(value[i]==='>')angle=Math.max(0,angle-1);
    else if(value[i]==='[')bracket++;else if(value[i]===']')bracket=Math.max(0,bracket-1);
    else if(value[i]===','&&angle===0&&bracket===0){parts.push(value.slice(begin,i).trim());begin=i+1;}
  }
  if(value.slice(begin).trim())parts.push(value.slice(begin).trim());
  return parts;
}
module.exports={scan,visible,symbolAt,ignoredAt,parseCatalog,callAt,parameters,referencesAt,foldingRanges,TYPES,KEYWORDS};
