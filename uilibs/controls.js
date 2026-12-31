/* INFINITE UI 1.1 · MIT · progressive, local, dependency-free controls. */
(() => {
 'use strict';
 const root=document.documentElement;
 const lang=root.lang||'en';
 const locale={
 en:['Open','Close','Increase','Decrease','Choose color','Choose date or time','Apply','Today','Play','Pause','Mute','Unmute','Speed','Fullscreen','Volume','Seek','Local echo','Notification','Start','Stop','Hours','Minutes','Seconds','Previous','Next'],
 uz:['Ochish','Yopish','Oshirish','Kamaytirish','Rang tanlash','Sana yoki vaqt tanlash','Qo‘llash','Bugun','Ijro','Pauza','Ovozni o‘chirish','Ovozni yoqish','Tezlik','To‘liq ekran','Ovoz','Vaqt','Mahalliy aks-sado','Bildirishnoma','Boshlash','To‘xtatish','Soat','Daqiqa','Soniya','Oldingi','Keyingi'],
 ru:['Открыть','Закрыть','Увеличить','Уменьшить','Выбрать цвет','Выбрать дату или время','Применить','Сегодня','Воспроизвести','Пауза','Без звука','Включить звук','Скорость','Полный экран','Громкость','Позиция','Локальное эхо','Уведомление','Запустить','Остановить','Часы','Минуты','Секунды','Назад','Далее'],
 zh:['打开','关闭','增加','减少','选择颜色','选择日期或时间','应用','今天','播放','暂停','静音','取消静音','速度','全屏','音量','进度','本地回显','通知','开始','停止','小时','分钟','秒','上一个','下一个'],
 es:['Abrir','Cerrar','Aumentar','Reducir','Elegir color','Elegir fecha u hora','Aplicar','Hoy','Reproducir','Pausa','Silenciar','Activar sonido','Velocidad','Pantalla completa','Volumen','Posición','Eco local','Notificación','Iniciar','Detener','Horas','Minutos','Segundos','Anterior','Siguiente'],
 hi:['खोलें','बंद करें','बढ़ाएँ','घटाएँ','रंग चुनें','तिथि या समय चुनें','लागू करें','आज','चलाएँ','रोकें','म्यूट','ध्वनि चालू','गति','पूर्ण स्क्रीन','आवाज़','स्थिति','स्थानीय प्रतिध्वनि','सूचना','शुरू','बंद','घंटे','मिनट','सेकंड','पिछला','अगला'],
 ar:['فتح','إغلاق','زيادة','نقصان','اختيار اللون','اختيار التاريخ أو الوقت','تطبيق','اليوم','تشغيل','إيقاف مؤقت','كتم','إلغاء الكتم','السرعة','ملء الشاشة','الصوت','الموضع','صدى محلي','إشعار','بدء','إيقاف','ساعات','دقائق','ثوانٍ','السابق','التالي'],
 fr:['Ouvrir','Fermer','Augmenter','Diminuer','Choisir une couleur','Choisir date ou heure','Appliquer','Aujourd’hui','Lire','Pause','Muet','Activer le son','Vitesse','Plein écran','Volume','Position','Écho local','Notification','Démarrer','Arrêter','Heures','Minutes','Secondes','Précédent','Suivant'],
 pt:['Abrir','Fechar','Aumentar','Diminuir','Escolher cor','Escolher data ou hora','Aplicar','Hoje','Reproduzir','Pausa','Silenciar','Ativar som','Velocidade','Tela cheia','Volume','Posição','Eco local','Notificação','Iniciar','Parar','Horas','Minutos','Segundos','Anterior','Próximo'],
 de:['Öffnen','Schließen','Erhöhen','Verringern','Farbe wählen','Datum oder Uhrzeit wählen','Anwenden','Heute','Abspielen','Pause','Stumm','Ton an','Tempo','Vollbild','Lautstärke','Position','Lokales Echo','Benachrichtigung','Starten','Stoppen','Stunden','Minuten','Sekunden','Zurück','Weiter']
 };
 const keys=['open','close','increase','decrease','color','date','apply','today','play','pause','mute','unmute','speed','fullscreen','volume','seek','echo','toast','start','stop','hours','minutes','seconds','previous','next'];
 const t=Object.fromEntries(keys.map((k,i)=>[k,(locale[lang]||locale.en)[i]]));
 const q=(s,r=document)=>r.querySelector(s);
 const qa=(s,r=document)=>[...r.querySelectorAll(s)];
 const e=(tag,cls,text)=>{const x=document.createElement(tag);if(cls)x.className=cls;if(text!==undefined)x.textContent=text;return x};
 const b=(text,label,cls='')=>{const x=e('button',cls,text);x.type='button';if(label)x.setAttribute('aria-label',label);return x};
 const event=(x,type)=>x.dispatchEvent(new Event(type,{bubbles:true}));
 const change=x=>{event(x,'input');event(x,'change')};
 const label=(x,fallback)=>x.getAttribute('aria-label')||x.labels?.[0]?.querySelector('span:not(.ui-visually-hidden)')?.textContent?.trim()||x.labels?.[0]?.childNodes[0]?.textContent?.trim()||fallback;
 let uid=0;
 const id=()=> 'infinite-ui-'+(++uid);
 const wrap=(x,cls)=>{const w=e('span',cls);x.before(w);w.append(x);return w};
 const conceal=x=>{x.classList.add('ui-native-hidden');x.tabIndex=-1;x.setAttribute('aria-hidden','true')};
 let active=null;
 const popup=(w,trigger,panel,onClose=()=>{})=>{
  panel.id=id();panel.hidden=true;trigger.setAttribute('aria-expanded','false');trigger.setAttribute('aria-controls',panel.id);
  const close=(focus=false)=>{if(panel.hidden)return;panel.hidden=true;trigger.setAttribute('aria-expanded','false');delete w.dataset.open;delete w.dataset.up;if(active?.w===w)active=null;onClose();if(focus)trigger.focus()};
  const open=()=>{if(active&&active.w!==w)active.close();panel.hidden=false;w.dataset.open='';trigger.setAttribute('aria-expanded','true');const r=w.getBoundingClientRect();if(innerHeight-r.bottom<Math.min(panel.scrollHeight+12,270)&&r.top>r.bottom-innerHeight)w.dataset.up='';active={w,close};};
  const toggle=()=>panel.hidden?open():close();
  panel.addEventListener('click',ev=>{if(ev.target.closest('button'))ev.preventDefault()});
  panel.addEventListener('keydown',ev=>{if(ev.key==='Escape'){ev.preventDefault();close(true)}});
  return{open,close,toggle};
 };
 document.addEventListener('pointerdown',ev=>{if(active&&!active.w.contains(ev.target))active.close()});
 document.addEventListener('focusin',ev=>{if(active&&!active.w.contains(ev.target))active.close()});
 function enhanceSelect(select){
  if(select.multiple||select.size>1||select.dataset.uiEnhanced!==undefined||select.dataset.uiNative!==undefined)return;
  select.dataset.uiEnhanced='';
  const w=wrap(select,'ui-control ui-select');
  const name=label(select,'Select');
  const trigger=b('',name,'ui-select-button');trigger.setAttribute('role','combobox');trigger.setAttribute('aria-haspopup','listbox');
  const value=e('span'),chev=e('span','ui-chevron');chev.setAttribute('aria-hidden','true');trigger.append(value,chev);
  const panel=e('div','ui-popup ui-listbox');panel.setAttribute('role','listbox');panel.setAttribute('aria-label',name);w.append(trigger,panel);
  conceal(select);
  let cursor=select.selectedIndex,opts=[],lastType='',typeTimer;
  const api=popup(w,trigger,panel,()=>{trigger.removeAttribute('aria-activedescendant');opts.forEach(o=>delete o.dataset.active)});
  const disabled=i=>!select.options[i]||select.options[i].disabled||select.options[i].parentElement?.disabled;
  function sync(){value.textContent=select.selectedOptions[0]?.textContent||'';trigger.disabled=select.disabled;opts.forEach((o,i)=>o.setAttribute('aria-selected',String(i===select.selectedIndex)))}
  function setActive(i){if(disabled(i))return;cursor=i;opts.forEach((o,index)=>o.dataset.active=String(index===cursor));const o=opts[cursor];if(o){trigger.setAttribute('aria-activedescendant',o.id);const a=o.getBoundingClientRect(),r=panel.getBoundingClientRect();if(a.top<r.top)panel.scrollTop-=r.top-a.top;else if(a.bottom>r.bottom)panel.scrollTop+=a.bottom-r.bottom}}
  function move(dir){let i=cursor;for(let n=0;n<select.options.length;n++){i=(i+dir+select.options.length)%select.options.length;if(!disabled(i)){setActive(i);break}}}
  function choose(i){if(disabled(i))return;select.selectedIndex=i;sync();api.close(true);change(select)}
  function rebuild(){
   panel.replaceChildren();opts=[];let group=null;
   [...select.options].forEach((o,i)=>{
    if(o.parentElement?.tagName==='OPTGROUP'&&o.parentElement!==group){group=o.parentElement;panel.append(e('div','ui-option-group',group.label))}
    const item=e('div','ui-option',o.textContent);item.id=id();item.setAttribute('role','option');item.setAttribute('aria-disabled',String(!!disabled(i)));item.setAttribute('aria-selected',String(i===select.selectedIndex));
    item.addEventListener('pointerdown',ev=>ev.preventDefault());
    item.addEventListener('click',ev=>{ev.preventDefault();choose(i)});
    item.addEventListener('pointermove',()=>{if(!disabled(i))setActive(i)});
    panel.append(item);opts.push(item);
   });sync();
  }
  function open(){rebuild();api.open();cursor=select.selectedIndex; if(disabled(cursor))cursor=[...select.options].findIndex((_,i)=>!disabled(i));setActive(cursor)}
  trigger.addEventListener('click',ev=>{ev.preventDefault();if(panel.hidden)open();else api.close()});
  trigger.addEventListener('keydown',ev=>{
   const key=ev.key;
   if(['ArrowDown','ArrowUp','Home','End','Enter',' ','Escape'].includes(key)){
    ev.preventDefault();
    if(key==='Escape'){api.close(true);return}
    if(panel.hidden){open();if(key==='ArrowDown'||key==='ArrowUp')move(key==='ArrowDown'?1:-1);return}
    if(key==='ArrowDown'||key==='ArrowUp')move(key==='ArrowDown'?1:-1);
    else if(key==='Home'||key==='End'){const a=[...select.options].map((_,i)=>i).filter(i=>!disabled(i));setActive(key==='Home'?a[0]:a.at(-1))}
    else choose(cursor);
   }else if(key==='Tab'){api.close()}
   else if(key.length===1&&!ev.ctrlKey&&!ev.altKey&&!ev.metaKey){ev.preventDefault();if(panel.hidden)open();clearTimeout(typeTimer);lastType+=key.toLocaleLowerCase(lang);const i=[...select.options].findIndex((o,i)=>!disabled(i)&&o.textContent.trim().toLocaleLowerCase(lang).startsWith(lastType));if(i!==-1)setActive(i);typeTimer=setTimeout(()=>lastType='',500)}
  });
  select.addEventListener('change',sync);select.addEventListener('input',sync);select.form?.addEventListener('reset',()=>queueMicrotask(sync));
  // Mirror dynamically changed values/options, including disabled state.
  new MutationObserver(sync).observe(select,{attributes:true,childList:true,subtree:true});
  sync();
 }
 function enhanceNumber(input){
  if(input.dataset.uiEnhanced!==undefined||input.dataset.uiNative!==undefined)return;
  input.dataset.uiEnhanced='';
  const w=wrap(input,'ui-number');const buttons=e('div','ui-number-buttons');
  const down=b('−',t.decrease),up=b('+',t.increase);buttons.append(down,up);w.append(buttons);
  const sync=()=>{down.disabled=input.disabled||input.readOnly||(input.min!==''&&input.value!==''&&Number(input.value)<=Number(input.min));up.disabled=input.disabled||input.readOnly||(input.max!==''&&input.value!==''&&Number(input.value)>=Number(input.max))};
  function step(dir){try{if(dir>0)input.stepUp();else input.stepDown()}catch{const n=Number(input.value)||0;input.value=String(n+dir)}change(input);sync()}
  down.addEventListener('click',ev=>{ev.preventDefault();step(-1)});up.addEventListener('click',ev=>{ev.preventDefault();step(1)});
  input.addEventListener('input',sync);input.form?.addEventListener('reset',()=>queueMicrotask(sync));sync();
 }
 function range(input){const min=Number(input.min||0),max=Number(input.max||100),v=Number(input.value);input.style.setProperty('--ui-range-percent',Math.max(0,Math.min(100,max===min?0:(v-min)/(max-min)*100))+'%')}
 function enhanceRange(input){if(input.dataset.uiRange!==undefined)return;input.dataset.uiRange='';input.addEventListener('input',()=>range(input));input.addEventListener('change',()=>range(input));input.form?.addEventListener('reset',()=>queueMicrotask(()=>range(input)));range(input)}
 const clamp=(v,min,max)=>Math.max(min,Math.min(max,v));
 const pad=n=>String(n).padStart(2,'0');
 function hsl(hex){
  const rgb=hex.slice(1).match(/../g).map(c=>parseInt(c,16)/255);const [r,g,b]=rgb;const max=Math.max(...rgb),min=Math.min(...rgb),d=max-min,l=(max+min)/2;
  let h=0,s=0;if(d){s=d/(1-Math.abs(2*l-1));h=max===r?((g-b)/d)%6:max===g?(b-r)/d+2:(r-g)/d+4;h=(h*60+360)%360}
  return[Math.round(h),Math.round(s*100),Math.round(l*100)]
 }
 function hex(h,s,l){
  s/=100;l/=100;const a=s*Math.min(l,1-l);const f=n=>{const k=(n+h/30)%12;return Math.round(255*(l-a*Math.max(-1,Math.min(k-3,9-k,1)))).toString(16).padStart(2,'0')};return '#'+f(0)+f(8)+f(4)
 }
 function enhanceColor(input){
  if(input.dataset.uiEnhanced!==undefined)return;input.dataset.uiEnhanced='';
  const w=wrap(input,'ui-control ui-color');const trigger=b('',label(input,t.color),'ui-color-button');trigger.setAttribute('aria-haspopup','dialog');
  const swatch=e('span','ui-color-swatch'),val=e('span'),chev=e('span','ui-chevron');trigger.append(swatch,val,chev);
  const panel=e('div','ui-popup ui-color-picker');panel.setAttribute('role','dialog');panel.setAttribute('aria-label',t.color);
  const preview=e('div','ui-color-preview');const hexfield=e('input');hexfield.type='text';hexfield.setAttribute('aria-label','HEX');hexfield.maxLength=7;hexfield.spellcheck=false;
  const channels=['h','s','l'].map((c,i)=>{
   const row=e('label','ui-color-row'),slider=e('input'),out=e('output');slider.type='range';slider.min='0';slider.max=i===0?'360':'100';slider.dataset.channel=c;slider.setAttribute('aria-label',['Hue','Saturation','Lightness'][i]);row.append(slider,out);panel.append(row);enhanceRange(slider);return{slider,out}
  });
  panel.prepend(preview,hexfield);
  const palette=e('div','ui-color-palette');for(const color of ['#171817','#fafaf8','#8b8d84','#3c6b50','#c18a47','#7d4665','#355b88','#ad6b4a','#b74442','#aeb0a9','#decc9c','#675a9e']){const sw=b('',color);sw.style.background=color;sw.addEventListener('click',()=>update(color,true));palette.append(sw)}
  const actions=e('div','ui-picker-actions');const done=b(t.apply,null,'ui-primary');actions.append(done);panel.append(palette,actions);w.append(trigger,panel);conceal(input);
  const api=popup(w,trigger,panel);const sync=()=>{const color=input.value.toLowerCase();swatch.style.background=color;preview.style.background=color;val.textContent=color.toUpperCase();hexfield.value=color;const parts=hsl(color);channels.forEach((x,i)=>{x.slider.value=String(parts[i]);x.out.value=String(parts[i])+(i?'%':'°');range(x.slider)});trigger.disabled=input.disabled};
  function update(color,notify){if(!/^#[0-9a-f]{6}$/i.test(color))return;input.value=color;sync();if(notify)change(input)}
  channels.forEach((x,i)=>x.slider.addEventListener('input',()=>{
   const parts=channels.map(c=>Number(c.slider.value));const color=hex(...parts);input.value=color;swatch.style.background=color;preview.style.background=color;val.textContent=color.toUpperCase();hexfield.value=color;channels.forEach((c,j)=>c.out.value=String(parts[j])+(j?'%':'°'));event(input,'input')
  }));
  channels.forEach(x=>x.slider.addEventListener('change',()=>event(input,'change')));
  hexfield.addEventListener('change',()=>{if(/^#[0-9a-f]{6}$/i.test(hexfield.value))update(hexfield.value,true);else hexfield.value=input.value});
  trigger.addEventListener('click',ev=>{ev.preventDefault();if(panel.hidden){sync();api.open()}else api.close()});done.addEventListener('click',ev=>{ev.preventDefault();api.close(true)});input.addEventListener('change',sync);input.form?.addEventListener('reset',()=>queueMicrotask(sync));sync()
 }
 function isoWeek(date){const x=new Date(Date.UTC(date.getFullYear(),date.getMonth(),date.getDate()));x.setUTCDate(x.getUTCDate()+4-(x.getUTCDay()||7));const year=x.getUTCFullYear();const start=new Date(Date.UTC(year,0,1));return String(year)+'-W'+pad(Math.ceil(((x-start)/86400000+1)/7))}
 function weekDate(value){const m=value.match(/^(\d{4})-W(\d{2})$/);if(!m)return new Date();const jan=new Date(Number(m[1]),0,4);jan.setDate(jan.getDate()-(jan.getDay()+6)%7+(Number(m[2])-1)*7);return jan}
 function dateKey(d){return d.getFullYear()+'-'+pad(d.getMonth()+1)+'-'+pad(d.getDate())}
 function enhanceTemporal(input){
  if(input.dataset.uiEnhanced!==undefined)return;input.dataset.uiEnhanced='';
  const type=input.type;const w=wrap(input,'ui-control');const shell=e('div','ui-temporal');w.append(shell);shell.append(input);const trigger=b(type==='time'?'◷':'▦',t.date);trigger.setAttribute('aria-haspopup','dialog');shell.append(trigger);
  const panel=e('div','ui-popup ui-temporal-picker');panel.setAttribute('role','dialog');panel.setAttribute('aria-label',t.date);w.append(panel);
  const api=popup(w,trigger,panel);let selected=new Date(),view=new Date(),hour=0,minute=0,second=0;
  const hasTime=type==='time'||type==='datetime-local';const hasSeconds=input.step!==''&&Number(input.step)<60;
  function load(){const now=new Date();const v=input.value;selected=type==='week'?weekDate(v):type==='time'?now:v?new Date(v.slice(0,10)+(type==='month'?'-01':'')+'T12:00:00'):now;if(Number.isNaN(selected.getTime()))selected=now;view=new Date(selected.getFullYear(),selected.getMonth(),1);const m=(type==='time'?v:v.split('T')[1]||'').match(/^(\d\d):(\d\d)(?::(\d\d))?/);hour=m?Number(m[1]):now.getHours();minute=m?Number(m[2]):now.getMinutes();second=m&&m[3]?Number(m[3]):0}
  function result(){const date=dateKey(selected),time=pad(hour)+':'+pad(minute)+(hasSeconds?':'+pad(second):'');return type==='time'?time:type==='datetime-local'?date+'T'+time:type==='month'?date.slice(0,7):type==='week'?isoWeek(selected):date}
  function commit(){const prev=input.value;input.value=result();if(!input.value||!input.checkValidity()){input.value=prev;input.focus();return}change(input);api.close(true)}
  function calendar(){
   panel.replaceChildren();
   if(type!=='time'){
    const nav=e('div','ui-picker-nav');const prev=b('‹',t.previous),next=b('›',t.next);const title=e('strong','',new Intl.DateTimeFormat(lang,{month:'long',year:'numeric'}).format(view));nav.append(prev,title,next);panel.append(nav);
    prev.addEventListener('click',()=>{view.setMonth(view.getMonth()-(type==='month'?12:1));calendar()});next.addEventListener('click',()=>{view.setMonth(view.getMonth()+(type==='month'?12:1));calendar()});
    if(type==='month'){
     const grid=e('div','ui-month-grid');for(let i=0;i<12;i++){const day=new Date(view.getFullYear(),i,1);const x=b(new Intl.DateTimeFormat(lang,{month:'short'}).format(day));x.setAttribute('aria-pressed',String(selected.getFullYear()===day.getFullYear()&&selected.getMonth()===i));x.addEventListener('click',()=>{selected=day;calendar()});grid.append(x)}panel.append(grid);
    }else{
     const grid=e('div','ui-calendar-grid');for(let i=0;i<7;i++)grid.append(e('span','',new Intl.DateTimeFormat(lang,{weekday:'short'}).format(new Date(2026,0,5+i))));
     const offset=(view.getDay()+6)%7,days=new Date(view.getFullYear(),view.getMonth()+1,0).getDate();for(let i=0;i<offset;i++)grid.append(e('span'));
     for(let day=1;day<=days;day++){const d=new Date(view.getFullYear(),view.getMonth(),day);const x=b(String(day),type==='week'?isoWeek(d):dateKey(d));x.setAttribute('aria-pressed',String(type==='week'?isoWeek(d)===isoWeek(selected):dateKey(d)===dateKey(selected)));x.addEventListener('click',()=>{selected=d;calendar()});grid.append(x)}panel.append(grid)
    }
   }
   if(hasTime){
    const fields=e('div','ui-time-fields');const vals=[hour,minute,second],limits=[23,59,59],labels=[t.hours,t.minutes,t.seconds];
    for(let i=0;i<(hasSeconds?3:2);i++){const l=e('label','ui-field');const x=e('input');x.type='number';x.min='0';x.max=String(limits[i]);x.step='1';x.value=pad(vals[i]);l.append(e('span','',labels[i]),x);x.addEventListener('input',()=>{const v=clamp(Number(x.value)||0,0,limits[i]);if(i===0)hour=v;else if(i===1)minute=v;else second=v});fields.append(l);enhanceNumber(x)}panel.append(fields)
   }
   const actions=e('div','ui-picker-actions');const today=b(t.today),done=b(t.apply,null,'ui-primary');today.addEventListener('click',()=>{selected=new Date();view=new Date(selected.getFullYear(),selected.getMonth(),1);hour=selected.getHours();minute=selected.getMinutes();second=selected.getSeconds();calendar()});done.addEventListener('click',ev=>{ev.preventDefault();commit()});actions.append(today,done);panel.append(actions)
  }
  trigger.disabled=input.disabled||input.readOnly;
  trigger.addEventListener('click',ev=>{ev.preventDefault();if(panel.hidden){load();calendar();api.open()}else api.close()});
 }
 function timeText(seconds){if(!Number.isFinite(seconds))return '0:00';const n=Math.max(0,Math.floor(seconds));return Math.floor(n/60)+':'+pad(n%60)}
 function enhanceMedia(card){
  const media=q('audio,video',card);if(!media||card.dataset.uiEnhanced!==undefined)return;card.dataset.uiEnhanced='';
  const controls=e('div','ui-media-controls'),timeline=e('div','ui-media-timeline'),buttons=e('div','ui-media-buttons');
  const seek=e('input');seek.type='range';seek.min='0';seek.max='1';seek.step='.05';seek.value='0';seek.setAttribute('aria-label',t.seek);seek.disabled=true;
  const duration=e('output','', '0:00 / 0:00');timeline.append(seek,duration);enhanceRange(seek);
  const play=b('▶',t.play,'ui-primary'),mute=b('◖))',t.mute),volume=e('input');volume.type='range';volume.min='0';volume.max='1';volume.step='.05';volume.value='1';volume.setAttribute('aria-label',t.volume);enhanceRange(volume);
  const speed=e('select');speed.setAttribute('aria-label',t.speed);for(const rate of [.5,1,1.25,1.5,2]){const o=e('option','',rate+'×');o.value=String(rate);o.selected=rate===1;speed.append(o)}
  const status=e('span','ui-muted');status.setAttribute('role','status');buttons.append(play,mute,volume,speed);
  if(media.tagName==='VIDEO'){const full=b('⛶',t.fullscreen);full.disabled=!card.requestFullscreen;full.addEventListener('click',()=>{if(document.fullscreenElement)document.exitFullscreen?.();else card.requestFullscreen?.().catch(()=>{})});buttons.append(full)}
  controls.append(timeline,buttons,status);card.append(controls);enhanceSelect(speed);media.controls=false;
  const sync=()=>{const finite=Number.isFinite(media.duration)&&media.duration>0;seek.disabled=!finite;if(finite){seek.max=String(media.duration);seek.value=String(media.currentTime);range(seek)}duration.value=timeText(media.currentTime)+' / '+timeText(media.duration);play.textContent=media.paused?'▶':'Ⅱ';play.setAttribute('aria-label',media.paused?t.play:t.pause);mute.textContent=media.muted?'◖×':'◖))';mute.setAttribute('aria-label',media.muted?t.unmute:t.mute);volume.value=String(media.volume);range(volume);speed.value=String(media.playbackRate);event(speed,'input')};
  play.addEventListener('click',async()=>{if(media.paused){try{await media.play();status.textContent=''}catch{status.textContent=t.close+' · Media'}}else media.pause()});
  seek.addEventListener('input',()=>{if(Number.isFinite(media.duration))media.currentTime=Number(seek.value);sync()});mute.addEventListener('click',()=>{media.muted=!media.muted});volume.addEventListener('input',()=>{media.volume=Number(volume.value);if(media.volume>0)media.muted=false});speed.addEventListener('change',()=>{media.playbackRate=Number(speed.value)});
  for(const name of ['loadedmetadata','durationchange','timeupdate','play','pause','ended','volumechange','ratechange'])media.addEventListener(name,sync);
  media.addEventListener('error',()=>{status.textContent='Media unavailable';play.disabled=true});sync()
 }
 function extras(){
  qa('[data-ui-chat]').forEach(chat=>{
   const log=q('[data-chat-log]',chat),form=q('form',chat),input=q('input',form);if(!log||!form||!input)return;
   form.addEventListener('submit',ev=>{ev.preventDefault();const value=input.value.trim();if(!value)return;const message=e('div','ui-chat-bubble',value);message.dataset.self='true';log.append(message);log.append(e('div','ui-chat-bubble',t.echo+': '+value));input.value='';log.scrollTop=log.scrollHeight;input.focus()})
  });
  qa('[data-show-toast]').forEach(trigger=>{const container=q('[data-toast-target]',trigger.closest('.ui-card')||trigger.parentElement);let timer;trigger.addEventListener('click',()=>{if(!container)return;clearTimeout(timer);const toast=e('div','ui-toast'),dismiss=b('×',t.close);toast.append(e('span','',t.toast+' ✓'),dismiss);container.replaceChildren(toast);const clear=()=>{container.replaceChildren();clearTimeout(timer)};dismiss.addEventListener('click',clear);timer=setTimeout(clear,5000)})});
  const clocks=qa('[data-ui-clock]');if(clocks.length){const fmt=new Intl.DateTimeFormat(lang,{hour:'2-digit',minute:'2-digit',second:'2-digit'});const tick=()=>{const now=new Date();clocks.forEach(clock=>{clock.dateTime=now.toISOString();clock.textContent=fmt.format(now)})};tick();setInterval(tick,1000)}
  qa('[data-ui-loading]').forEach(group=>{const trigger=q('button',group),bar=q('progress',group),indicator=q('[data-loading-indicator]',group);let timer;trigger?.addEventListener('click',()=>{if(timer){clearInterval(timer);timer=null;indicator.hidden=true;trigger.textContent=t.start;return}bar.value=0;indicator.hidden=false;trigger.textContent=t.stop;timer=setInterval(()=>{bar.value+=5;if(bar.value>=100){clearInterval(timer);timer=null;indicator.hidden=true;trigger.textContent=t.start}},80)})});
 }
 qa('select').forEach(enhanceSelect);
 qa('input[type=number]').forEach(enhanceNumber);
 qa('input[type=range]').forEach(enhanceRange);
 qa('input[type=color]').forEach(enhanceColor);
 qa('input:is([type=date],[type=time],[type=datetime-local],[type=month],[type=week])').forEach(enhanceTemporal);
 qa('[data-ui-media]').forEach(enhanceMedia);
 qa('[data-indeterminate]').forEach(x=>{x.indeterminate=true});
 extras();
})();
