// Browser QA on a real Chromium engine. Run after node tools/docs-site.mjs.
// Install pinned Playwright in a temporary prefix; CI sets NODE_PATH.
const {chromium}=require('playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const http=require('node:http');
const root=path.resolve(__dirname,'../page');
const mime={'.html':'text/html; charset=utf-8','.css':'text/css','.js':'application/javascript','.svg':'image/svg+xml','.json':'application/json','.inf':'text/plain; charset=utf-8'};
const server=http.createServer((req,res)=>{
 try{
  let file=path.resolve(root,'.'+decodeURIComponent(new URL(req.url,'http://localhost').pathname));
  if(file!==root&&!file.startsWith(root+path.sep))throw Error('invalid path');
  if(fs.statSync(file).isDirectory())file=path.join(file,'index.html');
  res.writeHead(200,{'Content-Type':mime[path.extname(file)]||'text/plain'});res.end(fs.readFileSync(file));
 }catch{res.writeHead(404);res.end('Not found');}
});
(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 const base='http://127.0.0.1:'+server.address().port+'/';
 const browser=await chromium.launch();
 try{
  const context=await browser.newContext({viewport:{width:1440,height:960},colorScheme:'dark',permissions:['clipboard-read','clipboard-write']});
  const page=await context.newPage();const errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  page.on('response',r=>{if(r.url().startsWith(base)&&r.status()>=400&&!r.url().endsWith('/favicon.ico'))errors.push(r.status()+' '+r.url());});
  await page.goto(base+'uz/');
  assert.equal(await page.locator('html').getAttribute('lang'),'uz');
  assert.ok(await page.locator('.tok-keyword').count());
  const keyword=await page.locator('.tok-keyword').first().evaluate(x=>getComputedStyle(x).color);
  const normal=await page.locator('pre code').first().evaluate(x=>getComputedStyle(x).color);
  assert.notEqual(keyword,normal);
  await page.locator('[data-copy]').first().click();
  assert.ok((await page.evaluate(()=>navigator.clipboard.readText())).includes('fn main'));
  await page.selectOption('#site-theme','light');
  assert.equal(await page.locator('html').getAttribute('data-theme'),'light');
  assert.equal(await page.locator('html').evaluate(x=>getComputedStyle(x).colorScheme),'light');
  await page.goto(base+'uz/libs/');
  assert.equal(await page.locator('html').getAttribute('data-theme'),'light');
  assert.equal(await page.locator('[data-library]:visible').count(),28);
  await page.fill('#lib-search','geomx');assert.equal(await page.locator('[data-library]:visible').count(),1);
  await page.fill('#lib-search','no-match');assert.equal(await page.locator('#lib-empty').isVisible(),true);
  await page.goto(base+'uz/installation/');
  assert.equal(await page.locator('.checksum').count(),3);
  await page.goto(base+'uz/uilibs/');
  await page.locator('[data-open-dialog]').click();assert.equal(await page.locator('#ui-dialog').evaluate(x=>x.open),true);
  await page.locator('#ui-dialog button').click();assert.equal(await page.locator('#ui-dialog').evaluate(x=>x.open),false);
  await page.locator('[data-demo-range]').fill('80');assert.equal(await page.locator('[data-range-output]').textContent(),'80');
  await page.selectOption('#site-language','../../ar/uilibs/');
  await page.waitForURL('**/ar/uilibs/');assert.equal(await page.locator('html').getAttribute('dir'),'rtl');
  assert.equal(await page.locator('html').evaluate(x=>getComputedStyle(x).direction),'rtl');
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
  console.log('Chromium: syntax colors, clipboard, appearance, filtering, dialog, range, locale routing, RTL, mobile navigation and widths passed.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>server.close());
