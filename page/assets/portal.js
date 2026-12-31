(() => {
 const $=(sel,root=document)=>root.querySelector(sel);
 const lang=$('#site-language');
 lang?.addEventListener('change',()=>{const option=lang.selectedOptions[0];if(option)location.assign(option.value);});
 const theme=$('#site-theme');
 if(theme){
  theme.value=document.documentElement.dataset.theme||'system';
  theme.addEventListener('change',()=>{
   const val=theme.value;
   if(val==='dark'||val==='light')document.documentElement.dataset.theme=val;
   else delete document.documentElement.dataset.theme;
   try{localStorage.setItem('infinite-theme',val)}catch{}
   drawPreviews();
  });
 }
 document.querySelectorAll('[data-copy]').forEach(button=>{
  const caption=$('span',button);const original=caption.textContent;let timer;
  button.addEventListener('click',async()=>{
   const code=button.closest('.code')?.querySelector('code');if(!code)return;
   let success=false;
   try{await navigator.clipboard.writeText(code.textContent);success=true}catch{
    const field=document.createElement('textarea');field.value=code.textContent;field.style.cssText='position:fixed;left:-9999px';document.body.append(field);field.select();
    try{success=document.execCommand('copy')}catch{}finally{field.remove();button.focus()}
   }
   if(success){caption.textContent=button.dataset.copied;button.setAttribute('aria-label',button.dataset.copied);clearTimeout(timer);timer=setTimeout(()=>{caption.textContent=original;button.setAttribute('aria-label',original)},1600)}
  });
 });
 const search=$('#lib-search');
 if(search){
  const cards=[...document.querySelectorAll('[data-library]')];
  search.addEventListener('input',()=>{const q=search.value.trim().toLocaleLowerCase();let count=0;cards.forEach(c=>{c.hidden=!c.dataset.library.toLocaleLowerCase().includes(q);if(!c.hidden)count++});$('#lib-count').value=String(count);$('#lib-empty').hidden=count!==0});
 }
 const legacyFilter=$('#legacy-search');
 if(legacyFilter){
  const cards=[...document.querySelectorAll('.legacy-gallery>.ui-card')],count=$('#legacy-count'),empty=$('#legacy-empty');
  function filterLegacy(){const term=legacyFilter.value.trim().toLocaleLowerCase().replace(/[<>]/g,'');const tags=new Set();for(const card of cards){let visible=0;for(const row of card.querySelectorAll('[data-legacy-tags]')){const names=row.dataset.legacyTags.split(' ');const match=names.some(name=>name.includes(term));row.hidden=!match;if(match){visible++;names.filter(name=>name.includes(term)).forEach(name=>tags.add(name))}}card.hidden=!visible}count.value=String(tags.size);empty.hidden=tags.size!==0}
  legacyFilter.addEventListener('input',filterLegacy);filterLegacy()
 }
 const shell=$('.site-shell'),toggle=$('[data-sidebar-toggle]'),resize=$('[data-sidebar-resize]'),reset=$('[data-sidebar-reset]');
 if(shell&&toggle&&resize){
  let width=224,collapsed=false,drag=null;
  const clamp=n=>Math.max(168,Math.min(360,Math.round(n)));
  try{const saved=localStorage.getItem('infinite-sidebar-width');if(saved!==null&&Number.isFinite(Number(saved)))width=clamp(Number(saved));collapsed=localStorage.getItem('infinite-sidebar-collapsed')==='true'}catch{}
  const apply=(persist=false)=>{shell.style.setProperty('--sidebar',width+'px');shell.toggleAttribute('data-collapsed',collapsed);toggle.setAttribute('aria-expanded',String(!collapsed));const caption=collapsed?toggle.dataset.expand:toggle.dataset.collapse;toggle.setAttribute('aria-label',caption);toggle.title=caption;resize.setAttribute('aria-valuenow',String(width));if(persist){try{localStorage.setItem('infinite-sidebar-width',String(width));localStorage.setItem('infinite-sidebar-collapsed',String(collapsed))}catch{}}};
  toggle.addEventListener('click',()=>{collapsed=!collapsed;apply(true)});
  reset?.addEventListener('click',()=>{width=224;collapsed=false;apply(true)});
  const direction=()=>document.documentElement.dir==='rtl'?-1:1;
  resize.addEventListener('pointerdown',ev=>{if(ev.button!==0||collapsed)return;drag={start:ev.clientX,width,id:ev.pointerId};resize.setPointerCapture(ev.pointerId);resize.dataset.drag='';ev.preventDefault()});
  resize.addEventListener('pointermove',ev=>{if(!drag||drag.id!==ev.pointerId)return;width=clamp(drag.width+(ev.clientX-drag.start)*direction());apply()});
  const finish=ev=>{if(drag?.id===ev.pointerId){drag=null;delete resize.dataset.drag;apply(true)}};
  for(const event of ['pointerup','pointercancel','lostpointercapture'])resize.addEventListener(event,finish);
  resize.addEventListener('keydown',ev=>{const delta=ev.shiftKey?32:12;if(ev.key==='ArrowLeft'||ev.key==='ArrowRight')width=clamp(width+(ev.key==='ArrowRight'?delta:-delta)*direction());else if(ev.key==='Home')width=168;else if(ev.key==='End')width=360;else if(ev.key==='Enter'){width=224}else return;ev.preventDefault();apply(true)});
  apply()
 }
 $('[data-open-dialog]')?.addEventListener('click',()=>$('#ui-dialog').showModal());
 document.querySelectorAll('[data-demo-action]').forEach(b=>b.addEventListener('click',()=>{$('[data-demo-status]').textContent=b.textContent.trim()+' ✓'}));
 $('[data-demo-range]')?.addEventListener('input',e=>{$('[data-range-output]').value=e.target.value});
 $('[data-demo-form]')?.addEventListener('submit',e=>{e.preventDefault();$('[data-form-status]').value='✓'});
 $('[data-demo-form]')?.addEventListener('reset',()=>{$('[data-form-status]').value=''});
 function drawCanvas(){
  const canvas=$('[data-demo-canvas]');if(!canvas)return;const ctx=canvas.getContext('2d');if(!ctx)return;
  const s=getComputedStyle(document.documentElement);
  ctx.fillStyle=s.getPropertyValue('--ui-code-bg').trim();ctx.fillRect(0,0,canvas.width,canvas.height);
  ctx.save();ctx.scale(canvas.width/280,canvas.height/100);
  ctx.strokeStyle=s.getPropertyValue('--ui-accent').trim();ctx.lineWidth=8;ctx.lineCap='round';
  ctx.beginPath();ctx.moveTo(140,50);ctx.bezierCurveTo(100,0,47,8,47,50);ctx.bezierCurveTo(47,92,100,100,140,50);ctx.bezierCurveTo(180,0,233,8,233,50);ctx.bezierCurveTo(233,92,180,100,140,50);ctx.stroke();ctx.restore();
 }
 function drawPreviews(){
  drawCanvas();
  const frame=$('[data-demo-frame]');if(!frame)return;
  const s=getComputedStyle(document.documentElement),token=k=>s.getPropertyValue('--ui-'+k).trim();
  frame.srcdoc='<html><head><meta name="viewport" content="width=device-width, initial-scale=1"><style>html{color-scheme:'+s.colorScheme+'}body{margin:0;height:100vh;display:grid;place-content:center;text-align:center;background:'+token('code-bg')+';color:'+token('text')+';font:600 16px system-ui}strong{font-size:42px;line-height:1.1}small{color:'+token('muted')+';font:12px monospace}</style></head><body><strong>∞</strong><small>INFINITE · iframe</small></body></html>';
 }
 drawPreviews();
 matchMedia('(prefers-color-scheme: dark)').addEventListener?.('change',drawPreviews);
})();
