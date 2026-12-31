(() => {
  'use strict';
  const $=id=>document.getElementById(id);
  let token=location.hash.slice(1);
  try { if(token) sessionStorage.setItem('infinite-setup-token',token);else token=sessionStorage.getItem('infinite-setup-token')||''; } catch {}
  if(!/^[0-9a-f]{64}$/.test(token)){ $('title').textContent='INFINITE Setup';$('error').hidden=false;$('error').textContent='Invalid or expired setup session.';$('next').disabled=true;return }
  history.replaceState(null,'',location.pathname);
  let model,step=0,busy=false,selection=[],poll,syncing=false;
  const appearance={
    en:['Appearance','System','Dark','Light'],uz:['Ko‘rinish','Tizim','Qorong‘i','Yorug‘'],ru:['Оформление','Системная','Тёмная','Светлая'],zh:['外观','系统','深色','浅色'],es:['Apariencia','Sistema','Oscuro','Claro'],hi:['रूप','सिस्टम','गहरा','हल्का'],ar:['المظهر','النظام','داكن','فاتح'],fr:['Apparence','Système','Sombre','Clair'],pt:['Aparência','Sistema','Escuro','Claro'],de:['Darstellung','System','Dunkel','Hell'],ja:['外観','システム','ダーク','ライト']
  };

  const licenseText={en:'Brand licenses',uz:'Brend litsenziyalari',ru:'Лицензии брендов',zh:'品牌许可',es:'Licencias de marca',hi:'ब्रांड लाइसेंस',ar:'تراخيص العلامات',fr:'Licences des marques',pt:'Licenças de marcas',de:'Markenlizenzen',ja:'ブランドライセンス'};
  const editorBrands={code:['VS Code','vscode'],cursor:['Cursor','cursor'],codium:['VSCodium','vscodium'],subl:['Sublime Text','sublimetext'],vim:['Vim','vim'],nvim:['Neovim','neovim'],emacs:['Emacs','emacs'],'notepad++':['Notepad++','notepadplusplus']};
  const editorName=name=>editorBrands[name]?.[0]||name;
  const api=async(path,body)=>{
    const res=await fetch(path,{method:body===undefined?'GET':'POST',headers:{Authorization:'Bearer '+token,...(body===undefined?{}:{'Content-Type':'text/plain;charset=utf-8'})},body,cache:'no-store'});
    const data=await res.json();if(!res.ok)throw new Error(data.error||res.status);return data;
  };
  const list=(id,values)=>{$(id).replaceChildren(...values.map(value=>{const li=document.createElement('li');li.textContent=value;return li}))};
  const error=e=>{$('error').hidden=false;$('error').textContent=e.message||String(e)};
  const modeLabel=()=>model.labels[model.mode]||model.labels.error;
  const setStep=n=>{
    step=n;['configure','review','progress','finish'].forEach((id,i)=>$(id).hidden=i!==n);
    document.querySelectorAll('[data-step]').forEach((el,i)=>{el.toggleAttribute('data-complete',i<n);if(i===n)el.setAttribute('aria-current','step');else el.removeAttribute('aria-current')});
    $('back').hidden=n!==1;$('cancel').hidden=n>=2;$('next').hidden=n===2;$('next').disabled=n===0&&model.mode==='blocked';$('next').textContent=n===3?model.labels.close:n===1?modeLabel():model.labels.next;
  };
  const render=m=>{
    model=m;document.documentElement.lang=m.lang;document.documentElement.dir=m.lang==='ar'?'rtl':'ltr';
    $('brandLicenses').textContent=licenseText[m.lang]||licenseText.en;$('title').textContent=m.labels.title;$('version').textContent='INFINITE '+m.version;
    ['setup','review','progress','finish'].forEach((key,i)=>$('step'+i).textContent=m.labels[key]);
    $('targetLabel').textContent=m.labels.target;$('target').value=m.root;$('target').readOnly=m.removing;
    $('modeStatus').textContent=m.message;$('editorLabel').textContent=m.labels.editor;
    $('editors').hidden=!['install','upgrade'].includes(m.mode)||!m.editors.length;
    $('editorChoices').replaceChildren(...m.editors.map(name=>{const label=document.createElement('label'),box=document.createElement('input');box.type='checkbox';box.value=name;box.checked=selection.includes(name);label.className='setup-editor';const brand=editorBrands[name];label.append(box);if(brand){const img=document.createElement('img');img.src='/brand/'+brand[1]+'.svg';img.alt='';img.width=32;img.height=32;label.append(img)}const text=document.createElement('span');text.textContent=editorName(name);label.append(text);return label}));
    $('cancel').textContent=m.labels.cancel;$('back').textContent=m.labels.back;$('language').setAttribute('aria-label',m.labels.language);$('language').parentElement.querySelector('[role=combobox]')?.setAttribute('aria-label',m.labels.language);
    syncing=true;$('language').value=m.lang;$('language').dispatchEvent(new Event('change'));
    const theme=appearance[m.lang]||appearance.en;$('theme').setAttribute('aria-label',theme[0]);$('theme').parentElement.querySelector('[role=combobox]')?.setAttribute('aria-label',theme[0]);[...$('theme').options].forEach((opt,i)=>opt.textContent=theme[i+1]);$('theme').dispatchEvent(new Event('change'));syncing=false;setStep(step);
  };
  const choices=()=>[...$('editorChoices').querySelectorAll('input:checked')].map(x=>x.value);
  const inspect=async()=>{selection=choices();const m=await api('/inspect',$('language').value+'\n'+$('target').value);render(m);return m};
  const showProgress=async()=>{
    try{const s=await api('/status');list('activity',s.log);$('setupProgress').value=s.progress;$('setupProgress').setAttribute('aria-label',model.labels.progress);
      if(s.status!=='running'){clearInterval(poll);busy=false;$('result').textContent=s.status==='success'?model.labels.finish:model.labels.error;$('resultIcon').dataset.result=s.status;list('resultLog',s.log);setStep(3)}
    }catch(e){error(e)}
  };
  $('language').addEventListener('change',()=>{if(!syncing&&!busy){step=0;inspect().catch(error)}});
  $('target').addEventListener('change',()=>inspect().catch(error));
  $('theme').addEventListener('change',()=>{const v=$('theme').value;if(v==='system')delete document.documentElement.dataset.theme;else document.documentElement.dataset.theme=v});
  $('back').addEventListener('click',()=>{setStep(0);$('error').hidden=true});
  $('cancel').addEventListener('click',async()=>{if(!busy){try{await api('/close','');document.body.replaceChildren(document.createTextNode(model.labels.cancelled))}catch(e){error(e)}}});
  $('next').addEventListener('click',async()=>{
    if(busy)return;$('error').hidden=true;
    try{
      if(step===0){busy=true;const m=await inspect();busy=false;if(m.mode==='blocked')return;selection=choices();$('reviewTitle').textContent=modeLabel();$('reviewPath').textContent=m.root;list('reviewEditors',selection.map(editorName));$('preserveNote').textContent=(m.mode==='recover'?m.message+' ':'')+m.labels.preserve;setStep(1)}
      else if(step===1){busy=true;$('language').disabled=true;$('progressTitle').textContent=model.labels.progress;setStep(2);
        await api('/start',[model.lang,model.mode,model.root,selection.join(',')].join('\n'));poll=setInterval(showProgress,400);await showProgress()}
      else if(step===3){await api('/close','');try{sessionStorage.removeItem('infinite-setup-token')}catch{};$('next').disabled=true;$('next').textContent=model.labels.closed}
    }catch(e){busy=false;$('language').disabled=false;setStep(0);error(e)}
  });
  api('/config').then(m=>{for(const [id,name] of m.languages){const option=document.createElement('option');option.value=id;option.textContent=name;$('language').append(option)}render(m);return api('/status')}).then(s=>{if(s.status!=='idle'){busy=true;$('language').disabled=true;setStep(2);poll=setInterval(showProgress,400);return showProgress()}}).catch(error);
})();
