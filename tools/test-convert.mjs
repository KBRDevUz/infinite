import {convert} from './ui-convert.mjs';
import assert from 'node:assert/strict';
import fs from 'node:fs';
const input='<article><h1>INFINITE</h1><div class="actions"><button>Save</button><button id="back">Back</button></div></article>';
const css='.actions { display: flex } #back { background: #191b18 } button { background: #eeefe9 }';
const native=convert(input,css);
assert.match(native.source,/row\\nbutton\\taction0\\tprimary\\nbutton\\taction1\\tsecondary/);
assert.ok(!native.json&&!native.source.includes('print('));
const web=convert(input,css,'infy');
assert.equal(JSON.parse(web.json).html,input);
assert.ok(!web.config&&web.source.includes('print('));
for(const bad of ['<script>x</script>','<img src="x">','<p onclick="a">x</p>','<p>x</div>','<div></div>','<button>x</button>'.repeat(65)])assert.throws(()=>convert(bad));
assert.throws(()=>convert(input,'div {position:absolute}'));
assert.match(convert('<p style="font-weight: bold">A &amp; B</p>').source,/heading\\tA & B/);
if(process.argv[2]){
 for(const [key,result] of Object.entries({native,web,static:convert('<p>Hello</p>')})){
  const base=process.argv[2]+'/'+key;
  fs.mkdirSync(base+'/ui',{recursive:true});
  fs.writeFileSync(base+(result.config?'/main.infinite':'/main.infy'),result.source);
  if(result.config)fs.writeFileSync(base+'/ui/native.conf',result.config);
 }
}
for(const [input,expected] of [
 ['<p>&quot;Hello&quot; 👋</p>','Hello'],
 ['<button>O‘zbekiston 🌱</button>','action0'],
 ['<nav><button>Home</button><button>Next</button></nav>','navigation'],
 ['<main><article><section><h2>A</h2></section></article></main>','card'],
 ['<progress max="100" value="44"></progress>','progress\\t44'],
 ['<div style="display:grid"><p>1</p><p>2</p><p>3</p></div>','grid']
])assert.ok(convert(input).source.includes(expected));

assert.throws(()=>convert('<div>'.repeat(12)+'<hr>'+'</div>'.repeat(12)));
assert.match(convert('<hr/>').source,/divider/);
assert.throws(()=>convert('<p>Hi</p>','/*'+'🌱'.repeat(33000)+'*/'));
assert.match(convert('<article><p>Hi</p></article>','article {color-scheme: light}').config,/theme\tlight/);
const form=convert('<form><input type="checkbox" name="Enabled"><input type="checkbox" role="switch" name="Alerts" checked><input type="text" name="Name"><select name="Mode"><option>Low</option><option selected>High</option></select><input type="range" value="45"><button>Save</button></form>','form {width: 520px}');
assert.match(form.config,/width\t520/);
assert.throws(()=>convert('<input type="password" value="test">'));
assert.throws(()=>convert('<input type="date" value="2025-02-31">'));
assert.match(convert('<ul><li>One</li><li>Two</li></ul>').source,/list-item/);
if(process.argv[2]){
 const base=process.argv[2]+'/form';
 fs.mkdirSync(base+'/ui',{recursive:true});
 fs.writeFileSync(base+'/main.infinite',form.source);
 fs.writeFileSync(base+'/ui/native.conf',form.config);
}
assert.match(convert('<div><!-- example --><label>Photo<input type="file"></label><time></time></div>').source,/widget\\tfile.*widget\\tclock/);
assert.match(convert('<ruby>無限<rt>むげん</rt></ruby>').source,/caption\\tむげん.*heading\\t無限/);
assert.match(convert('<label>Ism<input></label>').config,/string\tIsm/);
assert.match(convert('<button class="save primary">Save</button>','button.save.primary, #ok {background:#191b18}').source,/secondary/);
assert.throws(()=>convert('<ruby><rt>read</rt></ruby>'));
assert.throws(()=>convert('<input type="file" src="x">'));
assert.match(convert('<article><div><button>Go</button></div></article>','article div > button{background:#191b18}').source,/secondary/);
assert.match(convert('<audio controls></audio><video controls></video>').source,/media\\nwidget\\tmedia/);
assert.match(convert('<svg viewBox="0 0 200 100"><path d="M0 0 L200 100Z"/></svg>').source,/draw:0,0 1000,1000 0,0/);
assert.match(convert('<svg><circle cx="20" cy="30" r="10"/><polyline points="1,2 3,4"/></svg>').source,/draw:/);
assert.match(convert('<math><mfrac><msqrt><mi>x</mi></msqrt><msup><mi>y</mi><mn>2</mn></msup></mfrac></math>').source,/√\(x\).*divider.*y²/);
assert.match(convert('<iframe srcdoc="&lt;h1&gt;Local&lt;/h1&gt;"></iframe>').source,/panel\\nheading\\tLocal/);
assert.match(convert('<embed src="data:text/html,%3Cp%3ELocal%3C%2Fp%3E">').source,/text\\tLocal/);
assert.match(convert('<p>'+'a'.repeat(1000)+'</p>','/*'+'b'.repeat(65000)+'*/').source,/aaaa/);
for(const bad of ['<embed src="https://example.org">','<object data="file:///tmp/x"></object>','<svg><path d="M0"/></svg>','<svg><path d="M0 0 A1 2"/></svg>','<math><msup><mi>x</mi></msup></math>','<iframe srcdoc="&lt;script&gt;bad()&lt;/script&gt;"></iframe>'])assert.throws(()=>convert(bad));

assert.match(convert('<div><label for="q">Find</label><input id="q"></div>').config,/string\tFind/);
assert.match(convert('<section><p>A</p><p>B</p></section>','section {gap:36px}').config,/gap\t36/);
assert.throws(()=>convert('<div><button>OK</button></div>','div >> button {display:none}'));
assert.match(convert('<dialog><meter value="0.5"></meter></dialog>','dialog{background:#182235;color:#aabbcc;padding:12px;border-radius:14px}').config,/radius\t14/);
assert.throws(()=>convert('','','infinite','fetch("url")'));
assert.throws(()=>convert('','','infinite','const x=1; x++;'));
assert.match(convert('','','infinite','let x=0;while(x<3){x++;}console.log(x);').source,/print/);
assert.equal(convert('<button>x</button>'.repeat(64)).config.split('\nevent\t').length,65);
assert.ok(convert('<p>x</p>'.repeat(200)).source);
assert.ok(convert('<div>'.repeat(11)+'<hr>'+'</div>'.repeat(11)).source);
const loops='function twice(n){return n*2;} let total=0; for(let i=1;i<=6;++i){total+=twice(i);} console.log(Math.max(1,total));';
const compiled=convert('','','infinite',loops);
assert.match(compiled.source,/fn twice\(n: int\)/);
assert.throws(()=>convert('','','infinite','let v=0; while(true){fetch(v);}'));
assert.throws(()=>convert('','','infinite','let v=0; console.log(v.constructor);'));
const direct=convert('<output id="v"></output><button id="add">Add</button><button id="reset">Reset</button>','','infinite','let n=0;document.querySelector("#add").onclick=()=>{n+=5;document.querySelector("#v").innerText=n;};document.getElementById("reset").onclick=function(){n=0;document.getElementById("v").textContent=n;};');
assert.match(direct.source,/return state \+ 5/);
if(process.argv[2])fs.writeFileSync(process.argv[2]+'/loops.infy',compiled.source);
const arrow=convert('','','infinite','const sum=(x,y)=>x+y; const twice=n=>n*2; console.log(Math.max(1,2,twice(sum(10,11))));');
assert.match(arrow.source,/fn sum\(x: int, y: int\) -> int/);
assert.match(arrow.source,/int.max\(int.max\(1, 2\), twice\(sum\(10, 11\)\)\)/);
const strings=convert('','','infinite',String.raw`const title='  Don\'t  '; console.log(title.trim().toUpperCase().length);`);
assert.match(strings.source,/text.len\(text.upper\(text.trim\(title\)\)\)/);
assert.throws(()=>convert('','','infinite','const value="x"; console.log(value.constructor());'));
assert.throws(()=>convert('','','infinite','const f = n => eval(n); console.log(f(1));'));
const dom=convert('<output id="v"></output><button id="inc">+</button>','','infinite',`
 const out=document.getElementById('v');
 let n=-1;
 const button=document.querySelector('#inc');
 button.onclick=()=>{n=n+2;out.textContent=n;};
`);
assert.match(dom.config,/state\tint\t-1/);
assert.match(dom.source,/return state \+ 2/);
const cssUI=convert('<section><h2>Test</h2><button>Save</button></section>','section{background:#abc;gap:.5rem}h2{font-size:1.5rem}button{background:rgb(17, 34, 51);height:3rem}');
for(const field of ['accent\t#112233','heading-size\t24','gap\t8','background\t#aabbcc','control-height\t48'])assert.ok(cssUI.config.includes(field),field);
const loop=convert('','','infinite','let sum=0; for(const n of [1,-2,4]){sum+=n;} console.log(sum);');
assert.equal(loop.source.match(/let n =/g).length,3);
assert.match(loop.source,/let n = -2;/);
for(const invalid of ['for(const n of [foo()]){}','for(const n of [1]){n++;}', 'for(let n of ['+'1,'.repeat(65)+']){}']){
 assert.throws(()=>convert('','','infinite',invalid));
}
const compact=convert('<div style="display:inline-flex"><button>Save</button><button>Edit</button></div>');
assert.match(compact.source,/inline\\nbutton\\taction0\\tprimary\\nbutton\\taction1\\tprimary/);
assert.match(convert('<div style="display:inline-flex;flex-direction:column"><button>Save</button></div>').source,/column\\nbutton/);
