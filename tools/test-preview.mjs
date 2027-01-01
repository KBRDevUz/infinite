import {previewProgram} from './ui-preview.mjs';
import {convert} from './ui-convert.mjs';
import fs from 'node:fs';
import assert from 'node:assert/strict';
const base='uilibs/native-samples/';
const read=f=>fs.readFileSync(base+f,'utf8');
let count=0;
for(const [key,item] of Object.entries(JSON.parse(read('catalog.json')))){
 if(!item.path)continue;
 const program=previewProgram(read(key+'/main.infy'),read(key+'/ui/native.conf'));
 assert.ok(program.root.length,key);count++;
}
const example=convert('<button>Run</button>');
const p=previewProgram(example.source,example.config);
assert.ok(p.dispatch('action0',true).tree.endsWith('Run'));
assert.throws(()=>p.dispatch('action0','false'));
assert.equal(previewProgram('fn main() { print(2 + 3 * 4); }').output,'14\n');
assert.throws(()=>previewProgram('fn main() { print(fetch("x")); }'));
assert.throws(()=>previewProgram('fn loop() -> int { return loop(); } fn main() { print(loop()); }'));
assert.throws(()=>previewProgram(example.source.replace('button','script'),example.config));
console.log(count,'native catalog previews');
const form=convert('<form><input type="checkbox"><input role="switch" type="checkbox" checked><input name="User"><button>Save</button></form>');
const native=previewProgram(form.source,form.config);
native.dispatch('field0',true);
native.dispatch('field2','O‘zbekcha 😀');
const state=native.dispatch('action3',true).tree;
assert.match(state,/checkbox\tfield0\ttrue\nswitch\tfield1\ttrue\ninput\tfield2\tO‘zbekcha 😀/);
assert.ok(state.endsWith('Save'));
assert.equal(count,52);
const widget=convert('<time></time>');
assert.throws(()=>previewProgram(widget.source.replace('clock','url'),widget.config));
const graphics=convert('<svg><line x2="200" y2="100"/></svg><audio controls></audio>');
assert.match(previewProgram(graphics.source,graphics.config).tree,/draw:0,0 1000,1000\nwidget\tmedia/);
for(const bad of ['1001,0 0,0','1,1','0,0 nan,0','0,0 1,1/','http://example.org']){
 assert.throws(()=>previewProgram(graphics.source.replace('0,0 1000,1000',bad),graphics.config));
}
const choice=convert('<div><input type="radio" name="plan" value="One" checked><input type="radio" name="plan" value="Two"></div>');
const radios=previewProgram(choice.source,choice.config);
assert.match(radios.tree,/button\tfield0\tprimary/);
assert.match(radios.dispatch('field1',true).tree,/button\tfield0\toutline\nbutton\tfield1\tprimary/);
const grouped=previewProgram(read('buttonGroup/main.infy'),read('buttonGroup/ui/native.conf'));
assert.match(grouped.dispatch('prev',true).tree,/button\titem2\tprimary/);
assert.match(grouped.dispatch('next',true).tree,/button\titem0\tprimary/);
const nav=previewProgram(read('navigationBar/main.infy'),read('navigationBar/ui/native.conf'));
assert.match(nav.dispatch('explore',true).tree,/button\texplore\tprimary/);
