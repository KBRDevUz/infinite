/* INFINITE UI 1.3 · MIT · progressive, local, dependency-free controls. */
(() => {
 'use strict';
 const root=document.documentElement;
 const lang=(root.lang||'en').split('-')[0];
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
 const additional={
 en:['Clear','Cancel','Show password','Hide password','Attach files','Record voice','Stop recording','Send message','Microphone unavailable or permission denied','Recording…','Voice message','Remove','Media unavailable','Invalid date or time','Files remain on this device','Maximum 5 files, 8 MiB each','Exit fullscreen','Copy'],
 uz:['Tozalash','Bekor qilish','Parolni ko‘rsatish','Parolni yashirish','Fayl biriktirish','Ovoz yozish','Yozishni to‘xtatish','Xabar yuborish','Mikrofon ishlamayapti yoki ruxsat berilmadi','Ovoz yozilmoqda…','Ovozli xabar','Olib tashlash','Media mavjud emas','Sana yoki vaqt noto‘g‘ri','Fayllar shu qurilmada qoladi','Ko‘pi bilan 5 ta fayl, har biri 8 MiB','To‘liq ekrandan chiqish','Nusxalash'],
 ru:['Очистить','Отмена','Показать пароль','Скрыть пароль','Прикрепить файлы','Записать голос','Остановить запись','Отправить сообщение','Микрофон недоступен или нет разрешения','Запись…','Голосовое сообщение','Удалить','Медиа недоступно','Неверная дата или время','Файлы остаются на устройстве','До 5 файлов, 8 МиБ каждый','Выйти из полного экрана','Копировать'],
 zh:['清除','取消','显示密码','隐藏密码','附加文件','录制语音','停止录制','发送消息','麦克风不可用或权限被拒绝','录音中…','语音消息','移除','媒体不可用','日期或时间无效','文件保留在此设备上','最多 5 个文件，每个 8 MiB','退出全屏','复制'],
 es:['Limpiar','Cancelar','Mostrar contraseña','Ocultar contraseña','Adjuntar archivos','Grabar voz','Detener grabación','Enviar mensaje','Micrófono no disponible o permiso denegado','Grabando…','Mensaje de voz','Quitar','Medio no disponible','Fecha u hora no válida','Los archivos permanecen en este dispositivo','Hasta 5 archivos de 8 MiB','Salir de pantalla completa','Copiar'],
 hi:['साफ़ करें','रद्द करें','पासवर्ड दिखाएँ','पासवर्ड छिपाएँ','फ़ाइल जोड़ें','आवाज़ रिकॉर्ड करें','रिकॉर्डिंग रोकें','संदेश भेजें','माइक्रोफ़ोन उपलब्ध नहीं या अनुमति नहीं','रिकॉर्डिंग…','वॉइस संदेश','हटाएँ','मीडिया उपलब्ध नहीं','अमान्य तारीख़ या समय','फ़ाइलें इसी डिवाइस पर रहती हैं','अधिकतम 5 फ़ाइलें, 8 MiB प्रत्येक','पूर्ण स्क्रीन से बाहर','कॉपी'],
 ar:['مسح','إلغاء','إظهار كلمة المرور','إخفاء كلمة المرور','إرفاق ملفات','تسجيل صوت','إيقاف التسجيل','إرسال رسالة','الميكروفون غير متاح أو رُفض الإذن','جارٍ التسجيل…','رسالة صوتية','إزالة','الوسائط غير متاحة','تاريخ أو وقت غير صالح','تبقى الملفات على هذا الجهاز','حتى 5 ملفات، 8 ميبيبايت لكل ملف','الخروج من ملء الشاشة','نسخ'],
 fr:['Effacer','Annuler','Afficher le mot de passe','Masquer le mot de passe','Joindre des fichiers','Enregistrer la voix','Arrêter l’enregistrement','Envoyer le message','Micro indisponible ou permission refusée','Enregistrement…','Message vocal','Retirer','Média indisponible','Date ou heure invalide','Les fichiers restent sur cet appareil','5 fichiers maximum, 8 Mio chacun','Quitter le plein écran','Copier'],
 pt:['Limpar','Cancelar','Mostrar senha','Ocultar senha','Anexar arquivos','Gravar voz','Parar gravação','Enviar mensagem','Microfone indisponível ou permissão negada','Gravando…','Mensagem de voz','Remover','Mídia indisponível','Data ou hora inválida','Os arquivos ficam neste dispositivo','Até 5 arquivos, 8 MiB cada','Sair da tela cheia','Copiar'],
 de:['Leeren','Abbrechen','Passwort anzeigen','Passwort verbergen','Dateien anhängen','Sprache aufnehmen','Aufnahme stoppen','Nachricht senden','Mikrofon nicht verfügbar oder Berechtigung verweigert','Aufnahme…','Sprachnachricht','Entfernen','Medien nicht verfügbar','Ungültiges Datum oder Uhrzeit','Dateien bleiben auf diesem Gerät','Maximal 5 Dateien, je 8 MiB','Vollbild verlassen','Kopieren']
 };
 Object.assign(t,Object.fromEntries(['clear','cancel','showPassword','hidePassword','attach','record','stopRecording','send','micError','recording','voice','remove','mediaError','invalidDate','localFiles','fileLimit','exitFullscreen','copy'].map((k,i)=>[k,(additional[lang]||additional.en)[i]])));
 const iconPaths={
  plus:'M12 5v14M5 12h14',minus:'M5 12h14',close:'m6 6 12 12M18 6 6 18',left:'m15 18-6-6 6-6',right:'m9 18 6-6-6-6',check:'m5 12 4 4L19 6',
  calendar:'M8 2v4m8-4v4M3 10h18M5 4h14a2 2 0 0 1 2 2v13a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z',
  clock:'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zM12 6v6l4 2',
  play:'M7 4v16l13-8z',pause:'M8 5v14m8-14v14',
  volume:'M3 9v6h4l5 4V5L7 9zM16 9a4 4 0 0 1 0 6m3-9a8 8 0 0 1 0 12',
  muted:'M3 9v6h4l5 4V5L7 9zm13 0 5 6m0-6-5 6',
  fullscreen:'M9 3H3v6m12-6h6v6M3 15v6h6m12-6v6h-6',
  shrink:'M3 9h6V3m12 6h-6V3M9 21v-6H3m12 6v-6h6',
  mic:'M9 4a3 3 0 0 1 6 0v8a3 3 0 0 1-6 0zM5 10v2a7 7 0 0 0 14 0v-2M12 19v3m-4 0h8',
  stop:'M5 5h14v14H5z',send:'m3 3 19 9-19 9 4-9zM7 12h15',
  eye:'M2 12s3-7 10-7 10 7 10 7-3 7-10 7S2 12 2 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z',
  eyeOff:'m3 3 18 18M10 5c7-1 12 7 12 7s-1 3-4 5M6 6c-2 2-4 6-4 6s3 7 10 7c1 0 3-.2 4-.7',
  file:'M6 3h8l4 4v14H6zM14 3v5h4',search:'M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM16 16l5 5'
 };
 const svgIcon=(name,cls='ui-control-icon')=>{const ns='http://www.w3.org/2000/svg',svg=document.createElementNS(ns,'svg'),path=document.createElementNS(ns,'path');svg.setAttribute('viewBox','0 0 24 24');svg.setAttribute('class',cls);svg.setAttribute('fill','none');svg.setAttribute('stroke','currentColor');svg.setAttribute('stroke-width','1.8');svg.setAttribute('stroke-linecap','round');svg.setAttribute('stroke-linejoin','round');svg.setAttribute('aria-hidden','true');svg.setAttribute('focusable','false');path.setAttribute('d',iconPaths[name]||iconPaths.check);svg.append(path);return svg};
 const setIcon=(button,name,label)=>{button.replaceChildren(svgIcon(name));if(label){button.setAttribute('aria-label',label);button.title=label}};
 const q=(s,r=document)=>r.querySelector(s);
 const qa=(s,r=document)=>[...r.querySelectorAll(s)];
 const e=(tag,cls,text)=>{const x=document.createElement(tag);if(cls)x.className=cls;if(text!==undefined)x.textContent=text;return x};
 const b=(text,label,cls='')=>{const x=e('button',cls,text);x.type='button';if(label)x.setAttribute('aria-label',label);return x};
 const ib=(name,label,cls='')=>{const button=b('',label,cls);setIcon(button,name,label);return button};
 const event=(x,type)=>x.dispatchEvent(new Event(type,{bubbles:true}));
 const change=x=>{event(x,'input');event(x,'change')};
 const label=(x,fallback)=>x.getAttribute('aria-label')||x.labels?.[0]?.querySelector('span:not(.ui-visually-hidden)')?.textContent?.trim()||x.labels?.[0]?.childNodes[0]?.textContent?.trim()||fallback;
 let uid=0;
 const id=()=> 'infinite-ui-'+(++uid);
 const wrap=(x,cls)=>{const w=e('span',cls);x.before(w);w.append(x);return w};
 const conceal=x=>{x.classList.add('ui-native-hidden');x.tabIndex=-1;x.setAttribute('aria-hidden','true')};
 let active=null;
 const popup=(w,trigger,panel,onClose=()=>{})=>{
  const modal=panel instanceof HTMLDialogElement;panel.id=id();panel.hidden=true;trigger.setAttribute('aria-expanded','false');trigger.setAttribute('aria-controls',panel.id);
  const close=(focus=false)=>{if(panel.hidden)return;if(modal&&panel.open)panel.close();panel.hidden=true;trigger.setAttribute('aria-expanded','false');delete w.dataset.open;delete w.dataset.up;panel.style.transform='';panel.style.maxHeight='';if(active?.w===w)active=null;onClose();if(focus)trigger.focus()};
  const position=()=>{
   if(modal)return;
   delete w.dataset.up;panel.style.maxHeight='';panel.style.transform='';
   const r=trigger.getBoundingClientRect(),height=Math.min(panel.scrollHeight+14,400),below=innerHeight-r.bottom-12,above=r.top-12;
   if(below<height&&above>below)w.dataset.up='';
   panel.style.maxHeight=Math.max(100,Math.min(height,w.dataset.up!==undefined?above:below))+'px';
   const p=panel.getBoundingClientRect();const offset=p.left<8?8-p.left:p.right>innerWidth-8?innerWidth-8-p.right:0;
   if(offset)panel.style.transform='translateX('+offset+'px)';
  };
  const open=()=>{if(active&&active.w!==w)active.close();panel.hidden=false;w.dataset.open='';trigger.setAttribute('aria-expanded','true');active={w,close,position};if(modal)panel.showModal();else position();};
  const toggle=()=>panel.hidden?open():close();
  panel.addEventListener('click',ev=>{if(ev.target.closest('button'))ev.preventDefault()});
  if(modal){panel.addEventListener('cancel',ev=>{ev.preventDefault();close(true)});panel.addEventListener('click',ev=>{if(ev.target!==panel)return;const r=panel.getBoundingClientRect();if(ev.clientX<r.left||ev.clientX>r.right||ev.clientY<r.top||ev.clientY>r.bottom)close(true)})}
  panel.addEventListener('keydown',ev=>{if(ev.key==='Escape'){ev.preventDefault();close(true)}});
  return{open,close,toggle,position};
 };
 window.addEventListener('resize',()=>active?.position());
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
    const item=e('div','ui-option',o.textContent);item.id=id();item.append(svgIcon('check','ui-control-icon ui-option-check'));item.setAttribute('role','option');item.setAttribute('aria-disabled',String(!!disabled(i)));item.setAttribute('aria-selected',String(i===select.selectedIndex));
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
  const w=wrap(input,'ui-number');
  const down=ib('minus',t.decrease),up=ib('plus',t.increase);
  down.classList.add('ui-number-step');up.classList.add('ui-number-step');w.prepend(down);w.append(up);
  const sync=()=>{down.disabled=input.disabled||input.readOnly||(input.min!==''&&input.value!==''&&Number(input.value)<=Number(input.min));up.disabled=input.disabled||input.readOnly||(input.max!==''&&input.value!==''&&Number(input.value)>=Number(input.max))};
  function step(dir){try{if(dir>0)input.stepUp();else input.stepDown()}catch{const n=Number(input.value)||0;input.value=String(clamp(n+dir,input.min===''?-Infinity:Number(input.min),input.max===''?Infinity:Number(input.max)))}change(input);sync()}
  down.addEventListener('click',ev=>{ev.preventDefault();step(-1)});up.addEventListener('click',ev=>{ev.preventDefault();step(1)});
  input.addEventListener('input',sync);input.addEventListener('change',sync);input.form?.addEventListener('reset',()=>queueMicrotask(sync));new MutationObserver(sync).observe(input,{attributes:true,attributeFilter:['min','max','disabled','readonly','value']});sync();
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
 function isoWeek(date){const x=new Date(0);x.setUTCFullYear(date.getFullYear(),date.getMonth(),date.getDate());x.setUTCDate(x.getUTCDate()+4-(x.getUTCDay()||7));const year=x.getUTCFullYear();const start=new Date(0);start.setUTCFullYear(year,0,1);return String(year).padStart(4,'0')+'-W'+pad(Math.ceil(((x-start)/86400000+1)/7))}
 function weekDate(value){const m=value.match(/^(\d{4})-W(\d{2})$/);if(!m)return new Date();const jan=new Date(2000,0,4,12);jan.setFullYear(Number(m[1]),0,4);jan.setDate(jan.getDate()-(jan.getDay()+6)%7+(Number(m[2])-1)*7);return jan}
 function dateKey(d){return String(d.getFullYear()).padStart(4,'0')+'-'+pad(d.getMonth()+1)+'-'+pad(d.getDate())}
 function enhanceTemporal(input){
  if(input.dataset.uiEnhanced!==undefined||input.dataset.uiNative!==undefined)return;input.dataset.uiEnhanced='';
  const type=input.type,w=wrap(input,'ui-control'),shell=e('div','ui-temporal');w.append(shell);shell.append(input);
  const trigger=ib(type==='time'?'clock':'calendar',t.date);trigger.setAttribute('aria-haspopup','dialog');shell.append(trigger);
  const summary=e('small','ui-field-help');if(type==='month')w.append(summary);
  const panel=e('dialog','ui-popup ui-temporal-picker');panel.setAttribute('role','dialog');panel.setAttribute('aria-label',t.date);w.append(panel);
  const api=popup(w,trigger,panel);let selected=new Date(),view=new Date(),hour=0,minute=0,second=0;
  const hasTime=type==='time'||type==='datetime-local';
  const monthNames={
   en:'January February March April May June July August September October November December',
   uz:'Yanvar Fevral Mart Aprel May Iyun Iyul Avgust Sentabr Oktabr Noyabr Dekabr',
   ru:'Январь Февраль Март Апрель Май Июнь Июль Август Сентябрь Октябрь Ноябрь Декабрь',
   zh:'一月 二月 三月 四月 五月 六月 七月 八月 九月 十月 十一月 十二月',
   es:'enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre',
   hi:'जनवरी फ़रवरी मार्च अप्रैल मई जून जुलाई अगस्त सितंबर अक्टूबर नवंबर दिसंबर',
   ar:'يناير فبراير مارس أبريل مايو يونيو يوليو أغسطس سبتمبر أكتوبر نوفمبر ديسمبر',
   fr:'janvier février mars avril mai juin juillet août septembre octobre novembre décembre',
   pt:'janeiro fevereiro março abril maio junho julho agosto setembro outubro novembro dezembro',
   de:'Januar Februar März April Mai Juni Juli August September Oktober November Dezember'
  };
  const weekdays={en:'Mo Tu We Th Fr Sa Su',uz:'Du Se Ch Pa Ju Sh Ya',ru:'Пн Вт Ср Чт Пт Сб Вс',zh:'一 二 三 四 五 六 日',es:'Lu Ma Mi Ju Vi Sá Do',hi:'सो मं बु गु शु श र',ar:'اثن ثلا أرب خمي جمع سبت أحد',fr:'Lu Ma Me Je Ve Sa Di',pt:'Seg Ter Qua Qui Sex Sáb Dom',de:'Mo Di Mi Do Fr Sa So'};
  const monthName=d=>(monthNames[lang]||monthNames.en).split(' ')[d.getMonth()];
  const monthYear=d=>lang==='zh'?d.getFullYear()+'年'+monthName(d):monthName(d)+' '+d.getFullYear();
  let clockUnit=0;
  const date=(y,m,d)=>{const x=new Date(2000,0,1,12);x.setFullYear(y,m,d);return x};
  const hasSeconds=()=>input.step==='any'||(input.step!==''&&Number(input.step)<60)||/T?\d\d:\d\d:\d\d/.test(input.value);
  const sync=()=>{trigger.disabled=input.disabled||input.readOnly;if(type==='month'){const d=new Date(input.value+'-01T12:00:00');summary.textContent=input.value&&!Number.isNaN(d.getTime())?monthYear(d):''}};
  function load(){const now=new Date(),v=input.value;selected=type==='week'?weekDate(v):type==='time'?now:v?new Date(v.slice(0,10)+(type==='month'?'-01':'')+'T12:00:00'):now;if(Number.isNaN(selected.getTime()))selected=now;view=date(selected.getFullYear(),selected.getMonth(),1);const m=(type==='time'?v:v.split('T')[1]||'').match(/^(\d\d):(\d\d)(?::(\d\d))?/);hour=m?Number(m[1]):now.getHours();minute=m?Number(m[2]):now.getMinutes();second=m&&m[3]?Number(m[3]):0}
  function result(d=selected){const key=dateKey(d),time=pad(hour)+':'+pad(minute)+(hasSeconds()?':'+pad(second):'');return type==='time'?time:type==='datetime-local'?key+'T'+time:type==='month'?key.slice(0,7):type==='week'?isoWeek(d):key}
  function allowed(d){const value=result(d);if(type==='datetime-local'){const k=value.slice(0,10);return (!input.min||k>=input.min.slice(0,10))&&(!input.max||k<=input.max.slice(0,10))}const probe=input.cloneNode(false);probe.value=value;return !!probe.value&&!probe.validity.rangeUnderflow&&!probe.validity.rangeOverflow&&!probe.validity.stepMismatch}
  function commit(error){const prev=input.value;input.value=result();if(!input.value||!input.validity.valid){input.value=prev;error.hidden=false;error.textContent=t.invalidDate;return}change(input);sync();api.close(true)}
  function calendar(focusKey=''){
   panel.replaceChildren();const body=e('div','ui-picker-scroll');panel.append(body);
   if(type!=='time'){
    const nav=e('div','ui-picker-nav'),prev=ib('left',t.previous),next=ib('right',t.next),title=e('strong','',type==='month'?String(view.getFullYear()):monthYear(view));nav.append(prev,title,next);body.append(nav);
    prev.dataset.nav='prev';next.dataset.nav='next';
    const navigate=dir=>{const candidate=date(view.getFullYear(),view.getMonth()+dir*(type==='month'?12:1),1);if(candidate.getFullYear()>=1&&candidate.getFullYear()<=9999){view=candidate;calendar(dir<0?'prev':'next')}};
    prev.addEventListener('click',()=>navigate(-1));next.addEventListener('click',()=>navigate(1));
    const yearField=e('label','ui-field');const year=e('input');year.type='number';year.min='1';year.max='9999';year.value=String(view.getFullYear());year.setAttribute('aria-label',({uz:'Yil',ru:'Год',zh:'年份',es:'Año',hi:'वर्ष',ar:'السنة',fr:'Année',pt:'Ano',de:'Jahr'})[lang]||'Year');year.dataset.calendarYear='';yearField.append(year);body.append(yearField);year.addEventListener('change',()=>{const y=clamp(Math.trunc(Number(year.value)||view.getFullYear()),1,9999);view=date(y,view.getMonth(),1);calendar('year')});
    const grid=e('div',type==='month'?'ui-month-grid':'ui-calendar-grid');
    const appendDay=(d,txt,key)=>{const x=b(txt,key);x.dataset.dateKey=key;x.setAttribute('aria-pressed',String(type==='month'?dateKey(selected).slice(0,7)===dateKey(d).slice(0,7):type==='week'?isoWeek(d)===isoWeek(selected):dateKey(d)===dateKey(selected)));x.disabled=!allowed(d);if(dateKey(d)===dateKey(new Date()))x.dataset.today='';x.addEventListener('click',()=>{selected=d;calendar(key)});grid.append(x)};
    if(type==='month'){for(let i=0;i<12;i++){const d=date(view.getFullYear(),i,1);appendDay(d,monthName(d),dateKey(d).slice(0,7))}}
    else{
     for(let i=0;i<7;i++)grid.append(e('span','',(weekdays[lang]||weekdays.en).split(' ')[i]));
     const offset=(view.getDay()+6)%7,days=date(view.getFullYear(),view.getMonth()+1,0).getDate();for(let i=0;i<offset;i++)grid.append(e('span'));
     for(let day=1;day<=days;day++){const d=date(view.getFullYear(),view.getMonth(),day);appendDay(d,new Intl.NumberFormat(lang).format(day),type==='week'?isoWeek(d):dateKey(d))}
    }
    grid.addEventListener('keydown',ev=>{const buttons=qa('button:not(:disabled)',grid),i=buttons.indexOf(document.activeElement);if(i<0)return;const dir=root.dir==='rtl'?-1:1,cols=type==='month'?2:7;const step={ArrowLeft:-dir,ArrowRight:dir,ArrowUp:-cols,ArrowDown:cols,Home:-i,End:buttons.length-1-i}[ev.key];if(step!==undefined){ev.preventDefault();buttons[clamp(i+step,0,buttons.length-1)]?.focus()}});
    body.append(grid);
   }
   if(hasTime){
    const fields=e('div','ui-time-fields'),labels=[t.hours,t.minutes,t.seconds],limits=[23,59,59],count=hasSeconds()?3:2,inputs=[],tabs=[];
    const face=e('div','ui-clock-face'),hand=e('span','ui-clock-hand'),center=e('span','ui-clock-center'),marks=e('div','ui-clock-marks');face.append(hand,center,marks);face.setAttribute('role','group');
    const values=()=>[hour,minute,second];
    const set=(i,v)=>{v=clamp(Math.trunc(v)||0,0,limits[i]);if(i===0)hour=v;else if(i===1)minute=v;else second=v};
    function draw(){
     const v=values()[clockUnit],hours=clockUnit===0,angle=hours?(v%12)*30:v*6,inner=hours&&(v===0||v>12);hand.style.setProperty('--clock-angle',angle+'deg');hand.style.setProperty('--clock-length',inner?'27%':'40%');face.setAttribute('aria-label',labels[clockUnit]);marks.replaceChildren();
     tabs.forEach((x,i)=>x.setAttribute('aria-pressed',String(i===clockUnit)));
     const numbers=hours?[12,1,2,3,4,5,6,7,8,9,10,11,0,13,14,15,16,17,18,19,20,21,22,23]:Array.from({length:12},(_,i)=>i*5);
     for(const n of numbers){const a=(hours?(n%12)*30:n*6)*Math.PI/180,r=hours&&(n===0||n>12)?27:40;const mark=b(hours&&n>0?String(n):pad(n),labels[clockUnit]+' '+pad(n),'ui-clock-mark');mark.dataset.clockValue=String(n);mark.setAttribute('aria-pressed',String(n===v));mark.style.setProperty('--clock-x',(50+r*Math.sin(a))+'%');mark.style.setProperty('--clock-y',(50-r*Math.cos(a))+'%');mark.addEventListener('click',()=>{set(clockUnit,n);inputs[clockUnit].value=pad(n);if(clockUnit<count-1){clockUnit++;inputs[clockUnit].focus()}draw()});marks.append(mark)}
    }
    function point(ev){const r=face.getBoundingClientRect(),x=ev.clientX-r.left-r.width/2,y=ev.clientY-r.top-r.height/2,angle=(Math.atan2(x,-y)*180/Math.PI+360)%360;let n;if(clockUnit===0){const outer=Math.hypot(x,y)>r.width*.335;const h=Math.round(angle/30)%12;n=outer?(h||12):(h?h+12:0)}else n=Math.round(angle/6)%60;set(clockUnit,n);inputs[clockUnit].value=pad(n);draw()}
    face.addEventListener('pointerdown',ev=>{if(ev.target.closest('button')||ev.button!==0)return;face.setPointerCapture(ev.pointerId);point(ev)});face.addEventListener('pointermove',ev=>{if(face.hasPointerCapture(ev.pointerId))point(ev)});
    if(clockUnit>=count)clockUnit=0;
    for(let i=0;i<count;i++){const l=e('div','ui-clock-unit'),tab=b(labels[i],labels[i],'ui-clock-tab'),x=e('input');x.type='number';x.min='0';x.max=String(limits[i]);x.step='1';x.value=pad(values()[i]);x.setAttribute('aria-label',labels[i]);x.inputMode='numeric';x.dataset.uiNative='';tabs.push(tab);inputs.push(x);l.append(tab,x);tab.addEventListener('click',()=>{clockUnit=i;draw()});x.addEventListener('focus',()=>{clockUnit=i;draw()});x.addEventListener('input',()=>{if(x.value!==''){set(i,Number(x.value));draw()}});x.addEventListener('blur',()=>x.value=pad(values()[i]));fields.append(l)}
    body.append(fields,face);draw()
   }
   const error=e('p','ui-picker-error');error.hidden=true;error.setAttribute('role','alert');panel.append(error);
   const actions=e('div','ui-picker-actions'),today=b(t.today),clear=b(t.clear),cancel=b(t.cancel),done=b(t.apply,null,'ui-primary');
   today.addEventListener('click',()=>{selected=new Date();view=date(selected.getFullYear(),selected.getMonth(),1);hour=selected.getHours();minute=selected.getMinutes();second=selected.getSeconds();calendar('today')});today.dataset.nav='today';
   clear.disabled=input.required;clear.addEventListener('click',()=>{input.value='';change(input);sync();api.close(true)});
   cancel.addEventListener('click',()=>api.close(true));done.addEventListener('click',()=>commit(error));actions.append(today,clear,cancel,done);panel.append(actions);
   if(!panel.hidden){api.position();const target=focusKey==='year'?q('[data-calendar-year]',panel):qa('[data-nav],[data-date-key]',panel).find(el=>el.dataset.nav===focusKey||el.dataset.dateKey===focusKey);target?.focus()}
  }
  input.addEventListener('input',sync);input.addEventListener('change',sync);input.form?.addEventListener('reset',()=>queueMicrotask(sync));new MutationObserver(sync).observe(input,{attributes:true,attributeFilter:['disabled','readonly','min','max','step']});sync();
  trigger.addEventListener('click',ev=>{ev.preventDefault();if(panel.hidden){load();clockUnit=0;calendar();api.open();(q('button[aria-pressed=true]:not(:disabled)',panel)||q('button:not(:disabled)',panel))?.focus()}else api.close()});
 }
 function timeText(seconds){if(!Number.isFinite(seconds))return '0:00';const n=Math.max(0,Math.floor(seconds));return Math.floor(n/60)+':'+pad(n%60)}
 function enhanceMedia(card){
  const media=q('audio,video',card);if(!media||card.dataset.uiEnhanced!==undefined)return;card.dataset.uiEnhanced='';
  const controls=e('div','ui-media-controls'),timeline=e('div','ui-media-timeline'),buttons=e('div','ui-media-buttons');
  const seek=e('input');seek.type='range';seek.min='0';seek.max='1';seek.step='.05';seek.value='0';seek.setAttribute('aria-label',t.seek);seek.disabled=true;
  const duration=e('output','', '0:00 / 0:00');timeline.append(seek,duration);enhanceRange(seek);
  const play=ib('play',t.play,'ui-primary'),mute=ib('volume',t.mute),volume=e('input');volume.type='range';volume.min='0';volume.max='1';volume.step='.05';volume.value='1';volume.setAttribute('aria-label',t.volume);enhanceRange(volume);
  const speed=e('select');speed.setAttribute('aria-label',t.speed);for(const rate of [.5,1,1.25,1.5,2]){const o=e('option','',rate+'×');o.value=String(rate);o.selected=rate===1;speed.append(o)}
  const status=e('span','ui-muted');status.setAttribute('role','status');buttons.append(play,mute,volume,speed);
  if(media.tagName==='VIDEO'){const full=ib('fullscreen',t.fullscreen);full.disabled=!card.requestFullscreen;full.addEventListener('click',()=>{if(document.fullscreenElement===card)document.exitFullscreen?.().catch(()=>{});else card.requestFullscreen?.().catch(()=>{status.textContent=t.mediaError})});document.addEventListener('fullscreenchange',()=>setIcon(full,document.fullscreenElement===card?'shrink':'fullscreen',document.fullscreenElement===card?t.exitFullscreen:t.fullscreen));buttons.append(full)}
  controls.append(timeline,buttons,status);card.append(controls);enhanceSelect(speed);media.controls=false;
  const sync=()=>{const finite=Number.isFinite(media.duration)&&media.duration>0;seek.disabled=!finite;if(finite){seek.max=String(media.duration);seek.value=String(media.currentTime);range(seek)}duration.value=timeText(media.currentTime)+' / '+timeText(media.duration);setIcon(play,media.paused?'play':'pause',media.paused?t.play:t.pause);setIcon(mute,media.muted?'muted':'volume',media.muted?t.unmute:t.mute);volume.value=String(media.volume);range(volume);speed.value=String(media.playbackRate);event(speed,'input')};
  play.addEventListener('click',async()=>{if(media.paused){try{await media.play();status.textContent=''}catch{status.textContent=t.mediaError}}else media.pause()});
  seek.addEventListener('input',()=>{if(Number.isFinite(media.duration))media.currentTime=Number(seek.value);sync()});mute.addEventListener('click',()=>{media.muted=!media.muted});volume.addEventListener('input',()=>{media.volume=Number(volume.value);if(media.volume>0)media.muted=false});speed.addEventListener('change',()=>{media.playbackRate=Number(speed.value)});
  for(const name of ['loadedmetadata','durationchange','timeupdate','play','pause','ended','volumechange','ratechange'])media.addEventListener(name,sync);
  media.addEventListener('error',()=>{status.textContent=t.mediaError;play.disabled=true});sync()
 }
 function setupChat(chat){
  const log=q('[data-chat-log]',chat),form=q('form',chat);if(!form)return;const input=q('textarea',form),file=q('[data-chat-file]',form),attach=q('[data-chat-attach]',form),mic=q('[data-chat-mic]',form),send=q('[type=submit]',form),preview=q('[data-chat-preview]',form),status=q('[data-chat-status]',form);
  if(!log||!form||!input||!file||!attach||!mic||!send||!preview||!status)return;
  const MAX=8*1024*1024,urls=new Set();let pending=[],voice=null,recorder=null,stream=null,stopTimer=null,recordEpoch=0,disposed=false,waiting=false;
  const objectURL=blob=>{const url=URL.createObjectURL(blob);urls.add(url);return url};
  const revoke=url=>{if(url){URL.revokeObjectURL(url);urls.delete(url)}};
  setIcon(attach,'plus',t.attach);setIcon(mic,'mic',t.record);setIcon(send,'send',t.send);
  const feedback=text=>{status.textContent=text};
  const resize=()=>{input.style.height='auto';input.style.height=Math.min(180,Math.max(62,input.scrollHeight))+'px'};
  const sync=()=>{send.disabled=waiting||recorder?.state==='recording'||(!input.value.trim()&&!pending.length&&!voice);resize()};
  const render=()=>{
   preview.replaceChildren();
   for(const [index,f] of pending.entries()){
    const row=e('div','ui-chat-attachment'),remove=ib('close',t.remove+' '+f.name);row.append(svgIcon('file'),e('span','',f.name+' · '+Math.max(1,Math.ceil(f.size/1024))+' KiB'),remove);remove.addEventListener('click',()=>{pending.splice(index,1);render();sync()});preview.append(row)
   }
   if(voice){const row=e('div','ui-chat-attachment'),player=e('audio');player.controls=true;player.preload='metadata';player.src=voice.url;player.setAttribute('aria-label',t.voice);const remove=ib('close',t.remove+' '+t.voice);remove.addEventListener('click',()=>{revoke(voice.url);voice=null;render();sync()});row.append(player,remove);preview.append(row)}
   preview.hidden=!preview.childElementCount;sync()
  };
  attach.addEventListener('click',()=>file.click());
  file.addEventListener('change',()=>{let refused=false;for(const f of file.files){if(pending.length>=5||f.size>MAX){refused=true;continue}pending.push(f)}file.value='';feedback(refused?t.fileLimit:t.localFiles);render()});
  const releaseStream=()=>{clearTimeout(stopTimer);stopTimer=null;stream?.getTracks().forEach(track=>track.stop());stream=null};
  const stop=()=>{if(recorder&&recorder.state==='recording'){try{recorder.stop()}catch{releaseStream();recorder=null;delete mic.dataset.recording;setIcon(mic,'mic',t.record);sync()}}};
  mic.addEventListener('click',async()=>{
   if(recorder?.state==='recording'){stop();return}
   if(waiting)return;
   if(!window.isSecureContext||!navigator.mediaDevices?.getUserMedia||!window.MediaRecorder){feedback(t.micError);return}
   waiting=true;mic.disabled=true;feedback('');sync();const epoch=++recordEpoch;
   try{
    const acquired=await navigator.mediaDevices.getUserMedia({audio:true});
    if(disposed||epoch!==recordEpoch){acquired.getTracks().forEach(track=>track.stop());return}
    stream=acquired;const chunks=[];let bytes=0,tooLarge=false;const current=new MediaRecorder(stream);recorder=current;
    current.addEventListener('dataavailable',ev=>{if(!ev.data.size)return;bytes+=ev.data.size;if(bytes>MAX){tooLarge=true;stop()}else chunks.push(ev.data)});
    current.addEventListener('error',()=>{tooLarge=true;feedback(t.micError);stop()});
    current.addEventListener('stop',()=>{
     releaseStream();recorder=null;delete mic.dataset.recording;setIcon(mic,'mic',t.record);
     if(!disposed&&!tooLarge&&chunks.length){if(voice)revoke(voice.url);const blob=new Blob(chunks,{type:current.mimeType||'audio/webm'});voice={url:objectURL(blob),size:blob.size};feedback(t.localFiles)}
     else if(tooLarge)feedback(t.fileLimit);
     render();
    },{once:true});
    current.start(250);mic.dataset.recording='';setIcon(mic,'stop',t.stopRecording);feedback(t.recording);stopTimer=setTimeout(stop,60000)
   }catch{releaseStream();recorder=null;feedback(t.micError);setIcon(mic,'mic',t.record)}
   finally{waiting=false;mic.disabled=false;sync()}
  });
  input.addEventListener('input',sync);
  input.addEventListener('keydown',ev=>{if(ev.key==='Enter'&&!ev.shiftKey&&!ev.isComposing){ev.preventDefault();if(!send.disabled)form.requestSubmit()}});
  const bubble=(text,self=false)=>{
   const x=e('div','ui-chat-bubble');if(self)x.dataset.self='true';if(text)x.append(document.createTextNode(text));const clock=e('time','ui-chat-time',new Intl.DateTimeFormat(lang,{hour:'2-digit',minute:'2-digit'}).format(new Date()));clock.dateTime=new Date().toISOString();x.append(clock);return x
  };
  const trimMessages=()=>{while(log.children.length>50){const old=log.firstElementChild;qa('[data-object-url]',old).forEach(x=>revoke(x.dataset.objectUrl));old.remove()}};
  form.addEventListener('submit',ev=>{
   ev.preventDefault();if(send.disabled)return;const value=input.value.trim();const msg=bubble(value,true);const time=q('time',msg);
   for(const f of pending){const a=e('a','ui-chat-file-preview',f.name);a.href=objectURL(f);a.download=f.name;a.dataset.objectUrl=a.href;msg.insertBefore(a,time);msg.insertBefore(e('br'),time)}
   if(voice){const audio=e('audio');audio.controls=true;audio.preload='metadata';audio.src=voice.url;audio.dataset.objectUrl=voice.url;audio.setAttribute('aria-label',t.voice);msg.insertBefore(audio,time);voice=null}
   log.append(msg,bubble(t.echo+': '+(value||t.localFiles)));pending=[];input.value='';feedback('');render();trimMessages();log.scrollTop=log.scrollHeight;input.focus()
  });
  window.addEventListener('pagehide',()=>{disposed=true;recordEpoch++;stop();releaseStream();for(const url of urls)URL.revokeObjectURL(url);urls.clear()},{once:true});render()
 }
 function addInputTools(){
  qa('[data-ui-password]').forEach(shell=>{const input=q('input',shell),toggle=q('button',shell);if(!input||!toggle)return;setIcon(toggle,'eye',t.showPassword);toggle.addEventListener('click',()=>{const show=input.type==='password';input.type=show?'text':'password';setIcon(toggle,show?'eyeOff':'eye',show?t.hidePassword:t.showPassword);toggle.setAttribute('aria-pressed',String(show))})});
  qa('[data-ui-clear]').forEach(shell=>{const input=q('input',shell),clear=q('button',shell);if(!input||!clear)return;setIcon(clear,'close',t.clear);const sync=()=>clear.disabled=!input.value||input.disabled||input.readOnly;input.addEventListener('input',sync);clear.addEventListener('click',()=>{input.value='';change(input);input.focus()});sync()});
  qa('[data-ui-counter]').forEach(group=>{const input=q('textarea,input',group),out=q('[data-counter]',group);if(!input||!out)return;const sync=()=>out.textContent=input.value.length+' / '+input.maxLength;input.addEventListener('input',sync);input.form?.addEventListener('reset',()=>queueMicrotask(sync));sync()})
 }
 function extraPatterns(){
  qa('[data-ui-dialog]').forEach(group=>{const dialog=q('dialog',group),open=q('[data-dialog-open]',group);if(dialog&&open)open.addEventListener('click',()=>{if(!dialog.open)dialog.showModal()})});
  qa('[data-ui-legacy-action]').forEach(group=>{const out=q('[data-legacy-output]',group);qa('[data-legacy-action]',group).forEach(btn=>btn.addEventListener('click',()=>{if(out)out.value=btn.dataset.legacyAction}))});
  qa('[data-ui-legacy-search]').forEach(group=>{const input=q('input',group);input?.addEventListener('input',()=>{const term=input.value.trim().toLocaleLowerCase(lang);qa('li',group).forEach(li=>li.hidden=!li.textContent.toLocaleLowerCase(lang).includes(term))})});
  const paint=()=>qa('[data-ui-vector]').forEach(canvas=>{const ctx=canvas.getContext('2d');if(!ctx)return;const css=getComputedStyle(root),w=canvas.width,h=canvas.height;ctx.clearRect(0,0,w,h);ctx.fillStyle=css.getPropertyValue('--ui-code-bg');ctx.fillRect(0,0,w,h);ctx.strokeStyle=css.getPropertyValue('--ui-accent');ctx.lineWidth=6;ctx.lineCap='round';ctx.beginPath();ctx.moveTo(w/2,h/2);ctx.bezierCurveTo(w*.36,h*.02,w*.12,h*.05,w*.12,h*.5);ctx.bezierCurveTo(w*.12,h*.95,w*.36,h*.98,w*.5,h*.5);ctx.bezierCurveTo(w*.64,h*.02,w*.88,h*.05,w*.88,h*.5);ctx.bezierCurveTo(w*.88,h*.95,w*.64,h*.98,w*.5,h*.5);ctx.stroke()});
  paint();new MutationObserver(paint).observe(root,{attributes:true,attributeFilter:['data-theme']});matchMedia('(prefers-color-scheme: dark)').addEventListener?.('change',paint);
  qa('[data-ui-tabs]').forEach(group=>{
   const list=q('[role=tablist]',group),tabs=qa('[role=tab]',group),panels=qa('[role=tabpanel]',group);if(!list||tabs.length!==panels.length)return;
   const select=(i,focus=false)=>{tabs.forEach((tab,j)=>{tab.setAttribute('aria-selected',String(i===j));tab.tabIndex=i===j?0:-1;panels[j].hidden=i!==j});if(focus)tabs[i].focus()};
   tabs.forEach((tab,i)=>{tab.id=id();panels[i].id=id();tab.setAttribute('aria-controls',panels[i].id);panels[i].setAttribute('aria-labelledby',tab.id);tab.addEventListener('click',()=>select(i));tab.addEventListener('keydown',ev=>{const dir=root.dir==='rtl'?-1:1;const next={ArrowLeft:(i-dir+tabs.length)%tabs.length,ArrowRight:(i+dir+tabs.length)%tabs.length,Home:0,End:tabs.length-1}[ev.key];if(next!==undefined){ev.preventDefault();select(next,true)}})});select(0)
  });
  qa('[data-ui-pagination]').forEach(group=>{const out=q('output',group),buttons=qa('[data-page]',group);buttons.forEach(btn=>btn.addEventListener('click',()=>{buttons.forEach(x=>{if(x===btn)x.setAttribute('aria-current','page');else x.removeAttribute('aria-current')});out.value=btn.dataset.page}))});
  qa('[data-ui-dropzone]').forEach(group=>{const f=q('input[type=file]',group),out=q('output',group);if(!f||!out)return;const show=files=>out.textContent=[...files].map(file=>file.name).join(', ')||t.localFiles;f.addEventListener('change',()=>show(f.files));group.addEventListener('dragover',ev=>{if(ev.dataTransfer?.types.includes('Files')){ev.preventDefault();group.dataset.drag=''}});group.addEventListener('dragleave',()=>delete group.dataset.drag);group.addEventListener('drop',ev=>{ev.preventDefault();delete group.dataset.drag;show(ev.dataTransfer.files)})});
 }
 function componentKit(){
  const announce=(node,value)=>{const out=q('[data-x-output]',node.closest('[data-x-demo]')||node);if(out)out.textContent=value};
  const name=btn=>btn.textContent.trim()||btn.getAttribute('aria-label')||'';
  const menuClose=(menu,focus=false)=>{const trigger=q('[data-x-menu-trigger]',menu),panel=q('.ui-x-menu-panel',menu);if(!trigger||!panel)return;panel.hidden=true;trigger.setAttribute('aria-expanded','false');if(focus)trigger.focus()};
  const menus=qa('[data-x-menu]');
  for(const menu of menus){const trigger=q('[data-x-menu-trigger]',menu),panel=q('.ui-x-menu-panel',menu),items=qa('[data-x-menu-item]',menu);if(!trigger||!panel)continue;if(!trigger.textContent.trim()&&!trigger.hasAttribute('aria-label'))trigger.setAttribute('aria-label',t.open);
   const open=()=>{menus.filter(x=>x!==menu).forEach(x=>menuClose(x));panel.hidden=false;trigger.setAttribute('aria-expanded','true');panel.style.insetInlineStart='';panel.style.insetInlineEnd='';const r=panel.getBoundingClientRect();if((root.dir==='rtl'&&r.left<8)||(root.dir!=='rtl'&&r.right>innerWidth-8)){panel.style.insetInlineStart='auto';panel.style.insetInlineEnd='0'}items[0]?.focus()};
   trigger.addEventListener('click',()=>panel.hidden?open():menuClose(menu,true));
   trigger.addEventListener('keydown',ev=>{if(ev.key==='ArrowDown'){ev.preventDefault();open()}});
   panel.addEventListener('keydown',ev=>{const at=items.indexOf(document.activeElement);if(ev.key==='Escape'){ev.preventDefault();menuClose(menu,true)}else if(['ArrowDown','ArrowUp','Home','End'].includes(ev.key)){ev.preventDefault();const next=ev.key==='Home'?0:ev.key==='End'?items.length-1:(at+(ev.key==='ArrowDown'?1:-1)+items.length)%items.length;items[next]?.focus()}else if(ev.key==='Tab')menuClose(menu)});
   for(const item of items)item.addEventListener('click',()=>{announce(menu,name(item));menuClose(menu,true)})
  }
  document.addEventListener('pointerdown',ev=>menus.forEach(x=>{if(!x.contains(ev.target))menuClose(x)}));
  document.addEventListener('focusin',ev=>menus.forEach(x=>{if(!x.contains(ev.target))menuClose(x)}));
  qa('[data-x-group]').forEach(group=>{const choices=qa('[data-x-option]',group);function choose(selected){choices.forEach(x=>x.setAttribute('aria-pressed',String(x===selected)));announce(group,name(selected))}
   choices.forEach((x,i)=>{x.addEventListener('click',()=>choose(x));x.addEventListener('keydown',ev=>{const dir=root.dir==='rtl'?-1:1,next={ArrowRight:dir,ArrowLeft:-dir,ArrowDown:1,ArrowUp:-1}[ev.key];if(next===undefined)return;ev.preventDefault();const target=choices[(i+next+choices.length)%choices.length];choose(target);target.focus()})})
  });
  qa('[data-x-action]').forEach(btn=>btn.addEventListener('click',()=>announce(btn,name(btn))));
  qa('[data-x-toggle]').forEach(btn=>btn.addEventListener('click',()=>{const pressed=btn.getAttribute('aria-pressed')!=='true';btn.setAttribute('aria-pressed',String(pressed));announce(btn,pressed?name(btn):t.clear)}));
  qa('[data-x-remove]').forEach(btn=>btn.addEventListener('click',()=>{announce(btn,t.remove);const chip=btn.closest('.ui-x-input-chip');const next=chip?.previousElementSibling;chip?.remove();next?.focus()}));
  qa('[data-x-open]').forEach(btn=>{const dlg=q('dialog',btn.closest('[data-x-demo]'));if(!dlg)return;btn.addEventListener('click',()=>{if(!dlg.open){dlg.returnValue='';dlg.showModal()}});dlg.addEventListener('close',()=>{if(dlg.returnValue&&dlg.returnValue!=='cancel')announce(btn,dlg.returnValue);btn.focus()});dlg.addEventListener('click',ev=>{if(ev.target!==dlg)return;const r=dlg.getBoundingClientRect();if(ev.clientX<r.left||ev.clientX>r.right||ev.clientY<r.top||ev.clientY>r.bottom)dlg.close('cancel')})});
  qa('[data-x-carousel]').forEach(carousel=>{const slides=qa('[data-x-slide]',carousel),dots=qa('[data-x-dot]',carousel),out=q('[data-x-carousel-output]',carousel);let index=0;const set=i=>{index=(i+slides.length)%slides.length;slides.forEach((s,j)=>s.hidden=j!==index);dots.forEach((d,j)=>d.setAttribute('aria-current',String(j===index)));out.textContent=(index+1)+' / '+slides.length};
   q('[data-x-prev]',carousel)?.addEventListener('click',()=>set(index-1));q('[data-x-next]',carousel)?.addEventListener('click',()=>set(index+1));dots.forEach((x,i)=>x.addEventListener('click',()=>set(i)));carousel.addEventListener('keydown',ev=>{if(!['ArrowLeft','ArrowRight'].includes(ev.key))return;ev.preventDefault();const dir=root.dir==='rtl'?-1:1;set(index+(ev.key==='ArrowRight'?dir:-dir))});let start=0;carousel.addEventListener('touchstart',ev=>start=ev.changedTouches[0].clientX,{passive:true});carousel.addEventListener('touchend',ev=>{const dx=ev.changedTouches[0].clientX-start;if(Math.abs(dx)>55)set(index+(dx<0?1:-1)*(root.dir==='rtl'?-1:1))},{passive:true})
  });
  qa('[data-x-search]').forEach(g=>{const input=q('input',g),items=qa('[data-x-search-item]',g),empty=q('[data-x-empty]',g);input?.addEventListener('input',()=>{const term=input.value.trim().toLocaleLowerCase(lang);items.forEach(x=>x.hidden=!x.textContent.toLocaleLowerCase(lang).includes(term));empty.hidden=items.some(x=>!x.hidden)})});
  qa('[data-x-range]').forEach(g=>{const inputs=qa('[data-x-range-input]',g),out=q('[data-x-range-output]',g);inputs.forEach((x,i)=>x.addEventListener('input',()=>{if(inputs.length===2&&Number(inputs[0].value)>Number(inputs[1].value)){x.value=inputs[1-i].value;range(x)}out.value=inputs.map(x=>x.value).join(' – ')}))});
  qa('[data-x-loading-toggle]').forEach(btn=>{const loaders=q('[data-x-loaders]',btn.closest('[data-x-demo]'));btn.textContent=btn.dataset.stop;btn.addEventListener('click',()=>{const running=loaders.getAttribute('aria-busy')!=='true';loaders.setAttribute('aria-busy',String(running));btn.setAttribute('aria-pressed',String(running));btn.textContent=running?btn.dataset.stop:btn.dataset.start})});
  qa('[data-x-snackbar]').forEach(btn=>{const g=btn.closest('[data-x-demo]'),snack=q('.ui-x-snackbar',g);let timer;const hide=()=>{clearTimeout(timer);snack.hidden=true};const schedule=()=>{clearTimeout(timer);timer=setTimeout(hide,6000)};btn.addEventListener('click',()=>{snack.hidden=false;announce(btn,'');schedule()});q('[data-x-dismiss]',snack)?.addEventListener('click',()=>{hide();btn.focus()});q('[data-x-undo]',snack)?.addEventListener('click',ev=>{announce(btn,name(ev.currentTarget));hide();btn.focus()});snack.addEventListener('mouseenter',()=>clearTimeout(timer));snack.addEventListener('mouseleave',schedule);snack.addEventListener('focusin',()=>clearTimeout(timer));snack.addEventListener('focusout',ev=>{if(!snack.contains(ev.relatedTarget))schedule()})});
  qa('.ui-x-tooltip').forEach(g=>{const tooltip=q('[role=tooltip]',g),btn=q('button',g);tooltip.id=id();btn.setAttribute('aria-describedby',tooltip.id);btn.addEventListener('keydown',ev=>{if(ev.key==='Escape'){btn.blur()}})});
 }
 function motionExamples(){
  qa('[data-ui-animation]').forEach(group=>{
   const replay=q('[data-motion-replay]',group),pause=q('[data-motion-pause]',group),shapes=qa('[data-motion]',group),reduce=matchMedia('(prefers-reduced-motion: reduce)');
   if(!replay||!pause)return;
   const set=paused=>{group.toggleAttribute('data-paused',paused);pause.setAttribute('aria-pressed',String(paused));pause.textContent=paused?pause.dataset.resume:pause.dataset.pause};
   replay.addEventListener('click',()=>{if(reduce.matches)return;set(false);shapes.forEach(shape=>{for(const a of shape.getAnimations()){a.currentTime=0;a.play()}})});
   pause.addEventListener('click',()=>{if(!reduce.matches)set(!group.hasAttribute('data-paused'))});
   const respect=()=>{replay.disabled=reduce.matches;pause.disabled=reduce.matches;if(reduce.matches)set(true);else set(false)};
   reduce.addEventListener?.('change',respect);respect()
  })
 }
 function extras(){
  qa('[data-ui-chat]').forEach(setupChat);addInputTools();extraPatterns();
  qa('[data-show-toast]').forEach(trigger=>{const container=q('[data-toast-target]',trigger.closest('.ui-card')||trigger.parentElement);let timer;trigger.addEventListener('click',()=>{if(!container)return;clearTimeout(timer);const toast=e('div','ui-toast'),dismiss=ib('close',t.close);toast.append(e('span','',t.toast),dismiss);container.replaceChildren(toast);const clear=()=>{container.replaceChildren();clearTimeout(timer)};dismiss.addEventListener('click',clear);timer=setTimeout(clear,5000)})});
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
 qa('[data-ui-tree]').forEach(tree=>{
  const leaves=qa('[data-tree-file]',tree),out=q('output',tree);
  leaves.forEach(leaf=>leaf.addEventListener('click',()=>{leaves.forEach(other=>other.setAttribute('aria-pressed',String(other===leaf)));out.value=leaf.dataset.treeFile}));
 });
 qa('[data-ui-workflow]').forEach(workflow=>{
  const steps=qa('.ui-workflow-steps li',workflow),prev=q('[data-workflow-prev]',workflow),next=q('[data-workflow-next]',workflow),reset=q('[data-workflow-reset]',workflow),out=q('output',workflow),bar=q('progress',workflow);let index=0;
  const render=()=>{steps.forEach((step,i)=>{step.toggleAttribute('data-done',i<index);if(i===index)step.setAttribute('aria-current','step');else step.removeAttribute('aria-current')});prev.disabled=index===0;next.disabled=index===steps.length;bar.value=index;out.value=index===steps.length?workflow.dataset.complete:(index+1)+' / '+steps.length+' · '+steps[index].lastElementChild.textContent};
  prev.addEventListener('click',()=>{index=Math.max(0,index-1);render()});next.addEventListener('click',()=>{index=Math.min(steps.length,index+1);render()});reset.addEventListener('click',()=>{index=0;render()});render();
 });
 extras();componentKit();motionExamples();
})();
