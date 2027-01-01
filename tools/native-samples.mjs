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
function add(key,title,view,events,{type='string',initial='Ready',support='native',note='',window=[]}={}){
 const dir=dest+'/'+key;
 const code='// '+title+' — native INFINITE UI, standalone engine or optional Rust AOT.\nfn view(state: '+type+') -> string {\n    '+view+'\n}\n'+events.map(e=>'fn '+e.id+'(state: '+type+', input: '+e.type+') -> '+type+' { '+e.body+' }').join('\n')+'\nfn main() {}\n';
 const config=['INFINITE-NATIVE 1','state\t'+type+'\t'+initial,'view\tview',...events.map(e=>['event',e.id,e.id,e.type,e.label].join('\t')),'title\t'+title,'width\t720','theme\tdark',...window].join('\n')+'\n';
 files.set(dir+'/main.infy',code);files.set(dir+'/ui/native.conf',config);
 catalog[key]={support,note,path:key};
}
const view=(...lines)=>'return '+tree(...lines,'text\t')+' + state;';
const partial=note=>({support:'partial',note});
const card=(title,...lines)=>['card','heading\t'+title,...lines,'end'];
const row=(...lines)=>['row',...lines,'end'];
const b=(id,label,value=label)=>set(id,label,value);
add('buttonVariants','Button variants',view('heading\tButton variants',...row(button('primary'),button('secondary','secondary'),button('outline','outline')),...row(button('ghost','ghost'),button('danger','danger'),button('chip','chip'))),['primary','secondary','outline','ghost','danger','chip'].map(x=>b(x,x)));
add('buttonGroup','Button group',view('heading\tAlignment',...row(button('left','outline'),button('center','secondary'),button('right','outline'))),['left','center','right'].map(x=>b(x,x)),partial('Grouped native buttons; joined CSS borders are not reproduced.'));
add('iconButtons','Icon buttons',view('heading\tActions',...row(button('add','outline'),button('edit','ghost'),button('remove','danger'))),[b('add','+ Add'),b('edit','Edit'),b('remove','× Remove')],partial('Text symbols and accessible labels, not the web SVG icons.'));
add('fabs','Floating actions',view(...card('New item','caption\tCreate or edit an item',...row(button('create'),button('edit','secondary')))),[b('create','+ Create'),b('edit','Edit')],partial('Native actions, not floating/absolute positioning.'));
const toggleMenu=(key,title,label,options,note)=>add(key,title,'if state == "Open" { return '+tree('heading\t'+title,button('toggle','secondary'),...options.map(([id])=>button(id,'outline')))+'; } '+view('heading\t'+title,button('toggle')), [event('toggle',label,'if input { if state == "Open" { return "Closed"; } return "Open"; } return state;'),...options.map(([id,label])=>b(id,label))],{initial:'Closed',...partial(note)});
toggleMenu('fabMenu','Action menu','+ Actions',[['note','New note'],['folder','New folder']],'Expandable inline action panel, not a floating speed dial.');
add('segmentedButtons','Segmented selection',view('heading\tView mode',...row(button('all'),button('active','outline'),button('archived','outline'))),['all','active','archived'].map(x=>b(x,x)),partial('Selection updates state; selected-borders geometry differs by toolkit.'));
toggleMenu('splitButtons','Split action','More actions',[['save','Save'],['export_doc','Export']],'Expandable inline menu; no attached split popup.');
add('chips','Filter chips',view('heading\tFilter',...row(button('all','chip'),button('photos','chip'),button('documents','chip'))),['all','photos','documents'].map(x=>b(x,x)),partial('Clickable chip variant; removal and multiple selection are not implemented.'));
add('select','Select', 'return '+tree('heading\tChoose a plan','select\tchoose\t')+' + state + '+q('\tBasic\tPro\tTeam\ntext\tSelected: ')+' + state;', [pick('choose','Plan')],{initial:'Basic',...partial('Single select; multiple options and optgroups remain web-only.')});
// Encode both independent controls in the scalar state used by the host.
const preferences=(feature,notifications)=>tree('heading\tPreferences','checkbox\tcheck\t'+feature,'switch\ttoggle\t'+notifications);
add('checks','Checks and switches',
 'if state == 1 { return '+preferences(true,false)+'; } if state == 2 { return '+preferences(false,true)+'; } if state == 3 { return '+preferences(true,true)+'; } return '+preferences(false,false)+';',
 [event('check','Enable feature','if state >= 2 { if input { return 3; } return 2; } if input { return 1; } return 0;'),
  event('toggle','Notifications','if state == 1 { if input { return 3; } return 1; } if state == 3 { if input { return 3; } return 1; } if input { return 2; } return 0;')],
 {type:'int',initial:'0',...partial('Native checkbox and switch (Windows/macOS checkbox fallback); radio/indeterminate not implemented.')});
add('forms','Form controls',view('heading\tProfile','input\tname\t','number\tquantity\t5','select\tplan\tBasic\tBasic\tPro','text\tLast submitted value:','divider'),[plain('name','Name'),event('quantity','Quantity','return convert.int_string(input);','int'),pick('plan','Plan')],partial('Text, numeric and single-select fields; browser-specific input kinds are not all mapped.'));
add('advancedForms','Password and text',view('heading\tAccount','input\temail\t','password\tpassword','text\tLast field result:'),[plain('email','Email'),event('password','Password','return "Password received (not displayed or stored)";','string')],partial('Masked input and plain text; no email validation or multiline editor.'));
add('searchBox','Search','if text.contains("INFINITE", state) { return '+tree('heading\tSearch','input\tquery\t','card','list-item\tINFINITE','end')+'; } return '+tree('heading\tSearch','input\tquery\t','caption\tNo matching result')+';', [pick('query','Search INFINITE')],{initial:'INF'});
add('datetime','Date and time',view('heading\tSchedule','date\tdate_value\t2026-12-31','time\ttime_value\t12:30'),[pick('date_value','Date'),pick('time_value','Time')],partial('Date and time values validated; GTK time is text; month/week/combined date-time not yet mapped.'));
add('color','Color picker','return '+tree('heading\tColor','color\tchoose\t')+' + state + '+q('\ntext\tSelected: ')+' + state;', [pick('choose','Color')],{initial:'#6b7461'});
add('sliders','Slider and progress','let amount = convert.int_string(state); return '+tree('heading\tVolume','slider\tvolume\t')+' + amount + '+q('\nprogress\t')+' + amount + '+q('\ntext\tVolume: ')+' + amount;', [event('volume','Volume','return input;','int')],{type:'int',initial:'40'});
for(const [key,title,group,note] of [
 ['navigationBar','Navigation bar','navigation','Native row navigation; not fixed to the bottom.'],
 ['navigationRail','Navigation rail','column','Vertical navigation, not a pinned rail.'],
 ['navigationDrawer','Navigation drawer','panel','Inline navigation panel, not an overlay drawer.'],
 ['appBars','App bar','toolbar','Native toolbar and configurable Windows chrome; no scroll effects.'],
 ['toolbars','Toolbar','toolbar','Native toolbar actions, without CSS overflow menus.'],
 ['navigation','Navigation','navigation','Navigation updates local state; no browser routing.']]){
 add(key,title,view('heading\t'+title,group,button('home'),button('files','secondary'),button('settings','ghost'),'end','card','caption\tCurrent page','end'),[b('home','Home'),b('files','Files'),b('settings','Settings')],{...partial(note),...(key==='appBars'?{window:['chrome\tcustom','title-height\t44','title-bg\t#111210','title-fg\t#f5f5f3']}: {})});
}
toggleMenu('menus','Menu','Open menu',[['copy','Copy'],['rename','Rename'],['delete_item','Delete']],'Native inline menu; popup anchoring and keyboard submenu support are not implemented.');
add('cards','Cards',view('heading\tCards','grid',...card('Project A','badge\tActive',button('open_a')),...card('Project B','caption\tDraft',button('open_b','outline')),'end'),[b('open_a','Open A'),b('open_b','Open B')]);
add('carousel','Carousel','return '+tree('heading\tCarousel','card','heading\tCard ')+' + convert.int_string(state) + '+q('\ncaption\tBrowse three cards\nend\nrow\nbutton\tprev\toutline\nbutton\tnext\tprimary\nend')+';', [event('prev','Previous','if input { if state > 1 { return state - 1; } return 3; } return state;'),event('next','Next','if input { if state < 3 { return state + 1; } return 1; } return state;')],{type:'int',initial:'1',...partial('Functional previous/next cards; no drag, swipe, or transition animation.')});
for(const [key,title] of [['dialogs','Dialog'],['bottomSheet','Bottom sheet'],['sideSheet','Side sheet']])toggleMenu(key,title,'Open',[['confirm','Confirm'],['cancel','Cancel']],'Inline confirmation panel; not a separate modal, sliding sheet or overlay.');
add('badgeVariants','Badges',view('heading\tStatus','badge\tActive','badge\tPending','badge\tArchived',...row(button('activate'),button('archive','outline'))),[b('activate','Activate'),b('archive','Archive')],partial('Status badges share palette; semantic color variants not yet mapped.'));
add('snackbar','Status message', 'return '+tree('heading\tFeedback','callout\t')+' + state + '+q('\nrow\nbutton\tsave\nbutton\tdismiss\tghost\nend')+';', [b('save','Save','Saved successfully'),b('dismiss','Dismiss','Ready')],partial('Persistent status message; timed snackbar overlay is web-only.'));
add('loadingStyles','Loading progress','return '+tree('heading\tProgress','progress\t')+' + convert.int_string(state) + '+q('\nbutton\tadvance\nbutton\treset\toutline')+';', [event('advance','Advance','if input { if state < 100 { return state + 10; } } return state;'),event('reset','Reset','return 0;')],{type:'int',initial:'0',...partial('Determinate progress only; animated loading styles remain web-only.')});
add('typography','Typography',view('heading\tTitle','text\tBody text','caption\tSecondary text','code\tlet count = 1;','divider',button('change','outline')),[b('change','Change','Updated body text')],partial('Native heading, label, caption and code; not arbitrary CSS typography.'));
add('table','Table',view('heading\tInventory','grid','heading\tItem','heading\tQuantity','text\tPaper','text\t12','text\tInk','text\t4','end',button('refresh','outline')),[b('refresh','Refresh','Inventory refreshed')],partial('Grid cells; native table sorting, headers and selection not yet implemented.'));
add('lists','Lists',view('heading\tTasks','list','list-item\tDesign','list-item\tImplement','list-item\tTest','end',button('done')),[b('done','Complete','Tasks completed')]);
add('chat','Local chat',view('heading\tLocal echo','card','caption\tLast message','end','input\tsend\t'),[plain('send','Send message')],{initial:'No messages',...partial('Local one-message echo, no scrolling history, networking or AI.')});
add('legacyText','Text elements',view('heading\tTitle','text\tParagraph','caption\tSmall text','code\tExample','divider',button('show','outline')),[b('show','Show','Native text')],partial('Typed text nodes, not all HTML text tags.'));
add('legacyPre','Preformatted code',view('heading\tCode','code\tfn main() {}',button('show','outline')),[b('show','Show','Code selected')],partial('Code label, not a full preformatted editor.'));
add('legacyLayout','Layout',view('heading\tResponsive layout','grid',...card('First','text\tContent'),...card('Second','text\tContent'),'end',button('show')),[b('show','Show','Layout active')],partial('Rows, columns, cards and grid, not arbitrary HTML layout.'));
add('legacyActions','Actions',view('heading\tNative actions',...row(button('submit'),button('clear','outline'))),[b('submit','Submit'),b('clear','Clear','Ready')],partial('Typed buttons instead of HTML links and form submission.'));
add('tree','Project tree',view('heading\tProject tree','card','heading\tINFINITE',button('src','secondary'),button('ui','secondary'),button('manifest','outline'),'end'),[set('src','src / main.infy','src/main.infy'),set('ui','ui / native.conf','ui/native.conf'),set('manifest','inf.toml','inf.toml')],{initial:'src/main.infy',...partial('Native folder shortcuts and file selection; nested expansion is web-only.')});
add('workflow','Workflow',view('heading\tWorkflow','caption\tSelect a stage',button('plan','secondary'),button('build','secondary'),button('test','secondary'),button('review','secondary'),button('reset','outline')),[set('plan','Plan','1 / 4 - Plan'),set('build','Build','2 / 4 - Build'),set('test','Test','3 / 4 - Test'),set('review','Review','4 / 4 - Review'),set('reset','Reset','1 / 4 - Plan')],{initial:'1 / 4 - Plan',...partial('Native selectable stages; the web sample adds a graphical progress tracker.')});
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
 tree:"Native papka yo‘llari va fayl tanlash; ichma-ich ochish faqat web namunada.",
 workflow:"Native bosqich tanlash; web namunada grafik progress ham bor.",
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
 appBars:'Native toolbar va Windows maxsus titlebar; scroll effekti hali yo‘q.',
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
