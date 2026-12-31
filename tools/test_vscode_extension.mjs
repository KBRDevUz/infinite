import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {createRequire} from 'node:module';
import {fileURLToPath} from 'node:url';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../Extension/vscode');
const read=(file)=>JSON.parse(fs.readFileSync(path.join(root,file),'utf8'));
const require=createRequire(import.meta.url);
const lex=require(path.join(root,'editor-tools.js'));
const text='fn helper(x: int) -> int { return x; }\nfn main() { let value = 1; if true { let value = 2; print(value); } print(value); }';
const a=lex.scan(text);
assert.equal(lex.symbolAt(a,text.indexOf('print(value)')+6,'value').start,text.indexOf('value = 2'));
assert.equal(lex.symbolAt(a,text.lastIndexOf('print(value)')+6,'value').start,text.indexOf('value = 1'));
assert(lex.visible(a,text.indexOf('return x')).some(s=>s.name==='x'));
const shadow=lex.referencesAt(a,text.indexOf('print(value)')+6,'value');
assert.deepEqual(shadow.map(r=>r.start),[text.indexOf('value = 2'),text.indexOf('print(value)')+6]);
assert.deepEqual(lex.referencesAt(a,text.lastIndexOf('print(value)')+6,'value',false).map(r=>r.start),[text.lastIndexOf('print(value)')+6]);
const block='fn main() {\n // }\n let x = "{ }";\n if true {\n print(x);\n }\n}';
assert.equal(lex.foldingRanges(lex.scan(block)).length,2);
assert.equal(lex.foldingRanges(lex.scan('fn main() {')).length,0);
const fields='fn main() { let a = 1; print(a); print(item.a); print("a"); }';
assert.equal(lex.referencesAt(lex.scan(fields),fields.indexOf('let a')+4,'a').length,2);
const commented='// fn fake() {\nfn main() { let text = "fn fake()"; }';
assert(!lex.scan(commented).symbols.some(s=>s.name==='fake'));
assert(lex.ignoredAt(lex.scan('// hello'),8));
const call='stats.mean([1.0, 2.0], helper(4), ';
assert.deepEqual(lex.callAt(lex.scan(call),call.length),{name:'stats.mean',parameter:2});
const generic='identity::<array<int>>(';
assert.deepEqual(lex.callAt(lex.scan(generic),generic.length),{name:'identity',parameter:0});
assert.deepEqual(lex.parameters('map(a: array<int>, b: int) -> int'),['a: array<int>','b: int']);
assert.deepEqual(lex.parseCatalog('stats.mean(samples: floats) -> float — Mean')[0],{name:'stats.mean',signature:'stats.mean(samples: floats) -> float',description:'Mean'});
const pkg=read('package.json'), nls=read('package.nls.json'), keys=Object.keys(nls).sort();
assert.equal(pkg.version,'0.2.5');
assert(pkg.contributes.commands.some(c=>c.command==='infinite.buildDesktop'));
assert.deepEqual(pkg.contributes.languages[0].extensions,['.infy','.infinite']);
for(const lang of ['uz','ru','zh','es','hi','ar','fr','pt','de','ja']){
  const localized=read('package.nls.'+lang+'.json');assert.deepEqual(Object.keys(localized).sort(),keys);assert(Object.values(localized).every(v=>typeof v==='string'&&v.trim()));
}
for(const ref of JSON.stringify(pkg).matchAll(/"%([^%]+)%"/g))assert(nls[ref[1]],'missing '+ref[1]);
for(const item of [...pkg.contributes.grammars,...pkg.contributes.snippets,...pkg.contributes.themes])assert(fs.existsSync(path.join(root,item.path)));
for(const size of [32,128]){
 const png=fs.readFileSync(path.join(root,'icons/infinite-'+size+'.png'));
 assert.equal(png.subarray(1,4).toString(),'PNG');assert.equal(png.readUInt32BE(16),size);assert.equal(png.readUInt32BE(20),size);
}
const grammar=read('syntax.json');assert.equal(grammar.scopeName,'source.infinite');assert.deepEqual(grammar.fileTypes,['infy','infinite']);
for(const group of ['comments','strings','declarations','numbers','keywords','types','calls','operators','punctuation'])assert(grammar.repository[group]);
for(const theme of pkg.contributes.themes)assert(read(theme.path).tokenColors.length>=8);
assert(Object.keys(read('snippets/infinite.json')).length>=10);
console.log('VSIX lexical assistance, scope, catalog, grammar, themes, snippets, 11 locales and icon dimensions verified.');
