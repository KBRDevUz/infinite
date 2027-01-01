// A paged review application. Keep the original typed applications for event QA.
// Native forms allow 32 event IDs, so remap preview controls to typed slots.
import fs from 'node:fs';
import {previewProgram} from './ui-preview.mjs';
import {execFileSync} from 'node:child_process';
const [cli,out]=process.argv.slice(2);
if(!out)throw Error('node tools/ui-gallery.mjs path/to/inf output-directory');
fs.mkdirSync(out+'/ui',{recursive:true});
const root='uilibs/native-samples/',catalog=JSON.parse(fs.readFileSync(root+'catalog.json'));
const read=p=>fs.readFileSync(p,'utf8');
const pages=[],slots=new Map(),report=[];
for(const [key,entry] of Object.entries(catalog)){
 const lines=['INFINITE-UI 1','row','button\tprev\toutline','button\tnext\tprimary','end','caption\t'+(pages.length+1)+' / '+Object.keys(catalog).length+'   '+key+'   '+entry.support];
 if(entry.path){
  const path=root+entry.path+'/';
  const source=read(path+'main.infy');
  const config=read(path+'ui/native.conf').trim().split('\n').map(l=>l.split('\t'));
  const [,type,initial]=config.find(r=>r[0]==='state');
  const events=config.filter(r=>r[0]==='event');
  const probe=source.replace(/^fn main[(][)] [{}][}]$/m,'fn main() { print(view('+(type==='string'?JSON.stringify(initial):initial)+')); }');
  fs.writeFileSync(out+'/probe.infinite',probe);
  const tree=execFileSync(cli,['run',out+'/probe.infinite'],{encoding:'utf8'}).replace(/\r?\n$/,'').split(/\r?\n/);
  const browser=previewProgram(source,read(path+'ui/native.conf'));
  if(browser.tree!==tree.join('\n'))throw Error('Browser and CLI trees differ: '+key);
  if(tree.shift()!=='INFINITE-UI 1')throw Error(key);
  const legend=[];
  for(const line of tree){
   const cols=line.split('\t');
   if(/^(button|checkbox|switch|input|select|password|slider|date|time|number|color)$/.test(cols[0])){
    const event=events.find(r=>r[1]===cols[1]);
    const slot=event[3]+events.indexOf(event);
    slots.set(slot,event[3]);
    legend.push((events.indexOf(event)+1)+' = '+event[4]);
    cols[1]=slot;
   }
   lines.push(cols.join('\t'));
  }
  while(legend.length)lines.push('caption\t'+legend.splice(0,4).join('   '));
 }else lines.push('heading\tWeb only');
 if(entry.note)lines.push('caption\t'+entry.note);
 pages.push(lines.join('\n'));
 report.push({key,support:entry.support,visualReview:'pending'});
}
fs.rmSync(out+'/probe.infinite');
const conf=['INFINITE-NATIVE 1','state\tint\t1','view\tview','title\tUI Kit review 0.3.0','width\t800','theme\tdark','event\tprev\tprev\tbool\tPrevious','event\tnext\tnext\tbool\tNext'];
const code=['fn view(state: int) -> string {',...pages.slice(0,-1).map((p,i)=>'    if state == '+(i+1)+' { return '+JSON.stringify(p)+'; }'),'    return '+JSON.stringify(pages.at(-1))+';','}',
 'fn prev(state: int, input: bool) -> int { if state > 1 { return state - 1; } return '+pages.length+'; }',
 'fn next(state: int, input: bool) -> int { if state < '+pages.length+' { return state + 1; } return 1; }'];
for(const [id,type] of slots){
 conf.push(['event',id,id,type,'#'+(Number(id.replace(/\D/g,''))+1)].join('\t'));
 code.push('fn '+id+'(state: int, input: '+type+') -> int { return state; }');
}
fs.writeFileSync(out+'/main.infinite',code.concat('fn main() {}','').join('\n'));
fs.writeFileSync(out+'/ui/native.conf',conf.join('\n')+'\n');
fs.writeFileSync(out+'/review.tsv',report.map(r=>[r.key,r.support,r.visualReview].join('\t')).join('\n')+'\n');
