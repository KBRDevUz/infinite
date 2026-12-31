// Test the graphical wizard presentation against the same endpoint contract.
// Actual install/update/remove and capability checks are covered by the packaged
// backend integration test on each OS; this test never writes user files.
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const http=require('node:http');
const fs=require('node:fs');
const path=require('node:path');
const root=path.resolve(__dirname,'..');
const token='a'.repeat(64),target='/tmp/INFINITE demo';
const assets={'/':'src/bin/installer/ui/index.html','/setup.js':'src/bin/installer/ui/setup.js','/setup.css':'src/bin/installer/ui/setup.css','/controls.js':'uilibs/controls.js','/infinite.css':'uilibs/infinite.css'};
for(const brand of ['vscode','cursor','vscodium','sublimetext','vim','neovim','emacs','notepadplusplus'])assets['/brand/'+brand+'.svg']='page/assets/brands/editor-'+brand+'.svg';
const labels={title:'INFINITE setup',setup:'Setup',review:'Review',progress:'Progress',finish:'Finish',next:'Continue',back:'Back',cancel:'Cancel',close:'Close',closed:'Closed',preserve:'Personal files are preserved.',language:'Language',target:'Destination',editor:'Extensions',install:'Install here?',upgrade:'Upgrade?',recover:'Recover?',remove:'Remove?',cancelled:'Cancelled',error:'Setup error'};
let language='en',operation='install',status='idle',confirmed=null,closed=false;
const config=()=>({lang:language,root:target,mode:operation,message:labels[operation],removing:operation==='remove',version:'test',labels,languages:[['en','English'],['uz','O‘zbekcha'],['ar','العربية']],editors:['code','cursor']});
const server=http.createServer(async(req,res)=>{
 const pathname=new URL(req.url,'http://localhost').pathname;
 if(assets[pathname]){const file=assets[pathname];res.setHeader('Content-Type',file.endsWith('.css')?'text/css':file.endsWith('.js')?'application/javascript':file.endsWith('.svg')?'image/svg+xml':'text/html; charset=utf-8');return res.end(fs.readFileSync(path.join(root,file)))}
 if(req.headers.authorization!=='Bearer '+token){res.writeHead(401);return res.end('Unauthorized')}
 let body='';for await(const chunk of req)body+=chunk;
 let result;
 if(pathname==='/config')result=config();
 else if(pathname==='/inspect'){language=body.split('\n')[0];result=config()}
 else if(pathname==='/start'){confirmed=body;status='running';result={accepted:true};setTimeout(()=>status='success',800)}
 else if(pathname==='/status')result={status,progress:status==='success'?100:35,log:status==='success'?['Complete']:['Working']};
 else if(pathname==='/close'){closed=true;result={closed:true}}
 else{res.writeHead(404);return res.end()}
 res.setHeader('Content-Type','application/json');res.end(JSON.stringify(result));
});
(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 const base='http://127.0.0.1:'+server.address().port+'/';
 const browser=await chromium.launch({executablePath:process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH||undefined});
 try{
  const page=await browser.newPage({viewport:{width:1100,height:800},colorScheme:'dark'});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(base+'#'+token);
  await page.locator('#target').waitFor();await page.waitForFunction(()=>document.querySelector('#target').value.length>0);
  assert.equal(await page.locator('#target').inputValue(),target);
  assert.equal(await page.locator('#editorChoices input:checked').count(),0);
  assert.equal(confirmed,null);
  await page.waitForFunction(()=>[...document.querySelectorAll('#editorChoices img')].length===2&&[...document.querySelectorAll('#editorChoices img')].every(i=>i.complete&&i.naturalWidth>0));
  assert.ok(await page.locator('#editorChoices').textContent().then(t=>t.includes('VS Code')&&t.includes('Cursor')));
  const choose=async(id,value)=>{const select=page.locator(id);const index=await select.evaluate((el,v)=>[...el.options].findIndex(o=>o.value===v),value);await select.locator('..').getByRole('combobox').click();await select.locator('..').getByRole('option').nth(index).click()};
  await choose('#language','ar');await page.waitForFunction(()=>document.documentElement.dir==='rtl');
  await choose('#language','uz');await page.waitForFunction(()=>document.documentElement.lang==='uz');
  await choose('#theme','light');assert.equal(await page.locator('html').getAttribute('data-theme'),'light');
  await page.locator('#editorChoices input[value=cursor]').check();
  await page.locator('#next').click();await page.locator('#review').waitFor();
  assert.equal(confirmed,null);assert.equal(await page.locator('#reviewEditors').textContent(),'Cursor');
  await page.locator('#back').click();await page.locator('#configure').waitFor();
  await page.locator('#next').click();await page.locator('#review').waitFor();
  await page.locator('#next').click();await page.locator('#progress').waitFor();await page.waitForFunction(()=>document.querySelector('#setupProgress').value===35);
  await page.locator('#finish').waitFor();assert.equal(confirmed,['uz','install',target,'cursor'].join('\n'));
  assert.equal(await page.locator('#resultIcon').getAttribute('data-result'),'success');
  await page.locator('#next').click();await page.waitForFunction(()=>document.querySelector('#next').disabled);assert.ok(closed);
  operation='remove';status='idle';confirmed=null;closed=false;
  await page.setViewportSize({width:390,height:720});await page.goto(base+'#'+token);await page.reload();
  await page.waitForFunction(()=>document.querySelector('#target').value.length>0);
  assert.equal(await page.locator('#target').getAttribute('readonly'),'');
  assert.equal(await page.locator('#editors').isVisible(),false);
  for(const width of [320,390,768]){await page.setViewportSize({width,height:720});const geometry=await page.evaluate(()=>({width:innerWidth,scrollWidth:document.documentElement.scrollWidth,offenders:[...document.querySelectorAll('body *')].filter(x=>{const r=x.getBoundingClientRect();return r.width&&r.right>innerWidth+1&&getComputedStyle(x).position!=='absolute'}).map(x=>({tag:x.tagName,cls:x.className,right:x.getBoundingClientRect().right})).slice(0,12)}));assert.ok(geometry.scrollWidth<=width,'wizard overflow '+JSON.stringify(geometry))}
  await page.locator('#next').click();await page.locator('#review').waitFor();
  await page.locator('#next').click();await page.locator('#finish').waitFor();
  assert.equal(confirmed,['uz','remove',target,''].join('\n'));
  assert.deepEqual(errors,[]);
  console.log('Graphical setup UI: actual shared stylesheet, language and RTL, theme, consent, review/back, progress, finish, removal and responsive width passed.');
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>server.close());
