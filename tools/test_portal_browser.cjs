// Browser QA on a real Chromium engine. Run after node tools/docs-site.mjs.
// Install pinned Playwright in a temporary prefix; CI sets NODE_PATH.
const {chromium}=require('playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const http=require('node:http');
const root=path.resolve(__dirname,'../page');
const mime={'.html':'text/html; charset=utf-8','.css':'text/css','.js':'application/javascript','.svg':'image/svg+xml','.json':'application/json','.infy':'text/plain; charset=utf-8','.infinite':'text/plain; charset=utf-8','.wav':'audio/wav','.webm':'video/webm'};
const server=http.createServer((req,res)=>{
 try{
  let file=path.resolve(root,'.'+decodeURIComponent(new URL(req.url,'http://localhost').pathname));
  if(file!==root&&!file.startsWith(root+path.sep))throw Error('invalid path');
  if(fs.statSync(file).isDirectory())file=path.join(file,'index.html');
  const bytes=fs.readFileSync(file),headers={'Content-Type':mime[path.extname(file)]||'text/plain','Accept-Ranges':'bytes'};
  const range=req.headers.range?.match(/^bytes=(\d+)-(\d*)$/);
  if(range){const start=Number(range[1]),end=Math.min(range[2]?Number(range[2]):bytes.length-1,bytes.length-1);if(start>end){res.writeHead(416,{'Content-Range':'bytes */'+bytes.length});return res.end()}res.writeHead(206,{...headers,'Content-Range':'bytes '+start+'-'+end+'/'+bytes.length,'Content-Length':end-start+1});res.end(bytes.subarray(start,end+1));}
  else{res.writeHead(200,{...headers,'Content-Length':bytes.length});res.end(bytes);}
 }catch{res.writeHead(404);res.end('Not found');}
});
(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 const base='http://127.0.0.1:'+server.address().port+'/';
 const browser=await chromium.launch({executablePath:process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH||undefined,args:['--use-fake-device-for-media-stream','--use-fake-ui-for-media-stream']});
 try{
  const context=await browser.newContext({viewport:{width:1440,height:960},colorScheme:'dark',permissions:['clipboard-read','clipboard-write','microphone']});
  const page=await context.newPage();const errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  page.on('response',r=>{if(r.url().startsWith(base)&&r.status()>=400&&!r.url().endsWith('/favicon.ico'))errors.push(r.status()+' '+r.url());});
  const testStudio=async capture=>{
   await page.goto(base+'uz/studio/');
   const preview=page.locator('#studio-preview'),source=page.locator('#studio-source');
   await preview.locator('[data-event="action0"]').click({timeout:5000});
   await page.waitForFunction(()=>document.querySelector('#studio-status').textContent.endsWith(' · action0'),null,{timeout:5000});
   assert.equal(await preview.locator('p').last().innerText(),'Save');
   const text=await source.inputValue();
   await source.fill(text.replace('heading\\tINFINITE','heading\\tStudio ABC'));
   await page.click('#studio-render');
   assert.equal(await preview.locator('h3').first().innerText(),'Studio ABC');
   await page.click('#studio-save');
   assert.equal(await page.locator('#studio-files a').count(),2);
   const settings=await page.locator('#studio-config').inputValue();
   await page.locator('#studio-open').setInputFiles([
    {name:'main.infinite',mimeType:'text/plain',buffer:Buffer.from(text.replace('heading\\tINFINITE','heading\\tImported'))},
    {name:'native.conf',mimeType:'text/plain',buffer:Buffer.from(settings)}
   ]);
   await page.waitForFunction(()=>document.querySelector('#studio-preview h3')?.textContent==='Imported',null,{timeout:5000});
   await source.fill('fn main() { print(fetch("invalid")); }');
   await page.click('#studio-render');
   await page.locator('#studio-status[data-error="1"]').waitFor({timeout:5000});
   assert.equal(await page.locator('#studio-status').getAttribute('data-error'),'1');
   assert.equal(await preview.locator('button').count(),0);
   const {catalogCategories}=await import('./portal-catalog.mjs');
   const options=await page.locator('#studio-sample option').evaluateAll(els=>els.map(x=>x.value).filter(Boolean));
   assert.equal(options.length,52);
   for(const key of options){
    assert.ok(catalogCategories.some(c=>c.keys.includes(key)));
    await page.selectOption('#studio-sample',key);
    await page.waitForFunction(k=>document.querySelector('#studio-status').dataset.loaded===k,key,{timeout:5000});
    assert.equal(await page.locator('#studio-status').getAttribute('data-error'),'0',key);
    assert.ok(await preview.locator('.pv-stack').count(),key);
    assert.equal(await preview.getAttribute('data-layout'),'native',key);
    assert.ok(await preview.evaluate(el=>Array.from(el.querySelectorAll('.pv-box')).every(box=>{
     const r=box.getBoundingClientRect(),frame=el.getBoundingClientRect();
     return r.left>=frame.left-1&&r.right<=frame.right+1&&r.top>=frame.top-1&&r.bottom<=frame.bottom+1;
    })),key+' native preview bounds');
    if(key==='animations')assert.equal(await preview.locator('.ui-animation-shape').count(),8);
    if(key==='clock'){
     await preview.locator('[data-event=second]').click();
     await page.waitForFunction(()=>document.querySelector('#studio-status').textContent.endsWith(' · second'),null,{timeout:5000});
     assert.match(await preview.locator('time').innerText(),/^\d\d:\d\d:\d\d$/);
    }
    if(key==='legacyGraphics'||key==='legacyEmbeds')assert.ok(await preview.locator('canvas').count());
    if(key==='media'){
     assert.equal(await preview.locator('input[type=file]').count(),1);
     await preview.locator('[data-event=second]').click();
     await page.waitForFunction(()=>document.querySelector('#studio-preview video')?.readyState>=1,null,{timeout:8000});
    }
    if(key==='scroll')assert.ok(await preview.locator('.ui-scroll-demo').evaluate(el=>el.scrollHeight>el.clientHeight));
    if(key==='checks'){
     await preview.locator('[data-event=check]').click();
     await page.waitForFunction(()=>document.querySelector('#studio-status').textContent.endsWith(' · check'),null,{timeout:5000});
     assert.ok(await preview.locator('[data-event=check]').isChecked());
     assert.ok(!await preview.locator('[data-event=toggle]').isChecked());
     await preview.locator('[data-event=field5]').click();
     await page.waitForFunction(()=>document.querySelector('#studio-status').textContent.endsWith(' · field5'),null,{timeout:5000});
     assert.equal(await preview.locator('[data-event=field5]').getAttribute('class'),'ui-primary');
     assert.equal(await preview.locator('[data-event=field4]').getAttribute('class'),'ui-outline');
     assert.ok(await preview.locator('[data-event=check]').isChecked());
    }
    if(key==='workflow'){
     await preview.locator('[data-event=next]').click();
     await page.waitForFunction(()=>document.querySelector('#studio-status').textContent.endsWith(' · next'),null,{timeout:5000});
     assert.match(await preview.innerText(),/2 \/ 4/);
    }
   }
   await page.goto(base+'uz/studio/#studio-checks');
   await preview.locator('[data-event=toggle]').waitFor({timeout:5000});
   for(const viewport of [1440,390]){
    await page.setViewportSize({width:viewport,height:900});
    await page.locator('#ui-studio').scrollIntoViewIfNeeded();
    assert.ok(await source.evaluate(el=>el.clientWidth >= el.closest(".ui-field").clientWidth - 6),"editor uses available width "+viewport);
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1),'studio width '+viewport);
    if(capture)await page.locator('#ui-studio').screenshot({path:'review/studio-'+viewport+'.png',animations:'disabled'});
   }
   await page.setViewportSize({width:1440,height:960});
   if(!capture){
    await source.fill('use ringx; fn main(){print(ringx.previous(0,4));}');
    await page.click('#studio-run');
    await preview.locator('pre').waitFor({timeout:20000});
    assert.equal((await preview.innerText()).trim(),'3');
    await page.selectOption('#studio-app','calculator');
    for(const key of ['digit7','plus','digit5','equal']){
     await preview.locator('[data-event='+key+']').click({timeout:15000});
     await page.waitForFunction(id=>document.querySelector('#studio-status').textContent.endsWith(' · '+id),key,{timeout:5000});
    }
    assert.equal(await preview.locator('h3').first().innerText(),'12');
    await page.click('#studio-stop');
    assert.equal(await preview.innerText(),'');
    const dashboard='use ui; fn view(n:int)->string {return "INFINITE-UI 1\\n"+ui.gauge("Power",n)+"\\nbutton\\tadd";} fn add(n:int,b:bool)->int{return n+1;} fn main(){}';
    await page.locator('#studio-open').setInputFiles([{name:'main.infinite',mimeType:'text/plain',buffer:Buffer.from(dashboard)}]);
    await preview.locator('[data-event=add]').click({timeout:15000});
    await page.waitForFunction(()=>document.querySelector('#studio-preview progress')?.value===1,null,{timeout:5000});
    assert.match(await page.locator('#studio-config').inputValue(),/event\tadd\tadd\tbool/);
   }
   await page.goto(base+'uz/translator/');
   if(capture)await page.screenshot({path:'review/translator.png',fullPage:true});
   for(const width of [1182,1280,1440,1600,390]){
    await page.setViewportSize({width,height:900});
    assert.ok(await page.evaluate(()=>{
     const links=[...document.querySelectorAll('.top-nav a')].filter(a=>a.offsetWidth);
     return document.documentElement.scrollWidth<=innerWidth+1&&links.every(a=>Math.abs(a.getBoundingClientRect().top-links[0].getBoundingClientRect().top)<2);
    }),'header width '+width);
   }
   await page.setViewportSize({width:1440,height:960});
   assert.ok(await page.locator('#convert-output a').first().evaluate(a=>a.nextElementSibling.getBoundingClientRect().top-a.getBoundingClientRect().bottom>=10));
   assert.ok(await page.locator('.syntax .tok-keyword').count());
   await page.fill('#convert-html','<h1>Transferred</h1>');
   await page.click('#translate-ui');
   await page.click('#send-studio');
   await page.waitForFunction(()=>document.querySelector('#studio-preview h3')?.textContent==='Transferred',null,{timeout:5000});
   assert.ok(await page.locator('.syntax .tok-keyword').count());
   await page.goto(base+'uz/translator/');
   await page.reload();
   if(!capture){
    await page.click('#js-loop');
    await page.click('#send-studio');
    await preview.locator('pre').waitFor({timeout:20000});
    assert.equal((await preview.innerText()).trim(),'42');
    await page.click('#studio-expand');
    assert.equal(await page.getAttribute('#studio-expand','aria-pressed'),'true');
    await page.keyboard.press('Escape');
    await source.fill('fn main(){print("fn view(x)");}');
    await source.press('Control+Enter');
    await preview.locator('pre').waitFor({timeout:20000});
    assert.equal((await preview.innerText()).trim(),'fn view(x)');
    await page.goto(base+'uz/translator/');
    await page.click('#js-counter');
    await page.click('#send-studio');
    await preview.locator('[data-event=action0]').click();
    await page.waitForFunction(()=>document.querySelector('#studio-status').textContent.endsWith(' · action0'),null,{timeout:5000});
    assert.equal(await preview.locator('.ui-callout').innerText(),'1');
   }
  };
  if(process.env.UI_REVIEW==='1'){
   await testStudio(true);
   const {catalogCategories}=await import('./portal-catalog.mjs');
   for(const {slug,keys} of catalogCategories){
    if(!keys.length)continue;
    await page.goto(base+'en/uilibs/'+slug+'/');
    await page.addStyleTag({content:'.ui-code-samples{display:none!important}'});
    for(const key of keys)await page.locator('[data-component-key="'+key+'"]').screenshot({path:'review/web-'+key+'.png',animations:'disabled'});
   }
   assert.deepEqual(errors,[]);
   return;
  }
  await page.goto(base+'uz/');
  assert.equal(await page.locator('html').getAttribute('lang'),'uz');
  assert.ok(await page.locator('.tok-keyword').count());
  const keyword=await page.locator('.tok-keyword').first().evaluate(x=>getComputedStyle(x).color);
  const normal=await page.locator('pre code').first().evaluate(x=>getComputedStyle(x).color);
  assert.notEqual(keyword,normal);
  await page.locator('[data-copy]').first().click();
  assert.ok((await page.evaluate(()=>navigator.clipboard.readText())).includes('fn main'));
  const enhanced=(selector)=>page.locator(selector).locator('..').locator('[role=combobox]');
  const choose=async(selector,value)=>{await enhanced(selector).click();const parent=page.locator(selector).locator('..');const index=await page.locator(selector).evaluate((el,v)=>[...el.options].findIndex(o=>o.value===v),value);assert.ok(index>=0);await parent.locator('[role=option]').nth(index).click();};
  await choose('#site-theme','light');
  assert.equal(await page.locator('html').getAttribute('data-theme'),'light');
  assert.equal(await page.locator('html').evaluate(x=>getComputedStyle(x).colorScheme),'light');
  await page.keyboard.press('Control+k');
  await page.locator('#site-search-dialog[open]').waitFor();
  await page.fill('#site-search-input','geomx');
  assert.equal(await page.locator('[data-site-result]:visible').count(),1);
  await page.locator('#site-search-input').press('Enter');
  await page.waitForURL('**/uz/libs/#library-geomx');
  assert.equal(await page.locator('#library-geomx').count(),1);
  await page.goto(base+'uz/libs/');
  assert.equal(await page.locator('html').getAttribute('data-theme'),'light');
  assert.equal(await page.locator('[data-library]:visible').count(),58);
  await page.fill('#lib-search','geomx');assert.equal(await page.locator('[data-library]:visible').count(),1);
  await page.fill('#lib-search','no-match');assert.equal(await page.locator('#lib-empty').isVisible(),true);
  await page.goto(base+'uz/installation/');
  assert.equal(await page.locator('.checksum').count(),3);
  for(const route of ['installation','editors','downloads']){
   await page.goto(base+'uz/'+route+'/');
   await page.waitForFunction(()=>[...document.querySelectorAll('.editor-logo')].length===8&&[...document.querySelectorAll('.editor-logo')].every(i=>i.complete&&i.naturalWidth>0));
   assert.equal(new Set(await page.locator('.editor-logo').evaluateAll(images=>images.map(i=>i.src))).size,8);
  }
  await page.setViewportSize({width:390,height:720});
  await page.goto(base+'uz/editors/');
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'editor cards mobile overflow');
  await page.setViewportSize({width:1440,height:960});
  const ui=slug=>page.goto(base+'uz/uilibs/'+(slug?slug+'/':''));
  await ui();assert.equal(await page.locator('.ui-catalog-category').count(),17);assert.equal(await page.locator('[data-component-key]').count(),0);
  await page.keyboard.press('Control+k');
  assert.equal(await page.locator('#ui-catalog-search').evaluate(el=>document.activeElement===el),true);
  await page.fill('#ui-catalog-search','soat');
  await page.locator('[data-catalog-result][href*="/pickers/#component-datetime"]').click();
  await page.waitForURL('**/pickers/#component-datetime');
  assert.equal(await page.locator('#component-datetime').count(),1);
  await page.fill('#ui-catalog-search','no-such-component');assert.ok(await page.locator('[data-catalog-empty]').isVisible());
  await page.locator('#ui-catalog-search').press('Escape');assert.equal(await page.locator('#ui-catalog-results').isVisible(),false);
  await page.goto(base+'uz/uilib/buttons/');await page.waitForURL('**/uz/uilibs/buttons/');
  // Independent card heights must remain non-overlapping after opening a long sample.
  await ui('buttons');
  const grid=page.locator('.ui-catalog-section .gallery-grid').first();
  await page.waitForFunction(()=>document.querySelector('.ui-catalog-section .gallery-grid[data-masonry] > *')?.style.gridRowEnd.startsWith('span'));
  const first=grid.locator(':scope > section').first();
  await first.locator('details').first().evaluate(el=>el.open=true);
  await page.waitForFunction(()=>{const grid=document.querySelector('.ui-catalog-section .gallery-grid');const item=grid.firstElementChild;return parseInt(item.style.gridRowEnd.replace('span ',''))*2>=item.getBoundingClientRect().height+16});
  assert.ok(await grid.evaluate(el=>{const rects=[...el.children].map(x=>x.getBoundingClientRect());return rects.every((a,i)=>rects.slice(i+1).every(b=>a.right<=b.left+1||b.right<=a.left+1||a.bottom<=b.top+1||b.bottom<=a.top+1))}),'catalog cards overlap');
  await ui('navigation');
  const tree=page.locator('[data-ui-tree]');
  await tree.locator('[data-tree-file="src/math.infy"]').click();
  assert.equal(await tree.locator('output').evaluate(el=>el.value),'src/math.infy');
  await ui('feedback');
  const flow=page.locator('[data-ui-workflow]');
  await flow.locator('[data-workflow-next]').click();
  assert.equal(await flow.locator('progress').evaluate(el=>el.value),1);
  await flow.locator('[data-workflow-reset]').click();
  assert.equal(await flow.locator('progress').evaluate(el=>el.value),0);
  await ui('forms');
  assert.equal(await page.locator('html').evaluate(el=>getComputedStyle(el).getPropertyValue('--ui-bg').trim()),'#fafaf8');
  await enhanced('#demo-select').click();
  const options=page.locator('#demo-select').locator('..').locator('[role=option]');
  assert.ok(await options.count()>=3);
  assert.equal(await options.last().getAttribute('aria-disabled'),'true');
  await enhanced('#demo-select').press('ArrowDown');await enhanced('#demo-select').press('Enter');
  assert.equal(await page.locator('#demo-select').evaluate(el=>el.selectedIndex),1);
  await enhanced('#demo-select').click();await enhanced('#demo-select').press('Escape');
  assert.equal(await enhanced('#demo-select').getAttribute('aria-expanded'),'false');
  const box=page.locator('#demo-checkbox');assert.equal(await box.isChecked(),false);await box.check();assert.equal(await box.isChecked(),true);
  const radio=page.locator('input[name=demo-choice]').last();await radio.check();assert.equal(await radio.isChecked(),true);
  const switcher=page.locator('input.ui-switch').first();await switcher.check();assert.equal(await switcher.isChecked(),true);
  const num=page.locator('[data-demo-number]');await num.locator('..').getByRole('button',{name:'Oshirish',exact:true}).click();assert.equal(await num.inputValue(),'6');
  await num.locator('..').locator('.ui-number-step').first().click();assert.equal(await num.inputValue(),'5');
  await ui('pickers');
  const color=page.locator('input[type=color]').first();await color.locator('..').locator('.ui-color-button').click();await color.locator('..').getByRole('button',{name:'#355b88',exact:true}).click();assert.equal(await color.inputValue(),'#355b88');await color.locator('..').locator('.ui-picker-actions .ui-primary').click();
  const date=page.locator('input[type=date]').first();const dateWrap=date.locator('../..');await dateWrap.locator('.ui-temporal>button').click();await dateWrap.getByRole('button',{name:'2026-12-15',exact:true}).click();await dateWrap.locator('.ui-primary').click();assert.equal(await date.inputValue(),'2026-12-15');
  const time=page.locator('input[type=time]').first(),timeWrap=time.locator('../..');await timeWrap.locator('.ui-temporal>button').click();await timeWrap.locator('.ui-time-fields input').first().fill('16');await timeWrap.locator('.ui-primary').click();assert.ok((await time.inputValue()).startsWith('16:'));
  // Analog 24-hour dial: choose exact hour, minute, second; underlying form value stays native.
  await timeWrap.locator('.ui-temporal>button').click();
  const hourMark=timeWrap.locator('.ui-clock-mark[data-clock-value="16"]');await hourMark.scrollIntoViewIfNeeded();
  const hit=await hourMark.evaluate(el=>{const r=el.getBoundingClientRect(),face=el.closest('.ui-clock-face').getBoundingClientRect(),target=document.elementFromPoint(r.x+r.width/2,r.y+r.height/2);return{ok:target===el||el.contains(target),target:target?.outerHTML.slice(0,200),mark:{x:r.x,y:r.y,w:r.width,h:r.height},face:{x:face.x,y:face.y,w:face.width,h:face.height},pointer:getComputedStyle(el).pointerEvents}});
  assert.ok(hit.ok,'clock mark hit target '+JSON.stringify(hit));await hourMark.click();
  await timeWrap.locator('.ui-clock-mark[data-clock-value="35"]').click();
  await timeWrap.locator('.ui-clock-mark[data-clock-value="10"]').click();
  assert.ok(await timeWrap.locator('dialog[open] .ui-picker-actions').isVisible());
  await timeWrap.locator('.ui-picker-actions .ui-primary').click();assert.equal(await time.inputValue(),'16:35:10');
  // Modal temporal controls cannot be clipped by card overflow or a short viewport.
  await page.setViewportSize({width:390,height:460});
  const shortDate=page.locator('input[type=datetime-local]').first().locator('../..');
  await shortDate.locator('.ui-temporal>button').click();
  const modal=shortDate.locator('dialog[open]');assert.ok(await modal.isVisible());
  const footer=await modal.locator('.ui-picker-actions').boundingBox();assert.ok(footer.y>=0&&footer.y+footer.height<=460);
  await modal.locator('.ui-picker-actions button').last().press('Escape');assert.equal(await modal.count(),0);
  await page.setViewportSize({width:1440,height:960});
  // Real component kit interactions. Each component keeps state within its own sample.
  await ui('buttons');
  const kit=page.locator('#component-catalog');
  const buttons=kit.locator('[data-x-group]').first();await buttons.locator('button').nth(1).click();assert.equal(await buttons.locator('button').nth(1).getAttribute('aria-pressed'),'true');

  const fab=kit.locator('.ui-x-fab-menu');await fab.locator('[data-x-menu-trigger]').click();await fab.locator('[role=menuitem]').first().click();assert.equal(await fab.locator('[data-x-menu-trigger]').getAttribute('aria-expanded'),'false');
  const split=kit.locator('.ui-x-split');await split.locator('[data-x-menu-trigger]').click();await split.locator('[role=menuitem]').first().press('Escape');assert.equal(await split.locator('[data-x-menu-trigger]').getAttribute('aria-expanded'),'false');
  await ui('chips');
  const chip=page.locator('.ui-x-input-chip');await chip.locator('button').click();assert.equal(await chip.count(),0);
  await ui('forms');
  const search=page.locator('[data-x-search]');await search.locator('input').fill('INFINITE');assert.equal(await search.locator('[data-x-search-item]:visible').count(),1);await search.locator('input').fill('xyz');assert.ok(await search.locator('[data-x-empty]').isVisible());
  await ui('sliders');
  await page.locator('[data-demo-range]').fill('80');assert.equal(await page.locator('[data-range-output]').textContent(),'80');
  const slider=page.locator('[data-x-range]').last();await slider.locator('input').first().fill('100');assert.equal(await slider.locator('output').textContent(),'80 – 80');
  await ui('cards');
  const carousel=page.locator('[data-x-carousel]');await carousel.locator('[data-x-next]').click();assert.equal(await carousel.locator('[data-x-carousel-output]').textContent(),'2 / 5');await carousel.locator('[data-x-dot="4"]').click();assert.equal(await carousel.locator('[data-x-carousel-output]').textContent(),'5 / 5');
  for(const cls of ['ui-x-drawer','ui-x-bottom-sheet','ui-x-side-sheet','ui-x-alert-dialog']){await ui(cls==='ui-x-drawer'?'navigation':'dialogs');const dialog=page.locator('dialog.'+cls),demo=dialog.locator('..');await demo.locator('[data-x-open]').click();assert.ok(await dialog.evaluate(x=>x.open));await dialog.locator('form button').last().click();assert.equal(await dialog.evaluate(x=>x.open),false)}
  await ui('navigation');
  const nav=page.locator('.ui-x-nav-bar [data-x-option]');await nav.last().click();assert.equal(await nav.last().getAttribute('aria-pressed'),'true');
  await ui('loading');
  const loaders=page.locator('[data-x-loaders]');assert.equal(await loaders.locator(':scope > div').count(),5);await page.locator('[data-x-loading-toggle]').click();assert.equal(await loaders.getAttribute('aria-busy'),'false');
  await page.locator('[data-ui-loading] button').click();await page.waitForFunction(()=>document.querySelector('[data-ui-loading] progress').value>0);await page.locator('[data-ui-loading] button').click();
  await ui('feedback');
  assert.ok((await page.locator('[data-ui-clock]').textContent()).length>=5);
  await page.locator('[data-x-snackbar]').click();assert.ok(await page.locator('.ui-x-snackbar').isVisible());await page.locator('[data-x-undo]').click();assert.equal(await page.locator('.ui-x-snackbar').isVisible(),false);
  const tip=page.locator('.ui-x-tooltip').first();await tip.locator('button').focus();assert.equal(await tip.locator('[role=tooltip]').evaluate(x=>getComputedStyle(x).visibility),'visible');
  await ui('chat');
  const chat=page.locator('[data-ui-chat]');assert.ok(await chat.evaluate(el=>{const card=el.closest('.ui-card').getBoundingClientRect(),button=el.querySelector('button').getBoundingClientRect();return button.right<=card.right&&button.left>=card.left}),'chat button exceeds card');await chat.locator('textarea').fill('Salom INFINITE');await chat.locator('button[type=submit]').click();assert.ok((await chat.locator('[data-chat-log]').textContent()).includes('Mahalliy aks-sado: Salom INFINITE'));
  await ui('animations');
  const motion=page.locator('[data-motion]');
  assert.equal(await motion.count(),8);
  assert.notEqual(await motion.first().evaluate(el=>getComputedStyle(el).animationName),'none');
  await page.locator('[data-motion-pause]').click();
  assert.equal(await motion.first().evaluate(el=>getComputedStyle(el).animationPlayState),'paused');
  await page.locator('[data-motion-replay]').click();
  assert.equal(await motion.first().evaluate(el=>getComputedStyle(el).animationPlayState),'running');
  await page.emulateMedia({reducedMotion:'reduce'});
  await page.waitForFunction(()=>document.querySelector('[data-motion-replay]').disabled);
  assert.equal(await motion.first().evaluate(el=>getComputedStyle(el).animationName),'none');
  await page.emulateMedia({reducedMotion:'no-preference'});
  await ui('media');
  for(const tag of ['audio','video']){
   const player=page.locator('[data-ui-media]').filter({has:page.locator(tag)}).first();const media=player.locator(tag);
   await page.waitForFunction(t=>Number.isFinite(document.querySelector(t).duration),tag);
   await player.getByRole('button',{name:'Ijro',exact:true}).click();await page.waitForFunction(t=>!document.querySelector(t).paused,tag);
   await player.getByRole('button',{name:'Pauza',exact:true}).click();assert.equal(await media.evaluate(x=>x.paused),true);
   await player.getByRole('button',{name:'Ovozni o‘chirish',exact:true}).click();assert.equal(await media.evaluate(x=>x.muted),true);
   await player.locator('.ui-media-timeline input').fill('2');assert.ok(await media.evaluate(x=>Math.abs(x.currentTime-2)<.2));
   await player.locator('.ui-media-buttons input[type=range]').fill('0.35');assert.ok(await media.evaluate(x=>Math.abs(x.volume-.35)<.03&&!x.muted));
   const rate=player.locator('.ui-media-buttons .ui-select');await rate.getByRole('combobox').click();await rate.getByRole('option',{name:'1.5×',exact:true}).click();assert.equal(await media.evaluate(x=>x.playbackRate),1.5);
   if(tag==='video'&&await page.evaluate(()=>document.fullscreenEnabled)){
    await player.getByRole('button',{name:'To‘liq ekran',exact:true}).click();await page.waitForFunction(()=>!!document.fullscreenElement);
    await player.getByRole('button',{name:'To‘liq ekrandan chiqish',exact:true}).click();await page.waitForFunction(()=>!document.fullscreenElement);
   }
  }

  assert.ok(await page.locator('.ui-media-buttons button svg').count()>=4);
  await ui('pickers');
  // Native source values, localized full month names and icon-only controls.
  const month=page.locator('input[type=month]').first(),monthWrap=month.locator('../..');await monthWrap.locator('.ui-temporal>button').click();
  const january='Yanvar';
  assert.equal(await monthWrap.locator('.ui-month-grid button').first().textContent(),january);
  await monthWrap.locator('.ui-month-grid button').first().click();await monthWrap.locator('.ui-primary').click();assert.equal(await month.inputValue(),'2026-01');
  assert.ok(await monthWrap.locator('.ui-temporal>button svg').count());
  // Sidebar and component width: actual keyboard and drag control, preserved across routes.
  const resize=page.locator('[data-sidebar-resize]'),toggle=page.locator('[data-sidebar-toggle]');
  await resize.press('End');assert.equal(await resize.getAttribute('aria-valuenow'),'360');assert.ok(Math.abs((await page.locator('.sidebar').boundingBox()).width-360)<2);
  await resize.press('Home');assert.equal(await resize.getAttribute('aria-valuenow'),'168');
  await page.evaluate(()=>window.scrollTo(0,0));const handle=await resize.boundingBox();const handleY=Math.max(handle.y+10,200);await page.mouse.move(handle.x+handle.width/2,handleY);await page.mouse.down();await page.mouse.move(handle.x+handle.width/2+50,handleY,{steps:5});await page.mouse.up();assert.ok(Number(await resize.getAttribute('aria-valuenow'))>168);
  await toggle.click();assert.equal(await toggle.getAttribute('aria-expanded'),'false');assert.ok(Math.abs((await page.locator('.sidebar').boundingBox()).width-64)<2);await toggle.click();assert.equal(await toggle.getAttribute('aria-expanded'),'true');
  await page.locator('[data-sidebar-reset]').click();assert.equal(await resize.getAttribute('aria-valuenow'),'224');
  assert.ok(await page.locator('.gallery-grid').first().evaluate(g=>getComputedStyle(g).gridTemplateColumns.split(' ').length<=2));
  await ui('typography');
  const scrolling=page.locator('.ui-scroll-demo');await scrolling.evaluate(el=>el.scrollTop=80);assert.ok(await scrolling.evaluate(el=>el.scrollTop>0));
  assert.notEqual(await scrolling.evaluate(el=>getComputedStyle(el,'::-webkit-scrollbar-thumb').backgroundColor),'rgba(0, 0, 0, 0)');
  // Legacy tags have real searchable modern previews; raw obsolete parser/plugin tags are not activated.
  await ui('legacy');
  await page.fill('#legacy-search','math');assert.equal(await page.locator('.ui-legacy-row:visible').count(),1);
  assert.equal(await page.locator('.ui-legacy-row:visible math').count(),1);
  await page.fill('#legacy-search','nextid');assert.equal(await page.locator('.ui-legacy-row:visible').count(),1);
  await page.locator('.ui-legacy-row:visible [data-legacy-action]').click();assert.equal(await page.locator('.ui-legacy-row:visible [data-legacy-output]').textContent(),'ID 01');
  await page.fill('#legacy-search','applet');assert.equal(await page.locator('.ui-legacy-row:visible object').count(),1);
  assert.equal(await page.locator('plaintext,xmp,frameset,frame,applet,keygen,bgsound,blink,marquee').count(),0);
  await page.fill('#legacy-search','no-such-tag');assert.equal(await page.locator('#legacy-empty').isVisible(),true);
  await page.fill('#legacy-search','dialog');const legacyDialog=page.locator('.ui-legacy-row:visible [data-ui-dialog]');await legacyDialog.locator('[data-dialog-open]').click();assert.ok(await legacyDialog.locator('dialog').evaluate(d=>d.open));await legacyDialog.locator('dialog button').click();
  await page.fill('#legacy-search','');assert.ok(await page.locator('svg.ui-vector-demo').count());assert.ok(await page.locator('math').count());
  // All three source formats visible/copyable, no fake clipboard.
  const sampleCard=page.locator('.legacy-gallery>.ui-card').first(),sample=sampleCard.locator('.web-code-samples');await sample.locator('summary').click();
  const htmlCode=sample.locator('.code').first();await htmlCode.locator('[data-copy]').click();assert.ok((await page.evaluate(()=>navigator.clipboard.readText())).startsWith('<!doctype html>'));
  assert.equal(await sample.locator('a[download][href$=".json"]').count(),1);
  const nativeSample=sampleCard.locator('.native-code-samples');await nativeSample.locator('summary').click();assert.equal(await nativeSample.locator('a[download][href$="main.infinite"]').count(),1);
  await testStudio(false);
  await page.goto(base+'uz/translator/');
  const output=page.locator('#convert-output');
  await output.locator('[download="main.infinite"]').waitFor();
  assert.match(await output.innerText(),/INFINITE-UI 1/);
  assert.equal(await output.locator('[download="source.json"]').count(),0);
  await page.locator('#convert-ui input[value=infy]').check();
  await output.locator('[download="source.json"]').waitFor();
  assert.match(await output.innerText(),/print\(/);
  await page.fill('#convert-html','<script>bad()</script>');
  await page.click('#translate-ui');
  assert.equal(await output.locator('a').count(),0);
  assert.ok(await page.locator('#convert-status').innerText());
  // Form tools and tab semantics.
  await ui('forms');
  const password=page.locator('[data-ui-password]');await password.locator('button').click();assert.equal(await password.locator('input').getAttribute('type'),'text');await password.locator('button').click();
  await ui('navigation');
  const tabs=page.locator('[data-ui-tabs]');await tabs.getByRole('tab',{name:'HTML',exact:true}).click();assert.equal(await tabs.getByRole('tabpanel').textContent(),'<button>OK</button>');
  // Real local file attachment and a fake-device microphone recording through actual browser media APIs.
  await ui('chat');
  await chat.locator('[data-chat-file]').setInputFiles({name:'demo.txt',mimeType:'text/plain',buffer:Buffer.from('local demo')});
  assert.ok(await chat.locator('[data-chat-preview]').textContent().then(t=>t.includes('demo.txt')));
  await chat.locator('textarea').fill('File message');await chat.locator('textarea').press('Enter');assert.equal(await chat.locator('a[download="demo.txt"]').count(),1);
  await chat.locator('[data-chat-mic]').click();await chat.locator('[data-chat-mic][data-recording]').waitFor();
  await page.waitForTimeout(700);await chat.locator('[data-chat-mic]').click();await chat.locator('[data-chat-preview] audio').waitFor();
  await chat.locator('button[type=submit]').click();assert.equal(await chat.locator('[data-chat-log] audio').count(),1);
  assert.ok(await page.locator('.ui-code-samples').count());
  await page.goto(base+'uz/license/');const gap=await page.evaluate(()=>document.querySelector('main>section.ui-card').getBoundingClientRect().top-document.querySelector('main>.reading-grid').getBoundingClientRect().bottom);assert.ok(gap>=24,'license cards too close: '+gap);
  await ui('buttons');
  await choose('#site-language','../../../ar/uilibs/buttons/');
  await page.waitForURL('**/ar/uilibs/buttons/');assert.equal(await page.locator('html').getAttribute('dir'),'rtl');
  assert.equal(await page.locator('html').evaluate(x=>getComputedStyle(x).direction),'rtl');assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);

  // Full calendar labels and native ISO values in each supported locale.
  for(const locale of ['en','uz','ru','zh','es','hi','ar','fr','pt','de']){
   await page.goto(base+locale+'/uilibs/pickers/');
   const field=page.locator('input[type=month]').first(),wrap=field.locator('../..');
   await wrap.locator('.ui-temporal>button').click();
   const expected={en:'January',uz:'Yanvar',ru:'Январь',zh:'一月',es:'enero',hi:'जनवरी',ar:'يناير',fr:'janvier',pt:'janeiro',de:'Januar'}[locale];
   assert.equal(await wrap.locator('.ui-month-grid button').first().textContent(),expected,'month name '+locale);
   await wrap.locator('.ui-month-grid button').first().click();await wrap.locator('.ui-primary').click();assert.equal(await field.inputValue(),'2026-01');
  }
  for(const width of [1440,1024,768,390]){
   await page.setViewportSize({width,height:900});await page.goto(base+'en/uilibs/');
   assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'gallery overflow '+width);
   assert.ok(await page.locator('.ui-catalog-categories').evaluate(el=>getComputedStyle(el).gridTemplateColumns.split(' ').length<=2));
   await page.goto(base+'en/uilibs/buttons/');
   assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'category overflow '+width);
   assert.ok(await page.locator('.gallery-grid').first().evaluate(el=>getComputedStyle(el).gridTemplateColumns.split(' ').length<=2),'too many gallery columns');
   await page.goto(base+'en/docs/');assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'docs overflow '+width);
  }
  const mobile=await browser.newPage({viewport:{width:390,height:844},isMobile:true,deviceScaleFactor:1,colorScheme:'dark'});
  await mobile.goto(base+'uz/');
  assert.equal(await mobile.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  await mobile.locator('.mobile-menu summary').click();
  await mobile.locator('.mobile-menu a[href="../uz/uilibs/"]').click();
  await mobile.waitForURL('**/uz/uilibs/');
  assert.equal(await mobile.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  await mobile.goto(base+'uz/comparison/');
  assert.equal(await mobile.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  assert.deepEqual(errors,[]);
  console.log('Chromium: original palette, options/keyboard, forms, 24-hour clock, modal picker geometry, localized month names (10), component kit interactions, media playback/seek/rate/volume/fullscreen, sidebar resize, scrollbars, safe legacy tags, HTML/CSS/INFINITE samples, local chat attachments/recording, loading/clock, searchable canonical catalog, redirects and animations, license gap, clipboard, RTL and four responsive widths passed.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>server.close());
