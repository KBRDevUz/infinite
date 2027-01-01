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
for(const bad of ['<script>x</script>','<img src="x">','<p onclick="a">x</p>','<p>x</div>','<div></div>','<button>x</button>'.repeat(33)])assert.throws(()=>convert(bad));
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

assert.throws(()=>convert('<div>'.repeat(8)+'<hr>'+'</div>'.repeat(8)));
assert.match(convert('<hr/>').source,/divider/);
assert.throws(()=>convert('<p>Hi</p>','/*'+'🌱'.repeat(8500)+'*/'));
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
