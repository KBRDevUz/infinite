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
 workflow:800,buttonVariants:800,segmentedButtons:620,checks:420,datetime:420,
 select:420,forms:640,advancedForms:480,searchBox:460,color:400,sliders:480,
 navigationRail:520,navigationBar:480,appBars:650,toolbars:580,chat:480,
 table:620,lists:460,cards:640,carousel:480,tree:460,typography:480
}[key]||540);
function add(key,title,view,events,{type='string',initial='Ready',support='native',note='',window=[]}={}){
 const dir=dest+'/'+key;
 const code='// '+title+' — native INFINITE UI, standalone engine or optional Rust AOT.\nfn view(state: '+type+') -> string {\n    '+view+'\n}\n'+events.map(e=>'fn '+e.id+'(state: '+type+', input: '+e.type+') -> '+type+' { '+e.body+' }').join('\n')+'\nfn main() {}\n';
 const config=['INFINITE-NATIVE 1','state\t'+type+'\t'+initial,'view\tview',...events.map(e=>['event',e.id,e.id,e.type,e.label].join('\t')),'title\t'+title,'width\t'+sampleWidth(key),'theme\tdark',...window].join('\n')+'\n';
 files.set(dir+'/main.infy',code);files.set(dir+'/ui/native.conf',config);
 catalog[key]={support,note,path:key};
}
const view=(...lines)=>'return '+tree(...lines,'text\t')+' + state;';
const partial=note=>({support:'partial',note});
const card=(title,...lines)=>['card','heading\t'+title,...lines,'end'];
const row=(...lines)=>['row',...lines,'end'];
const b=(id,label,value=label)=>set(id,label,value);
const variants=['Save','Edit','Share','Cancel','Delete','Create','Open','Done','XS','SM','LG','Pill'];
const roles=['primary','secondary','outline','ghost','danger','primary','outline','secondary','outline','outline','outline','chip'];
add('buttonVariants','Button variants',view('heading\tButton variants',...[0,4,8].flatMap(i=>row(...roles.slice(i,i+4).map((role,j)=>button('choice'+(i+j),role))))),variants.map((label,i)=>b('choice'+i,label)),partial('Native button roles and labels. Size presets and link styling differ.'));
const choices=(key,title,labels,note)=>{
 const rows=labels.map((_,i)=>button('item'+i,'outline'));
 const options=labels.map((label,i)=>b('item'+i,label));
 const controls=selected=>[0,3].filter(i=>i<labels.length).flatMap(i=>row(...rows.slice(i,i===0?3:7).map((item,j)=>i+j===selected?button('item'+selected):item)));
 const body=labels.map((label,i)=>'if state == '+q(label)+' { return '+tree('heading\t'+title,...controls(i))+'; }').join(' ');
 add(key,title,body+' return '+tree('heading\t'+title,...controls(0))+';',options,{initial:labels[0],...partial(note)});
};
choices('buttonGroup','Button group',['All','Favorites','Recent'],'Grouped native buttons use separate borders.');
choices('segmentedButtons','Segmented buttons',['Home','Explore','Profile','S','M','L','XL'],'Native selection highlights one option at a time.');
const icons=[['favorite','♡'],['search','Search'],['share','Share'],['alerts','Alerts'],['remove','Delete'],['close_item','×']];



add('iconButtons','Icon buttons',view('heading\tIcon buttons',...row(...icons.slice(0,3).map(([id])=>button(id,'ghost'))),...row(button('alerts','ghost'),button('remove','danger'),button('close_item','ghost'))),icons.map(([id,label])=>b(id,label,id)),partial('Native symbols and labels replace the web SVG set.'));
add('fabs','Floating actions',view(...card('New item','caption\tCreate or edit an item',...row(button('create'),button('edit','secondary')))),[b('create','+ Create'),b('edit','Edit')],partial('Native actions, not floating/absolute positioning.'));
const toggleMenu=(key,title,label,options,note)=>add(key,title,'if state == "Open" { return '+tree('heading\t'+title,button('toggle','secondary'),...options.map(([id])=>button(id,'outline')))+'; } '+view('heading\t'+title,button('toggle')), [event('toggle',label,'if input { if state == "Open" { return "Closed"; } return "Open"; } return state;'),...options.map(([id,label])=>b(id,label))],{initial:'Closed',...partial(note)});
toggleMenu('fabMenu','Action menu','+ Actions',[['create','Create'],['edit','Edit'],['share','Share']],'Expandable inline action panel, not a floating speed dial.');

toggleMenu('splitButtons','Split action','More actions',[['save','Save'],['share','Share'],['edit','Edit']],'Expandable inline menu; no attached split popup.');
add('chips','Chips',view('heading\tChips',...row(button('create','chip'),button('favorites','chip'),button('recent','chip')),...row(button('css','chip'),button('html','chip'),button('infinite','chip'))),['Create','Favorites','Recent','CSS','HTML','INFINITE'].map(label=>b(label.toLowerCase(),label)),partial('Single selection without chip removal.'));
add('select','Select', 'return '+tree('heading\tSelect / option','select\tchoose\t')+' + state + '+q('\tOptions 1\tOptions 2\tOptions 3\ntext\tSelected: ')+' + state;', [pick('choose','Options')],{initial:'Options 1',...partial('Single select; multiple options and optgroups remain web-only.')});
// Encode both independent controls in the scalar state used by the host.
const preferences=(feature,notifications)=>tree('heading\tCheckbox / switch','checkbox\tcheck\t'+feature,'switch\ttoggle\t'+notifications);
add('checks','Checks and switches',
 'if state == 1 { return '+preferences(true,false)+'; } if state == 2 { return '+preferences(false,true)+'; } if state == 3 { return '+preferences(true,true)+'; } return '+preferences(false,false)+';',
 [event('check','Unchecked','if state >= 2 { if input { return 3; } return 2; } if input { return 1; } return 0;'),
  event('toggle','Switch','if state == 1 { if input { return 3; } return 1; } if state == 3 { if input { return 3; } return 1; } if input { return 2; } return 0;')],
 {type:'int',initial:'0',...partial('Native checkbox and switch (Windows/macOS checkbox fallback); radio/indeterminate not implemented.')});
// Use the same typed field translator as the site. Each input retains its own value.
function formSample(key,title,markup,note){
 const {source,config}=convert(markup,'');
 files.set(dest+'/'+key+'/main.infy','// '+title+'\n'+source);
 files.set(dest+'/'+key+'/ui/native.conf',config.replace('title\tINFINITE','title\t'+title).replace('width\t720','width\t'+sampleWidth(key)));
 catalog[key]={support:'partial',note,path:key};
}
formSample('forms','Forms','<h2>Forms</h2><form><div class="ui-row"><input name="Text · Enter"><input type="tel" name="Tel · Enter"></div><div class="ui-row"><input name="URL · Enter" type="url"><input type="number" value="5" name="Number"></div><select name="Plan"><option>Basic</option><option>Pro</option></select><input type="checkbox" name="Required"><button>Submit</button></form>','Independent form values. File picking and browser validation are unavailable.');
formSample('advancedForms','Advanced fields','<h2>Advanced fields</h2><input type="search" value="INFINITE" name="Search · Enter"><input type="password" name="Password"><input name="Note · Enter"><input name="Email · Enter" type="email" placeholder="name@example.com">','Single-line fields. Passwords are masked and excluded from view state.');
const searchItems=['INFINITE','HTML','CSS','JavaScript','JSON'];
const searchBody='let term = text.lower(text.replace(state, "*", "")); let mut found = ""; '+
 searchItems.map(name=>'if text.contains('+q(name.toLowerCase())+', term) { found = found + '+q('\nlist-item\t'+name)+'; }').join(' ')+
 ' if found == "" { found = "\\ncaption\\tNo results"; } return '+tree('heading\tSearch','input\tquery\t')+' + term + found;';
add('searchBox','Search',searchBody,[plain('query','Search · Enter')],{initial:'*'});

formSample('datetime','Date and time','<h2>Date and time</h2><input type="date" value="2026-12-31" name="Date"><input type="time" value="12:30" name="Time · Enter">','Independent date and time fields. Month and week controls remain web-only.');
add('color','Color picker','return '+tree('heading\tColor picker','color\tchoose\t')+' + state + '+q('\ntext\tSelected: ')+' + state;', [pick('choose','Color')],{initial:'#6b7461'});
add('sliders','Slider and progress','let amount = convert.int_string(state); return '+tree('heading\tSliders','slider\tvolume\t')+' + amount + '+q('\nprogress\t')+' + amount + '+q('\ntext\tRange: ')+' + amount;', [event('volume','Range','return input;','int')],{type:'int',initial:'45'});
const destinations=[b('home','Home'),b('explore','Explore'),b('profile','Profile')];
add('navigationBar','Navigation bar',view('heading\tNavigation bar','navigation',button('home'),button('explore','ghost'),button('profile','ghost'),'end'),destinations,{initial:'Home',...partial('Inline navigation with native action labels.')});
add('navigationRail','Navigation rail',view('heading\tNavigation rail','grid','panel',button('create'),button('home','secondary'),button('explore','ghost'),button('profile','ghost'),'end','column','heading\tINFINITE','caption\tWorkspace','end','end'),[b('create','+ Create'),...destinations],{initial:'Home',...partial('The rail occupies a grid column and follows the content.')});
toggleMenu('navigationDrawer','Navigation drawer','Open',[['home','Home'],['explore','Explore'],['profile','Profile'],['settings','Settings'],['cancel','Cancel']],'Inline drawer with navigation and settings.');
add('appBars','App bars',view('heading\tApp bars','toolbar',button('menu','ghost'),'heading\tINFINITE',button('search','ghost'),button('more','ghost'),'end','panel',...row(button('back','ghost'),button('share','ghost')),'heading\tExplore','end'),[b('menu','☰'),b('search','Search'),b('more','•••'),b('back','‹ Back'),b('share','Share')],{initial:'Explore',...partial('Portable system window with two native app bars.')});
add('toolbars','Toolbars',view('heading\tToolbars','toolbar',button('edit','ghost'),button('favorite','ghost'),button('share','ghost'),button('remove','danger'),'end'),[b('edit','Edit'),b('favorite','♡ Favorite'),b('share','Share'),b('remove','Delete')],partial('Native text and symbols, without a floating overflow panel.'));
add('navigation','Navigation patterns',view('heading\tNavigation patterns','caption\tINFINITE  /  UI Library  /  Navigation','navigation',button('css'),button('html','outline'),button('inf','outline'),'end','code\tcolor: var(--ui-text);',...row(button('one','secondary'),button('two','ghost'),button('three','ghost'))),[b('css','CSS'),b('html','HTML'),b('inf','INFINITE'),b('one','1'),b('two','2'),b('three','3')],{initial:'CSS',...partial('Local tabs and pagination with no browser routing.')});
toggleMenu('menus','Menu','Open menu',[['create','Create'],['edit','Edit'],['share','Share'],['delete_item','Delete']],'Native inline menu; popup anchoring and keyboard submenu support are not implemented.');
add('cards','Cards',view('heading\tCards','grid',...card('∞ INFINITE','caption\tUI Library',button('open_a')),...card('CSS / HTML','badge\tRecent',button('open_b','outline')),'end'),[b('open_a','Open'),b('open_b','Edit')]);
const slides=['INFINITE','CSS','HTML','INFINITE .infy','JSON'];
const slide=i=>tree('heading\tCarousel',...card('0'+(i+1)+'   '+slides[i],'caption\t'+(i+1)+' / 5'),...row(button('prev','outline'),button('next')));
add('carousel','Carousel',slides.map((_,i)=>i===4?'return '+slide(i)+';':'if state == '+(i+1)+' { return '+slide(i)+'; }').join(' '),
 [event('prev','Previous','if state > 1 { return state - 1; } return 5;'),event('next','Next','if state < 5 { return state + 1; } return 1;')],
 {type:'int',initial:'1',...partial('Five slides with previous and next actions. Swipe and transitions remain web-only.')});
for(const [key,title] of [['dialogs','Dialog'],['bottomSheet','Bottom sheet'],['sideSheet','Side sheet']])toggleMenu(key,title,'Open',[['cancel','Cancel'],['confirm','Done']],'Inline confirmation panel; not a separate modal, sliding sheet or overlay.');

add('snackbar','Status message', 'return '+tree('heading\tFeedback','callout\t')+' + state + '+q('\nrow\nbutton\tsave\nbutton\tdismiss\tghost\nend')+';', [b('save','Save','Message saved'),b('dismiss','Undo','Ready')],partial('Persistent status message; timed snackbar overlay is web-only.'));
add('loadingStyles','Loading progress','return '+tree('heading\tProgress','progress\t')+' + convert.int_string(state) + '+q('\nbutton\tadvance\nbutton\treset\toutline')+';', [event('advance','Advance','if input { if state < 100 { return state + 10; } } return state;'),event('reset','Reset','return 0;')],{type:'int',initial:'0',...partial('Determinate progress only; animated loading styles remain web-only.')});

function reading(key,title,lines,note){
 add(key,title,'return '+tree(...lines)+';',[event('refresh','Refresh','return state;')],partial(note));
}
reading('table','Tables',['heading\tHTML table','card',...row('heading\tName','heading\tType','heading\tValue'),'divider',...row('text\tradius','code\tfloat','text\t5.0'),'divider',...row('text\tcount','code\tint','text\t42'),'divider',...row('text\tenabled','code\tbool','text\ttrue'),'end','badge\tINFINITE'],'Native columns with separators. Sorting and interactive headers remain unavailable.');
reading('typography','Typography',['heading\tTypography','heading\tHeading 2','heading\tHeading 3','text\tHeading 4','text\tHeading 5','caption\tHeading 6','text\tStrong · Emphasis · Mark · Small','code\tlet count = 1;','callout\tINFINITE UI',...row('badge\tEsc','badge\tTab','badge\tCtrl','badge\tShift')],'Native heading, body and caption levels with code and keyboard tokens.');
reading('badgeVariants','Badges',['heading\tBadges',...row('badge\tNew','badge\tDone','badge\tError','badge\t12'),...row('badge\tNotifications · 3','badge\tProfile')],'Native badges share a palette.');
reading('lists','Lists / dividers',['heading\tLists / dividers','card','list','list-item\tHome','divider','list-item\tExplore','divider','list-item\tProfile','end','end','list','list-item\t•  HTML','list-item\t•  CSS','list-item\t•  JSON','end','divider','caption\t1.  Step 1','caption\t2.  Step 2','callout\tINFINITE .infy','badge\tSuccess','badge\tWarning','badge\tError'],'Grouped list and status examples with platform typography.');
add('chat','Chatbox','return '+tree('heading\tChatbox','caption\tLocal echo only','panel','caption\tINFINITE · Example','callout\t')+' + state + '+q('\nend\ninput\tsend\t')+';',[plain('send','Message · Enter to send')],{initial:'INFINITE',...partial('Local echo of the last message. No network, microphone or attachments.')});
reading('legacyText','Text · HTML 1–4',['heading\tText · HTML 1–4','caption\tCompatibility replacement','code\t<acronym> → <abbr>','text\tAPI · HTML','divider','code\t<big> → <strong>','heading\tINFINITE','divider','code\t<tt> → <code>','code\tlet count = 1;','divider','code\t<strike> → <del>','text\tPrevious value'],'Examples use native text levels.');
reading('legacyPre','Preformatted text',['heading\tPreformatted text','caption\tCompatibility replacement','code\t<listing> <xmp> <plaintext> → <pre> <code>','panel','code\t<listing>fn main() {}</listing>','code\t<xmp><p>INFINITE</p></xmp>','code\t<plaintext> safely escaped','end'],'Code lines are displayed as text.');
reading('legacyLayout','Historical layout',['heading\tHistorical layout','caption\tCompatibility replacement','code\t<spacer> <multicol> → <div> <section>','spacer','grid',...card('Column 1','caption\tINFINITE'),...card('Column 2','caption\tUI Library'),'end','divider','code\t<center> → text-align','callout\tINFINITE UI'],'Responsive native groups with a fixed column threshold.');
add('legacyActions','Actions',view('heading\tNative actions',...row(button('submit'),button('clear','outline'))),[b('submit','Submit'),b('clear','Clear','Ready')],partial('Typed buttons instead of HTML links and form submission.'));
add('tree','Project tree',view('heading\tProject tree','card','heading\tINFINITE','caption\t▾  src',button('src','secondary'),button('math_file','ghost'),'caption\t▾  ui',button('ui','ghost'),'divider',button('manifest','ghost'),'end'),[set('src','main.infy','src/main.infy'),set('math_file','math.infy','src/math.infy'),set('ui','native.conf','ui/native.conf'),set('manifest','inf.toml','inf.toml')],{initial:'src/main.infy',...partial('Native folder shortcuts and file selection; nested expansion is web-only.')});
const stages=['Plan','Build','Test','Review'];
const stage=i=>tree('heading\tWorkflow',...row(...stages.map((name,j)=>button(name.toLowerCase(),j===i?'primary':'outline'))),'progress\t'+25*(i+1),'caption\t'+(i+1)+' / 4 · '+stages[i],...row(button('previous','outline'),button('next'),button('reset','ghost')));
add('workflow','Workflow',stages.map((_,i)=>i===3?'return '+stage(i)+';':'if state == '+(i+1)+' { return '+stage(i)+'; }').join(' '),
 [...stages.map((name,i)=>event(name.toLowerCase(),name,'return '+(i+1)+';')),event('previous','Previous','if state > 1 { return state - 1; } return state;'),event('next','Next','if state < 4 { return state + 1; } return state;'),event('reset','Reset','return 1;')],
 {type:'int',initial:'1',...partial('Native stage buttons and progress bar use system metrics.')});
const unsupported={
 fileStatus:'Native file chooser and upload status are not implemented.',
 tooltips:'Native hover tooltip positioning and timing are not implemented.',
 clock:'Native timer-driven updates are not implemented.',
 animations:'Native animation and transition scheduler is not implemented.',
 frames:'Embedded frames require the web backend.',
 media:'Native audio/video/image players are not implemented.',
 scroll:'Native independent scroll containers and scrollbar styling are not implemented.',
 legacyRuby:'Ruby annotations and rich inline HTML are web-only.',
 legacyEmbeds:'HTML embedding is web-only.',
 legacyMedia:'HTML media playback is web-only.',
 legacyGraphics:'SVG/canvas drawing remains web-only.'
};
for(const [key,note] of Object.entries(unsupported))catalog[key]={support:'web',note};
// Uzbek limitations on the Uzbek catalog, alongside canonical technical English.
const uzNotes={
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
 chips:'Bosiladigan chip; o‘chirish va ko‘p tanlash hali yo‘q.',
 select:'Bitta tanlov; multiple va optgroup faqat web.',
 checks:'Checkbox va switch (Windows/macOS: checkbox); radio va indeterminate hali yo‘q.',
 forms:'Matn, raqam va bitta tanlov; barcha brauzer input turlari hali moslanmagan.',
 advancedForms:'Yashirilgan parol va oddiy matn; email validatsiyasi va ko‘p qatorli tahrir hali yo‘q.',
 datetime:'Sana va vaqt tekshiriladi; GTK vaqti matn orqali; oy/hafta/birlashtirilgan picker hali yo‘q.',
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
 badgeVariants:'Umumiy palitradagi holat belgisi; semantik rang variantlari hali yo‘q.',
 snackbar:'Doimiy status xabari; vaqtli overlay faqat web.',
 loadingStyles:'Foizli progress; animatsion loader faqat web.',
 typography:'Native sarlavha, matn, caption va kod; ixtiyoriy CSS shriftlari emas.',
 table:'Grid kataklari; jadval sortlash va tanlash hali yo‘q.',
 chat:'Bitta mahalliy echo; tarix, tarmoq va AI yo‘q.',
 legacyText:'Typed matn; barcha HTML teglar emas.',
 legacyPre:'Kod label; to‘liq preformat tahrirlash yo‘q.',
 legacyLayout:'Qator, ustun, karta va grid; ixtiyoriy HTML layout emas.',
 legacyActions:'Typed tugmalar; HTML havola/form submit emas.',
 fileStatus:'Native fayl tanlash va yuklash statusi hali yo‘q.',
 tooltips:'Hover tooltip vaqti va joylashuvi hali yo‘q.',
 clock:'Timer asosidagi native yangilanish hali yo‘q.',
 animations:'Native animatsiya va transition tizimi hali yo‘q.',
 frames:'Ichki frame web backend talab qiladi.',
 media:'Native audio/video/rasm player hali yo‘q.',
 scroll:'Mustaqil scroll konteyner va scrollbar stili hali yo‘q.',
 legacyRuby:'Ruby izohlari va rich HTML faqat web.',
 legacyEmbeds:'HTML embed faqat web.',
 legacyMedia:'HTML media faqat web.',
 legacyGraphics:'SVG/canvas faqat web.'
};
for(const [key,entry] of Object.entries(catalog))if(entry.note){
 if(!uzNotes[key])throw Error('Missing Uzbek native note '+key);
 entry.noteUz=uzNotes[key];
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
