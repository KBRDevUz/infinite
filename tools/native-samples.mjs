import {compatibilitySamples} from './portal-legacy.mjs';
import {convert} from './ui-convert.mjs';
// Native examples for the public UI catalog. No HTML generation or CSS at runtime.
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {catalogCategories} from './portal-catalog.mjs';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const dest='uilibs/native-samples';
const q=JSON.stringify, tree=(...lines)=>q(['INFINITE-UI 1',...lines].join('\n'));
const button=(id,variant='primary')=>'button\t'+id+'\t'+variant;
const event=(id,label,body,type='bool')=>({id,label,body,type});
const set=(id,label,value)=>event(id,label,'if input { return '+q(value)+'; } return state;');
const pick=(id,label)=>event(id,label,'return input;','string');
const plain=(id,label)=>event(id,label,'return text.replace(text.replace(text.replace(input, "\\n", " "), "\\r", " "), "\\t", " ");','string');
const catalog={};
const files=new Map();
const sampleWidth=key=>({
 chips:590,badgeVariants:380,iconButtons:400,fabs:380,buttonGroup:440,
 fileStatus:640,legacyRuby:660,animations:580,workflow:800,buttonVariants:460,segmentedButtons:620,checks:420,datetime:420,
 select:420,forms:640,advancedForms:480,searchBox:460,color:400,sliders:480,
 navigationRail:520,navigationBar:480,appBars:650,toolbars:580,chat:480,
 table:620,lists:460,cards:460,carousel:600,tree:460,typography:480
}[key]||540);
function add(key,title,view,events,{type='string',initial='Ready',support='native',note='',window=[]}={}){
 const dir=dest+'/'+key;
 const code='// '+title+' — native INFINITE UI, standalone engine or optional Rust AOT.\nfn view(state: '+type+') -> string {\n    '+view+'\n}\n'+events.map(e=>'fn '+e.id+'(state: '+type+', input: '+e.type+') -> '+type+' { '+e.body+' }').join('\n')+'\nfn main() {}\n';
 const config=['INFINITE-NATIVE 1','state\t'+type+'\t'+initial,'view\tview',...events.map(e=>['event',e.id,e.id,e.type,e.label].join('\t')),'title\t'+title,'width\t'+sampleWidth(key),'theme\tdark',...(['buttonGroup','iconButtons','navigationBar','toolbars','chips','segmentedButtons','checks','appBars','navigationRail','badgeVariants'].includes(key)?['gap\t6','control-height\t42']:[]),...window].join('\n')+'\n';
 files.set(dir+'/main.infy',code);files.set(dir+'/ui/native.conf',config);
 catalog[key]={support,note,path:key};
}
const view=(...lines)=>'if state == "Ready" { return '+tree(...lines)+'; } return '+tree(...lines,'text\t')+' + state;';
const partial=note=>({support:'partial',note});
const card=(title,...lines)=>['card','heading\t'+title,...lines,'end'];
const row=(...lines)=>['row',...lines,'end'];
const inline=(...lines)=>['inline',...lines,'end'];
const b=(id,label,value=label)=>set(id,label,value);
const variants=['Save','Edit','Share','Cancel','Delete','Create','Open','Done','XS','SM','LG','Pill'];
const roles=['primary','secondary','outline','ghost','danger','primary','outline','secondary','outline','outline','outline','chip'];
add('buttonVariants','Button variants',view('heading\tButton variants',...[0,4,8].flatMap(i=>inline(...roles.slice(i,i+4).map((role,j)=>button('choice'+(i+j),role))))),variants.map((label,i)=>b('choice'+i,label)),partial('Native button roles and labels. Size presets and link styling differ.'));
const choices=(key,title,labels,note)=>{
 const rows=labels.map((_,i)=>button('item'+i,'outline'));
 const options=labels.map((label,i)=>b('item'+i,label));
 const controls=selected=>[0,3].filter(i=>i<labels.length).flatMap(i=>row(...rows.slice(i,i===0?3:7).map((item,j)=>i+j===selected?button('item'+selected):item))).concat(key==='buttonGroup'?inline(button('prev','ghost'),button('next','ghost')):[]);
 if(key==='buttonGroup'){
  for(const [id,label,step] of [['prev','‹',2],['next','›',1]]){
   options.push(event(id,label,labels.map((v,i)=>'if state == '+q(v)+' { return '+q(labels[(i+step)%3])+'; }').join(' ')+' return state;'));
  }
 }
 const body=labels.map((label,i)=>'if state == '+q(label)+' { return '+tree('heading\t'+title,...controls(i))+'; }').join(' ');
 add(key,title,body+' return '+tree('heading\t'+title,...controls(0))+';',options,{initial:labels[0],...partial(note)});
};
choices('buttonGroup','Button group',['All','Favorites','Recent'],'Grouped native buttons use separate borders.');
// Keep the tab and secondary choice independent in a single scalar state.
function dual(key,title,tabs,options,content){
 const states=tabs.flatMap((_,i)=>options.map((_,j)=>[i,j]));
 const value=(i,j)=>q(i+'-'+j);
 const group=(items,start,active)=>row(...items.map((_,k)=>button('item'+(start+k),k===active?'primary':'outline')));
 const render=(i,j)=>tree('heading\t'+title,...(key==='navigation'?['caption\tINFINITE  /  UI Library  /  Navigation']:[]),...group(tabs,0,i),...content(i,j),...group(options,tabs.length,j));
 const body=states.slice(1).map(([i,j])=>'if state == '+value(i,j)+' { return '+render(i,j)+'; }').join(' ')+' return '+render(0,0)+';';
 const events=[...tabs,...options].map((label,k)=>event('item'+k,label,states.map(([i,j])=>'if state == '+value(i,j)+' { return '+(k<tabs.length?value(k,j):value(i,k-tabs.length))+'; }').join(' ')+' return state;'));
 add(key,title,body,events,{initial:key==='segmentedButtons'?'0-1':'0-0',...partial('Independent selections with native button borders.')});
}
dual('segmentedButtons','Segmented buttons',['Home','Explore','Profile'],['S','M','L','XL'],()=>[]);
const icons=[['favorite','♡','secondary'],['search','⌕','outline'],['share','↗','ghost'],['alerts','◉','primary'],['remove','⌫','danger'],['close_item','×','ghost']];
add('iconButtons','Icon buttons',view('heading\tIcon buttons',...row(...icons.map(([id,,role])=>button(id,role)))),icons.map(([id,label])=>b(id,label,id)),partial('Native glyphs vary by system font.'));
add('fabs','Floating actions',view('heading\tFAB / extended FAB',...inline(button('plus'),button('edit'),button('share')),...inline(button('create'))),[b('plus','+','Create'),b('edit','✎','Edit'),b('share','↑','Share'),b('create','+ Create')],partial('Native actions, not floating/absolute positioning.'));
function toggleMenu(key,title,label,options,note){
 const split=key==='splitButtons';
 const base=['heading\t'+title,...(key==='menus'?inline(button('toggle','secondary'),button('settings','secondary')):key==='fabMenu'?inline(button('toggle')):split?inline(button('primary_save'),button('toggle','secondary')):[button('toggle')])];
 const section=({navigationDrawer:'Navigation',bottomSheet:'Share',sideSheet:'Settings',dialogs:'Selected · INFINITE'})[key];
 const panel=['panel',...(section?['heading\t'+section]:[]),...options.filter(([id])=>key!=='menus'||id!=='settings').map(([id])=>button(id,id==='delete_item'?'danger':id==='confirm'?'primary':'ghost')),'end'];
 const body=(key==='menus'?'if state == "Settings" { return '+tree(...base,'panel',button('profile','ghost'),button('favorites','ghost'),button('search','ghost'),'end')+'; } ':'')+'if state == "Expanded" { return '+tree(...base,...panel)+'; } '+view(...base);
 add(key,title,body,[event('toggle',split?'▾':label,'if state == "Expanded" { return "Ready"; } return "Expanded";'),...(split?[b('primary_save','Save')]:[]),...options.map(([id,label])=>b(id,label,id==='cancel'?'Ready':label))],partial(note));
}
toggleMenu('fabMenu','FAB menu','＋',[['create','Create'],['edit','Edit'],['share','Share']],'Expandable inline action panel, not a floating speed dial.');

toggleMenu('splitButtons','Split buttons','Save  ▾',[['save','Save'],['share','Share'],['edit','Edit']],'Expandable inline menu; no attached split popup.');
const chipView=(active,removed)=>tree('heading\tChips',...row(button('create','chip'),button('favorites','chip'),button('recent'),...(removed?[]:[button('remove','outline')])),...row(...['css','html','infinite'].map((id,i)=>button(id,i===active?'primary':'chip'))));
const chipEvents=['Create','Favorites','Recent','CSS','HTML','INFINITE','INFINITE ×'].map((label,i)=>event(i===6?'remove':label.toLowerCase(),label,i===6?'if state < 3 { return state + 3; } return state;':i<3?'if state >= 3 { return state - 3; } return state;':'if state >= 3 { return '+i+'; } return '+(i-3)+';'));
add('chips','Chips',Array.from({length:6},(_,i)=>'if state == '+i+' { return '+chipView(i%3,i>=3)+'; }').join(' ')+' return '+chipView(0,false)+';',chipEvents,{type:'int',initial:'0',...partial('Selectable tags and a removable chip. Create restores it.')});
add('select','Select', 'return '+tree('heading\tSelect / option','select\tchoose\t')+' + state + '+q('\tFirst\tSecond\tThird\ntext\tSelected: ')+' + state;', [pick('choose','Choose')],{initial:'First',...partial('Single select; multiple options and optgroups remain web-only.')});
// Encode both independent controls in the scalar state used by the host.
formSample('checks','Checks and switches','<h2>Checkbox / radio / switch</h2><input type="checkbox" name="Unchecked"><input type="checkbox" name="Checked" checked><input type="checkbox" role="switch" name="Switch · Unchecked"><input type="checkbox" role="switch" name="Switch · Checked" checked><div class="ui-row"><input type="radio" name="choice" value="A" checked><input type="radio" name="choice" value="B"></div>','Separate checked and unchecked examples. Radio groups use exclusive native buttons.');
for(const file of ['main.infy','ui/native.conf']){
 const key=dest+'/checks/'+file;
 files.set(key,files.get(key).replaceAll('field0','check').replaceAll('field2','toggle'));
}
// Use the same typed field translator as the site. Each input retains its own value.
function formSample(key,title,markup,note){
 const {source,config}=convert(markup,'');
 files.set(dest+'/'+key+'/main.infy','// '+title+'\n'+source);
 files.set(dest+'/'+key+'/ui/native.conf',config.replace('title\tINFINITE','title\t'+title).replace('width\t720','width\t'+sampleWidth(key)));
 catalog[key]={support:'partial',note,path:key};
}
formSample('forms','Forms','<h2>Form controls</h2><form><div class="ui-row"><input name="Text · Enter"><input type="tel" name="Telephone · Enter"></div><div class="ui-row"><input name="URL" type="url"><input type="number" value="5" name="Number"></div><input type="file" aria-label="File"><select name="Plan"><option>Basic</option><option>Pro</option></select><input type="checkbox" name="Required"><div class="ui-row"><button>Submit</button><button type="reset" class="ui-outline">Reset</button></div></form>','Independent values and a local file picker. Browser validation differs.');
formSample('advancedForms','Advanced fields','<h2>Advanced fields</h2><input type="search" value="INFINITE" name="Search"><input type="password" name="Password"><input name="Note"><input name="Email" type="email" placeholder="name@example.com">','Single-line fields. Passwords are masked and excluded from view state.');
const advanced=dest+'/advancedForms/main.infy';
files.set(advanced,files.get(advanced).replace('"\\ninput\\tfield3\\t"', '"\\ncaption\\t" + convert.int_string(text.len(text.trim(text.slice(values, 64, 128)))) + " / 64\\ninput\\tfield3\\t"').replace(' +\n        "\\ncaption\\t" +\n        text.slice(values, 192, text.len(values))',''));
const searchItems=['INFINITE','HTML','CSS','JavaScript','JSON'];
const searchBody='let term = text.lower(text.replace(state, "*", "")); let mut found = ""; '+
 searchItems.map(name=>'if text.contains('+q(name.toLowerCase())+', term) { found = found + '+q('\nlist-item\t'+name)+'; }').join(' ')+
 ' if found == "" { found = "\\ncaption\\tNo results"; } return '+tree('heading\tSearch','input\tquery\t')+' + term + found;';
add('searchBox','Search',searchBody,[plain('query','Search · Enter')],{initial:'*'});

formSample('datetime','Date and time','<h2>Date and time</h2><input type="date" value="2026-12-31" name="Date"><input type="time" value="12:30" name="Time · 24h"><input name="Month" value="2026-12"><input name="Week" value="2026-W53">','Month and week are editable text fields.');
add('color','Color picker','return '+tree('heading\tColor picker','color\tchoose\t')+' + state + '+q('\ntext\tSelected: ')+' + state;', [pick('choose','Color')],{initial:'#6b7461'});
formSample('sliders','Sliders','<h2>Sliders</h2><input type="range" value="45" name="Range"><input type="range" value="10" name="Min"><input type="range" value="80" name="Max"><input type="range" value="50" name="Steps">','Independent 0–100 sliders. Min and max are separate controls.');
const sliderFile=dest+'/sliders/main.infy';
files.set(sliderFile,files.get(sliderFile).replace('text.trim(text.slice(values, 0, 64)) +','text.trim(text.slice(values, 0, 64)) + "\\nprogress\\t" + text.trim(text.slice(values, 0, 64)) +'));
const destinations=[b('home','Home'),b('explore','Explore'),b('profile','Profile')];
const navLabels=['⌂  Home','◎  Explore','♙  Profile'];
const navView=destinations.map(({label},i)=>'if state == '+q(label)+' { return '+tree('heading\tNavigation bar','navigation',...destinations.map(({id},j)=>button(id,i===j?'primary':'ghost')),'end')+'; }').join(' ');
add('navigationBar','Navigation bar',navView+' return '+tree('heading\tNavigation bar')+';',destinations.map(({id,label},i)=>b(id,navLabels[i],label)),{initial:'Home',...partial('Inline navigation with active state.')});
const rail=destinations.map(({label},i)=>'if state == '+q(label)+' { return '+tree('heading\tNavigation rail','grid','panel',button('create'),...destinations.map(({id},j)=>button(id,i===j?'primary':'ghost')),'end','column','heading\tINFINITE','caption\t'+label,'end','end')+'; }').join(' ');
add('navigationRail','Navigation rail',rail+' return '+tree('heading\tNavigation rail',button('home'))+';',[b('create','+','Home'),...destinations],{initial:'Home',...partial('The rail stacks in narrow windows.')});
toggleMenu('navigationDrawer','Navigation drawer','Open',[['home','Home'],['explore','Explore'],['profile','Profile'],['settings','Settings'],['cancel','Cancel'],['confirm','Done']],'Inline drawer with navigation and settings.');
add('appBars','App bars',view('heading\tApp bars','toolbar',button('menu','ghost'),'heading\tINFINITE',button('search','ghost'),button('more','ghost'),'end','panel',...row(button('back','ghost'),button('share','ghost')),'heading\tExplore','end'),[b('menu','☰'),b('search','⌕','Search'),b('more','•••'),b('back','‹','Back'),b('share','↗','Share')],{initial:'Ready',...partial('Portable system window with two native app bars.')});
add('toolbars','Toolbars',view('heading\tToolbars','toolbar',button('edit','ghost'),button('favorite','ghost'),button('share','ghost'),button('remove','danger'),'end'),[b('edit','✎','Edit'),b('favorite','♡','Favorite'),b('share','↗','Share'),b('remove','⌫','Delete')],partial('Native text and symbols, without a floating overflow panel.'));
dual('navigation','Navigation',['CSS','HTML','INFINITE'],['1','2','3'],i=>['code\t'+['color: var(--ui-text);','<button>Open</button>','fn main() {}'][i]]);
toggleMenu('menus','Menus / dropdown','Open',[['settings','Settings'],['profile','Profile'],['favorites','Favorites'],['search','Search'],['create','Create'],['edit','Edit'],['share','Share'],['delete_item','Delete']],'Native inline menu; popup anchoring and keyboard submenu support are not implemented.');
add('cards','Cards',view('heading\tCards',...card('∞','heading\tINFINITE','caption\tUI Library',button('open_a','outline')),...card('CSS / HTML','badge\tRecent',button('open_b','ghost'))),[b('open_a','Open'),b('open_b','Edit')]);
const slides=['INFINITE','CSS','HTML','INFINITE .infy','JSON'];
const slide=i=>tree('heading\tCarousel',...card('0'+(i+1),'heading\t'+slides[i]),...row(button('prev','outline'),button('next','outline')),...row(...slides.map((_,j)=>button('slide'+j,i===j?'primary':'ghost'))),'caption\t'+(i+1)+' / 5');
add('carousel','Carousel',slides.map((_,i)=>i===4?'return '+slide(i)+';':'if state == '+(i+1)+' { return '+slide(i)+'; }').join(' '),
 [event('prev','Previous','if state > 1 { return state - 1; } return 5;'),event('next','Next','if state < 5 { return state + 1; } return 1;'),...slides.map((_,i)=>event('slide'+i,'●','return '+(i+1)+';','bool'))],
 {type:'int',initial:'1',...partial('Five slides with previous and next actions. Swipe and transitions remain web-only.')});
toggleMenu('dialogs','Dialogs','Open',[['cancel','Close'],['delete_item','Delete']],'Inline confirmation panel.');
toggleMenu('bottomSheet','Bottom sheet','Open',[['create','Create'],['edit','Edit'],['share','Share'],['cancel','Cancel'],['confirm','Done']],'Inline share actions.');
toggleMenu('sideSheet','Side sheet','Open',[['message','New message'],['profile','Profile'],['cancel','Cancel'],['confirm','Done']],'Inline settings panel.');

add('snackbar','Status message','if state == "Ready" { return '+tree('heading\tSnackbar / undo',button('save'))+'; } return '+tree('heading\tSnackbar / undo',button('save'),'panel',...row('text\tMessage saved',button('dismiss','ghost')),'end')+';',[b('save','Save'),b('dismiss','Undo','Ready')],partial('Persistent inline status until Undo.'));
add('loadingStyles','Loading progress','return '+tree('heading\tLoading · 5 variants',...row('column','widget\tspin','caption\tCircular','end','column','widget\tslide','caption\tLinear','end'),...row('column','widget\tbounce','caption\tDots','end','column','widget\tscale','caption\tBars','end'),'widget\tshimmer','caption\tSkeleton','progress\t')+' + convert.int_string(state) + '+q('\nbutton\tadvance\nbutton\treset\toutline')+';', [event('advance','Start','if input { if state < 100 { return state + 10; } } return state;'),event('reset','Cancel','return 0;')],{type:'int',initial:'0',...partial('Five native motion studies with determinate progress. Shapes differ from CSS.')});

function reading(key,title,lines,note){
 add(key,title,'return '+tree(...lines)+';',[event('refresh','Refresh','return state;')],partial(note));
}
reading('table','Tables',['heading\tTables','card','caption\tHTML table',...row('text\tName','text\tType','text\tValue'),'divider',...row('text\tradius','code\tfloat','text\t5.0'),'divider',...row('text\tcount','code\tint','text\t42'),'divider',...row('text\tenabled','code\tbool','text\ttrue'),'end','caption\tINFINITE'],'Native columns with separators.');
reading('typography','Typography',['heading\tTypography','heading\tHeading 2','heading\tHeading 3','text\tHeading 4','text\tHeading 5','caption\tHeading 6','text\tStrong · Emphasis · Mark · Small','code\tlet count = 1;','callout\tINFINITE UI',...row('badge\tEsc','badge\tTab','badge\tCtrl','badge\tShift'),...row('badge\tAlt','badge\tSpace','badge\tEnter')],'Native heading, body and caption levels with code and keyboard tokens.');
reading('badgeVariants','Badges',['heading\tBadges',...inline('badge\tNew','badge\tsuccess\tDone','badge\tdanger\tError','badge\toutline\t12'),...inline('badge\t◉ 3','badge\t♙')],'Semantic native badges use UILibs success, danger, outline and neutral colors.');
const listItems=['Home','Explore','Profile'];
const listView=selected=>tree('heading\tLists / dividers','card','list',...listItems.flatMap((name,i)=>[...(i?['divider']:[]),button(name.toLowerCase(),i===selected?'primary':'ghost')]),'end','end','list','list-item\t•  HTML','list-item\t•  CSS','list-item\t•  JSON','end','divider','caption\t1.  Step 1','caption\t2.  Step 2','callout\tINFINITE .infy','badge\tsuccess\tSuccess','badge\twarning\tWarning','badge\tdanger\tError');
add('lists','Lists / dividers',listItems.map((_,i)=>i===2?'return '+listView(i)+';':'if state == '+i+' { return '+listView(i)+'; }').join(' '),listItems.map((name,i)=>event(name.toLowerCase(),name,'return '+i+';')),{type:'int',initial:'0',...partial('Grouped list and status examples with platform typography.')});
add('chat','Chatbox','return '+tree('heading\tChatbox','caption\tLocal echo only · no AI or network','panel','caption\tINFINITE · Example','callout\t')+' + state + '+q('\nend\ninput\tsend\t')+';',[plain('send','Message · Enter to send')],{initial:'INFINITE',...partial('Local echo of the last message. No network, microphone or attachments.')});
reading('legacyText','Text · HTML 1–4',['heading\tText · HTML 1–4','caption\tCompatibility replacement','code\t<acronym> → <abbr>','text\tAPI · HTML','divider','code\t<big> → <strong>','heading\tINFINITE','divider','code\t<tt> → <code>','code\tlet count = 1;','divider','code\t<strike> → <del>','text\tPrevious value'],'Examples use native text levels.');
reading('legacyPre','Preformatted text',['heading\tPreformatted text','caption\tCompatibility replacement','code\t<listing> <xmp> <plaintext> → <pre> <code>','panel','code\t<listing>fn main() {}</listing>','code\t<xmp><p>INFINITE</p></xmp>','code\t<plaintext> safely escaped','end'],'Code lines are displayed as text.');
reading('legacyLayout','Historical layout',['heading\tHistorical layout','caption\tCompatibility replacement','code\t<spacer> <multicol> → <div> <section>','spacer','grid',...card('Column 1','caption\tINFINITE'),...card('Column 2','caption\tUI Library'),'end','divider','code\t<center> → text-align','callout\tINFINITE UI'],'Responsive native groups with a fixed column threshold.');
const commands=['ID 01','ID 00','New','Open','Save','Search','INFINITE','HTML','CSS','Open','Close'];
add('legacyActions','Commands · interaction',view('heading\tCommands · interaction','caption\tCompatibility replacement','code\t<nextid> → <button>',...[0,2,5,6,9].flatMap((start,i)=>row(...commands.slice(start,[2,5,6,9,11][i]).map((_,j)=>button('cmd'+(start+j),'outline'))))),commands.map((label,i)=>b('cmd'+i,label)),partial('Local command selections.'));
add('tree','Project tree',view('heading\tProject tree','card','heading\tINFINITE','caption\t▾  src',button('src','secondary'),button('math_file','ghost'),'caption\t▾  ui',button('ui','ghost'),'divider',button('manifest','ghost'),'end'),[set('src','main.infy','src/main.infy'),set('math_file','math.infy','src/math.infy'),set('ui','native.conf','ui/native.conf'),set('manifest','inf.toml','inf.toml')],{initial:'src/main.infy',...partial('Native folder shortcuts and file selection; nested expansion is web-only.')});
const stages=['Plan','Build','Test','Review'];
const stage=i=>tree('heading\tWorkflow',...row(...stages.map((name,j)=>button(name.toLowerCase(),j===i?'primary':'outline'))),'progress\t'+25*(i+1),'caption\t'+(i+1)+' / 4 · '+stages[i],...row(button('previous','outline'),button('next'),button('reset','ghost')));
add('workflow','Workflow',stages.map((_,i)=>i===3?'return '+stage(i)+';':'if state == '+(i+1)+' { return '+stage(i)+'; }').join(' '),
 [...stages.map((name,i)=>event(name.toLowerCase(),(i+1)+' '+name,'return '+(i+1)+';')),event('previous','Previous','if state > 1 { return state - 1; } return state;'),event('next','Next','if state < 4 { return state + 1; } return state;'),event('reset','Reset','return 1;')],
 {type:'int',initial:'1',...partial('Native stage buttons and progress bar use system metrics.')});
const widget=name=>'widget\t'+name;
reading('fileStatus','File and status',['heading\tFile and status','card',widget('file'),'caption\tLocal files only','end',...row('badge\tIF','heading\tINFINITE','badge\tMIT'),'caption\tUI Library','list','list-item\t✓  Plan','list-item\t✓  Build','list-item\t✓  Test','end','callout\t✓ INFINITE'],'System picker displays one local selection. No upload or file access by the program.');
add('tooltips','Tooltips',view('heading\tTooltips',...inline(button('edit','outline'),button('share','outline'),button('open_tip','ghost'))),[b('edit','Edit'),b('share','Share'),b('open_tip','Open')],{initial:'INFINITE',...partial('Button hints on GTK and AppKit. Visible text labels on Windows.')});
function pair(key,title,a,bLabel,one,two,note){
 const frame=(label,items)=>tree('heading\t'+title,...items,...row(button('first',label===a?'primary':'outline'),button('second',label===bLabel?'primary':'outline')));
 add(key,title,'if state == '+q(a)+' { return '+frame(a,one)+'; } return '+frame(bLabel,two)+';',[b('first',a),b('second',bLabel)],{initial:a,...partial(note)});
}
pair('clock','Clock','Local','UTC',['heading\tNotification',widget('clock')],['heading\tNotification',widget('utc')],'Live system time, local and UTC.');
const fx=['fade','slide','scale','pulse','spin','bounce','flip','shimmer'];
const motionGrid=run=>[0,4].flatMap(i=>row(...fx.slice(i,i+4).flatMap(effect=>['column',widget(run?effect:'still'),'caption\t'+effect,'end'])));
pair('animations','Animations','Replay','Pause',motionGrid(true),motionGrid(false),'Eight native motion examples using a shared 1.8-second cycle; platform drawing differs.');
reading('frames','Frame / canvas',['heading\tFrame / canvas','heading\t∞','caption\tINFINITE SVG',...card('Canvas',widget('vector')),...card('Frame','heading\t∞','caption\tINFINITE · Frame')],'Local drawing and framed content. External documents are not loaded.');
for(const legacy of [false,true]){
 const clip=playing=>[...(legacy?['caption\tNo autoplay']:[]),widget('media'),...card('Original test tone',widget('tone')),...card('Silent demo',widget(playing?'video':'poster')),...legacy?['caption\tblink · marquee','panel',playing?widget('motion'):'text\tMARQUEE · BLINK','end']:[]];
 pair(legacy?'legacyMedia':'media',legacy?'Media · motion':'Audio / video','Stop','Play',clip(false),clip(true),'Choose a local file for ffplay, or use the built-in sample. Playback depends on installed decoders.');
}
reading('scroll','Scrollbar / selection',['heading\tScrollbar / selection','card',widget('scroll'),'end'],'Selectable, independently scrolling text; Win32 uses a themed proportional track.');
reading('legacyRuby','Ruby annotations',['heading\tRuby annotations','caption\tCompatibility replacement','code\t<rb> <rtc> → <ruby> <rt> <rp>','card',...row('column','caption\tむげん','heading\t無限','end','column','caption\tかん','heading\t漢','end','column','caption\tじ','heading\t字','end'),'end','card','caption\tinfinity','heading\t∞','end'],'Reading and base text are paired in rows using installed fonts.');
const embeds=compatibilitySamples.legacyEmbeds.html.match(/<object\b[^]*?<\/object><embed[^>]*>/)[0];
formSample('legacyEmbeds','Frames · embeds','<h2>Frames · embeds</h2><small>Compatibility replacement · frame frameset noframes → iframe div</small><div class="ui-row"><iframe srcdoc="&lt;p&gt;INFINITE · A&lt;/p&gt;"></iframe><iframe srcdoc="&lt;p&gt;INFINITE · B&lt;/p&gt;"></iframe></div><small>object · embed</small><div class="ui-row">'+embeds+'</div><code>&lt;param name="preview" value="local"&gt;</code>','Local static documents and SVG outlines. No remote frames or plugins.');
const graphics=compatibilitySamples.legacyGraphics.html;
const vector=graphics.match(/<svg\b[^]*?<\/svg>/)[0];
const math=graphics.match(/<math\b[^]*?<\/math>/)[0];
formSample('legacyGraphics','SVG · MathML','<h2>SVG · MathML</h2><article><small>Modern native element · SVG</small>'+vector+'</article><article><small>Modern native element · MathML</small>'+math+'</article>','Native strokes and stacked fractions. Fills and font metrics vary.');
// Uzbek limitations on the Uzbek catalog, alongside canonical technical English.
const uzNotes={
 sliders:'0–100 oralig‘idagi mustaqil slayderlar. Min va Max alohida boshqariladi.',
 lists:'Guruhlangan ro‘yxat va holat belgilari tizim shriftidan foydalanadi.',
 buttonVariants:'Tugma o‘lchamlari va havola uslubi farq qiladi.',
 tree:"Native papka yo‘llari va fayl tanlash; ichma-ich ochish faqat web namunada.",
 workflow:"Bosqich tugmalari va jarayon paneli tizim o‘lchamlaridan foydalanadi.",
 buttonGroup:'Guruhlangan native tugmalar; tutash CSS chegaralari hali yo‘q.',
 iconButtons:'Matn belgisi va label; web SVG ikonlari emas.',
 fabs:'Native amallar; suzuvchi/absolute joylashuv hali yo‘q.',
 fabMenu:'Ochilib-yopiladigan ichki panel; suzuvchi menyu emas.',
 segmentedButtons:'Tanlov holati o‘zgaradi; chegara shakli platformaga bog‘liq.',
 splitButtons:'Ichki kengayuvchi menyu; biriktirilgan popup emas.',
 chips:'Chipni olib tashlash va Create orqali tiklash mumkin.',
 select:'Bitta tanlov; multiple va optgroup faqat web.',
 checks:'Checkbox va switch mustaqil ishlaydi. Radio guruhi bitta faol tugmani saqlaydi.',
 forms:'Matn, raqam va bitta tanlov; barcha brauzer input turlari hali moslanmagan.',
 advancedForms:'Yashirilgan parol va oddiy matn; email validatsiyasi va ko‘p qatorli tahrir hali yo‘q.',
 datetime:'Sana va vaqt tekshiriladi; Win32 tematik qismlar tanlagichi; oy va hafta matn orqali.',
 navigationBar:'Native navigatsiya qatori; pastga mahkamlanmagan.',
 navigationRail:'Vertikal navigatsiya; doimiy rail emas.',
 navigationDrawer:'Ichki navigatsiya paneli; ustki overlay emas.',
 appBars:'Tizim oynasi va native asboblar paneli. Scroll effekti hali yo‘q.',
 toolbars:'Native toolbar amallari; CSS overflow menyusi yo‘q.',
 navigation:'Mahalliy sahifa holati o‘zgaradi; brauzer routing yo‘q.',
 menus:'Ichki native menyu; popup va klaviatura submenu hali yo‘q.',
 carousel:'Oldingi/keyingi kartalar ishlaydi; drag, swipe va animatsiya hali yo‘q.',
 dialogs:'Ichki tasdiqlash paneli; mustaqil modal emas.',
 bottomSheet:'Ichki tasdiqlash paneli; pastdan siljib chiqmaydi.',
 sideSheet:'Ichki tasdiqlash paneli; yondan siljib chiqmaydi.',
 badgeVariants:'UILibs semantik muvaffaqiyat, xato va kontur ranglari.',
 snackbar:'Doimiy status xabari; vaqtli overlay faqat web.',
 loadingStyles:'Beshta harakat namunasi va foizli progress. Shakllar CSS dan farq qiladi.',
 typography:'Native sarlavha, matn, caption va kod; ixtiyoriy CSS shriftlari emas.',
 table:'Grid kataklari; jadval sortlash va tanlash hali yo‘q.',
 chat:'Bitta mahalliy echo; tarix, tarmoq va AI yo‘q.',
 legacyText:'Typed matn; barcha HTML teglar emas.',
 legacyPre:'Kod label; to‘liq preformat tahrirlash yo‘q.',
 legacyLayout:'Qator, ustun, karta va grid; ixtiyoriy HTML layout emas.',
 legacyActions:'Typed tugmalar; HTML havola/form submit emas.',
 fileStatus:'Bitta mahalliy fayl tanlanadi. Dastur faylni o‘qimaydi va yuklamaydi.',
 tooltips:'GTK va AppKit tugma izohlarini ko‘rsatadi. Windows’da yozuv doim ko‘rinadi.',
 clock:'Mahalliy vaqt va UTC. Ko‘rinish tizimga bog‘liq.',
 animations:'Harakatni boshlash va to‘xtatish mumkin. CSS effektlari farq qiladi.',
 frames:'Mahalliy panel va chizma. Tashqi sahifalar ochilmaydi.',
 media:'Mahalliy fayl uchun ffplay va mos kodek kerak. Ichki namuna ham bor.',
 scroll:'Matnni tanlash va aylantirish; Win32 tematik proporsional yurgich.',
 legacyRuby:'O‘qilishi va yozilishi qatorlarda beriladi. Tizim shriftlariga bog‘liq.',
 legacyEmbeds:'Mahalliy panellar va chizmalar. Tashqi plaginlar ochilmaydi.',
 legacyMedia:'Mahalliy fayl uchun ffplay va mos kodek kerak.',
 legacyGraphics:'SVG konturlari va MathML ifodalari. Rang va shriftlar farq qilishi mumkin.'
};
for(const [key,entry] of Object.entries(catalog))if(entry.note){
 if(!uzNotes[key])throw Error('Missing Uzbek native note '+key);
 entry.noteUz=uzNotes[key];
}
// Explicit kit metrics prevent platform defaults from changing sample geometry.
for(const key of Object.keys(catalog)){
 if(['select','forms','carousel','lists'].includes(key))continue;
 const path=dest+'/'+key+'/ui/native.conf';
 const conf=files.get(path).trimEnd().split('\n');
 const grouped=['segmentedButtons','buttonGroup','splitButtons'].includes(key);
 const metrics={padding:12,gap:grouped?2:8,radius:8,'font-size':15,'heading-size':20,'control-height':['fabs','fabMenu'].includes(key)?56:key==='badgeVariants'?32:44};
 for(const [name,value] of Object.entries(metrics)){
  const index=conf.findIndex(line=>line.startsWith(name+'\t'));
  conf[index<0?conf.length:index]=name+'\t'+value;
 }
 files.set(path,conf.join('\n')+'\n');
}
const keys=catalogCategories.flatMap(c=>c.keys);
if(keys.some(k=>!catalog[k])||Object.keys(catalog).some(k=>!keys.includes(k)))throw Error('Native catalog coverage mismatch');
files.set(dest+'/catalog.json',JSON.stringify(Object.fromEntries(keys.map(k=>[k,catalog[k]])),null,2)+'\n');
for(const [file,content] of files){
 const full=path.join(root,file);
 if(process.argv.includes('--check')){if(fs.readFileSync(full,'utf8')!==content)throw Error('Stale: '+file);}
 else {fs.mkdirSync(path.dirname(full),{recursive:true});fs.writeFileSync(full,content);}
}
console.log('Native catalog: '+Object.values(catalog).filter(c=>c.path).length+' buildable examples / '+keys.length+' entries');
