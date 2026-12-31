'use strict';
const vscode = require('vscode');
const {spawn} = require('child_process');
const fs = require('fs');
const path = require('path');
const os = require('os');
const readline = require('readline');
const lexical = require('./editor-tools');
const langs = ['en','uz','ru','zh','es','hi','ar','fr','pt','de','ja'];
function locale() {
  const choice=vscode.workspace.getConfiguration('infinite').get('locale','auto');
  if(langs.includes(choice))return choice;
  const editor=vscode.env.language.toLowerCase().split(/[-_]/)[0];
  return langs.includes(editor)?editor:'en';
}
function labels() {
  const id=locale();
  try{return require(id==='en'?'./package.nls.json':'./package.nls.'+id+'.json');}
  catch(_){return require('./package.nls.json');}
}
function tr(key){return labels()[key]||key;}
function executable() {
  // Workspace-controlled executable overrides are deliberately not honored.
  const setting=vscode.workspace.getConfiguration('infinite').inspect('executable');
  const configured=setting?.globalValue||setting?.defaultValue||'inf';
  if(configured!=='inf')return configured;
  const isWin=process.platform==='win32', exe=isWin?'inf.exe':'inf';
  const state=process.env.INFINITE_STATE_DIR || (isWin?path.join(process.env.LOCALAPPDATA||os.homedir(),'INFINITE-data'):
    process.platform==='darwin'?path.join(os.homedir(),'Library','Application Support','INFINITE'):
    path.join(process.env.XDG_STATE_HOME||path.join(os.homedir(),'.local','state'),'infinite'));
  try {
    const marker=path.join(state,'install-location.txt'), meta=fs.lstatSync(marker);
    if(meta.isFile()&&!meta.isSymbolicLink()&&meta.size<8192){
      const root=fs.readFileSync(marker,'utf8').trim();
      if(path.isAbsolute(root)&&fs.existsSync(path.join(root,'.infinite-install'))&&fs.existsSync(path.join(root,exe)))return path.join(root,exe);
    }
  }catch(_){/* fall back to standard destinations/PATH */}
  const candidates=isWin?[path.join(process.env.LOCALAPPDATA||os.homedir(),'Programs','INFINITE',exe),'C:\\infinite\\inf.exe']:[path.join(os.homedir(),'.local','share','infinite',exe)];
  return candidates.find(x=>fs.existsSync(x))||'inf';
}
function command(args, {input='',timeout=5000,token,cwd}={}) {
  return new Promise((resolve,reject)=>{
    if(token?.isCancellationRequested)return reject(new Error('Cancelled'));
    const proc=spawn(executable(),args,{shell:false,windowsHide:true,cwd});
    const stdout=[],stderr=[];
    let total=0, settled=false;
    let cancellation;
    const finish=(error,result)=>{
      if(settled)return;
      settled=true;
      clearTimeout(timer);
      cancellation?.dispose();
      if(error)reject(error);else resolve(result);
    };
    const stop=error=>{proc.kill();finish(error);};
    const timer=setTimeout(()=>stop(new Error(tr('runtime.timeout'))),timeout);
    cancellation=token?.onCancellationRequested(()=>stop(new Error('Cancelled')));
    function collect(chunk,target){
      total+=chunk.length;
      if(total>2*1024*1024){stop(new Error(tr('runtime.limit')));return;}
      target.push(chunk);
    }
    proc.stdout.on('data',v=>collect(v,stdout));
    proc.stderr.on('data',v=>collect(v,stderr));
    proc.on('error',e=>finish(e));
    proc.stdin.on('error',()=>{});
    proc.on('close',code=>finish(null,{code,stdout:Buffer.concat(stdout).toString('utf8'),stderr:Buffer.concat(stderr).toString('utf8')}));
    proc.stdin.end(input);
  });
}
function isSource(file){return ['.infy','.infinite'].includes(path.extname(file));}
function isLocal(doc){return doc.languageId==='infinite'&&doc.uri.scheme==='file'&&isSource(doc.uri.fsPath);}
function projectFor(doc){
  if(!isLocal(doc))return undefined;
  const folder=vscode.workspace.getWorkspaceFolder(doc.uri);
  if(!folder||folder.uri.scheme!=='file')return undefined;
  const limit=path.resolve(folder.uri.fsPath);
  let current=path.dirname(path.resolve(doc.uri.fsPath));
  for(let i=0;i<32;i++){
    const rel=path.relative(limit,current);
    if(rel==='..'||rel.startsWith('..'+path.sep)||path.isAbsolute(rel))break;
    const manifest=path.join(current,'inf.toml');
    try{
      const stat=fs.lstatSync(manifest);
      if(stat.isFile()&&!stat.isSymbolicLink()&&stat.size<=65536){
        const body=fs.readFileSync(manifest,'utf8');
        if(!/^\s*kind\s*=\s*"lib"\s*$/m.test(body))return current;
      }
    }catch(_){}
    if(current===limit||current===path.dirname(current))break;
    current=path.dirname(current);
  }
}
function normalize(p){const value=path.resolve(p);return process.platform==='win32'?value.toLowerCase():value;}
function diagnostic(text,doc,project){
  const line=text.trim().split(/\r?\n/)[0]||tr('runtime.failed');
  const match=/^error: (?:(.+):)?(\d+):(\d+): (.*)$/.exec(line);
  if(project&&match?.[1]){
    const location=path.isAbsolute(match[1])?match[1]:path.resolve(project,match[1]);
    if(normalize(location)!==normalize(doc.uri.fsPath))return undefined;
  }
  // Do not invent locations for a project-level dependency/manifest error.
  if(project&&!match?.[1])return undefined;
  const row=Math.max(0,Math.min(doc.lineCount-1,match?Number(match[2])-1:0));
  const chars=[...doc.lineAt(row).text];
  const column=chars.slice(0,Math.max(0,match?Number(match[3])-1:0)).join('').length;
  const range=new vscode.Range(row,column,row,Math.min(column+1,doc.lineAt(row).text.length));
  const result=new vscode.Diagnostic(range,match?match[4]:line,vscode.DiagnosticSeverity.Error);
  result.source='INFINITE';return result;
}
class Adapter {
  constructor() {
    this.emitter = new vscode.EventEmitter();
    this.onDidSendMessage = this.emitter.event;
    this.seq = 1; this.frames = []; this.breakpoints = []; this.configured = false;
    this.paused = false; this.terminated = false;
  }
  send(message) {this.emitter.fire({seq:this.seq++, ...message});}
  reply(request, body, success = true, message) {
    this.send({type:'response',request_seq:request.seq,command:request.command,success,body,message});
  }
  event(event, body) {this.send({type:'event',event,body});}
  write(line) {if (this.proc && !this.proc.stdin.destroyed) this.proc.stdin.write(line + '\n');}
  syncBreaks() {
    this.write('clear-all');
    for (const line of this.breakpoints) this.write('break ' + line);
  }
  finish() {
    if (!this.terminated) {this.terminated = true; this.event('terminated');}
  }
  start(config) {
    this.program = config.program;
    this.stopOnEntry = config.stopOnEntry !== false;
    this.proc = spawn(executable(), ['debug', this.program, '--machine'], {shell:false,windowsHide:true});
    this.proc.stdin.on('error', () => {});
    const lines = readline.createInterface({input:this.proc.stdout});
    lines.on('line', text => {
      let event;
      try {event=JSON.parse(text);} catch (_) {this.event('output',{category:'console',output:text+'\n'});return;}
      if (event.event==='stopped') {
        this.frames=event.frames; this.paused=true;
        if (this.configured) this.onStop();
      } else if (event.event==='output') this.event('output',{category:'stdout',output:event.text});
      else if (event.event==='terminated') this.finish();
    });
    this.proc.stderr.on('data', data => this.event('output',{category:'stderr',output:data.toString()}));
    this.proc.on('error', error => {this.event('output',{category:'stderr',output:error.message+'\n'});this.finish();});
    this.proc.on('close', () => this.finish());
  }
  onStop() {
    this.syncBreaks();
    if (!this.started) {
      this.started=true;
      if (!this.stopOnEntry) {this.paused=false;this.write('continue');return;}
    }
    this.event('stopped',{reason:'breakpoint',threadId:1,allThreadsStopped:true});
  }
  handleMessage(req) {
    if(req.type!=='request')return;
    const a=req.arguments||{};
    switch(req.command){
      case 'initialize':
        this.reply(req,{supportsConfigurationDoneRequest:true,supportsTerminateRequest:true});break;
      case 'launch':
        if(typeof a.program!=='string'||!isSource(a.program)){this.reply(req,{},false,'Select an .infy or .infinite file');break;}
        this.start(a);this.reply(req);this.event('initialized');break;
      case 'setBreakpoints':{
        const same=a.source&&path.resolve(a.source.path||'')===path.resolve(this.program||'');
        if(same){this.breakpoints=(a.breakpoints||[]).map(b=>Number(b.line)).filter(n=>Number.isInteger(n)&&n>0);if(this.paused)this.syncBreaks();}
        this.reply(req,{breakpoints:(a.breakpoints||[]).map(b=>({verified:!!same,line:b.line,message:same?'Pending executable line':'Only the launch file is supported'}))});break;
      }
      case 'configurationDone':
        this.configured=true;this.reply(req);if(this.paused)this.onStop();break;
      case 'threads':this.reply(req,{threads:[{id:1,name:'IR VM'}]});break;
      case 'stackTrace':this.reply(req,{stackFrames:this.frames.map((f,i)=>({id:i+1,name:f.function,line:f.line,column:f.column,source:{path:this.program}})),totalFrames:this.frames.length});break;
      case 'scopes':this.reply(req,{scopes:[{name:'IR local slots',variablesReference:a.frameId,expensive:false}]});break;
      case 'variables':{
        const frame=this.frames[a.variablesReference-1];
        this.reply(req,{variables:frame?frame.locals.map(v=>({name:v.name+' ['+v.slot+']',type:v.type,value:v.value,variablesReference:0})):[]});break;
      }
      case 'evaluate':{
        const frame=this.frames[(a.frameId||1)-1];
        const variable=frame&&frame.locals.find(v=>v.name===a.expression);
        this.reply(req,variable?{result:variable.value,type:variable.type,variablesReference:0}:{},!!variable,variable?undefined:'Only local variable inspection is supported');break;
      }
      case 'continue':case 'next':case 'stepIn':case 'stepOut':{
        if(!this.paused||req.command==='stepOut'){this.reply(req,{},false,'Step-out or running pause is not supported');break;}
        this.paused=false;this.write(req.command==='stepIn'?'step':req.command);this.reply(req,{allThreadsContinued:true});break;
      }
      case 'disconnect':case 'terminate':this.reply(req);this.dispose();break;
      default:this.reply(req,{},false,'Not supported');
    }
  }
  dispose(){if(this.proc){this.proc.kill();this.proc=null;}this.finish();this.emitter.dispose();}
}

function activate(context) {
  const diagnostics=vscode.languages.createDiagnosticCollection('infinite');
  const output=vscode.window.createOutputChannel('INFINITE');
  const status=vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right,50);
  status.command='infinite.check';
  const tasks=new Map(), analysisCache=new WeakMap();
  let catalog=[],catalogEpoch=0;
  function analysis(doc){
    let cached=analysisCache.get(doc);
    if(cached?.version!==doc.version){cached={version:doc.version,value:lexical.scan(doc.getText())};analysisCache.set(doc,cached);}
    return cached.value;
  }
  function displayStatus(){
    const doc=vscode.window.activeTextEditor?.document;
    if(!doc||doc.languageId!=='infinite'||(doc.uri.scheme==='file'&&!isLocal(doc))){status.hide();return;}
    const item=tasks.get(doc.uri.toString());
    status.text='$(symbol-misc) INFINITE'+(item?.state?' · '+item.state:'');
    status.tooltip=tr('command.check');status.show();
  }
  async function refresh(){
    const epoch=++catalogEpoch;
    try {
      const bundled=path.join(context.extensionPath,'catalog.txt');
      if(fs.existsSync(bundled))catalog=lexical.parseCatalog(fs.readFileSync(bundled,'utf8'));
      const result=await command(['builtins']);
      if(epoch===catalogEpoch&&result.code===0){const live=lexical.parseCatalog(result.stdout);if(live.length)catalog=live;}
    }catch(_){/* Bundled exact catalog remains available even without a running CLI. */}
  }
  refresh();
  function clearTask(key){
    const prior=tasks.get(key);
    if(prior){tasks.delete(key);clearTimeout(prior.timer);prior.source.cancel();prior.source.dispose();}
  }
  function schedule(doc){
    if(doc.languageId!=='infinite'||(doc.uri.scheme==='file'&&!isLocal(doc)))return;
    const key=doc.uri.toString();clearTask(key);
    diagnostics.delete(doc.uri);
    if(!vscode.workspace.isTrusted||!vscode.workspace.getConfiguration('infinite').get('diagnostics',true))return;
    if(doc.lineCount>100000)return;
    const source=new vscode.CancellationTokenSource(), version=doc.version;
    const item={source,state:tr('runtime.checking')};tasks.set(key,item);displayStatus();
    item.timer=setTimeout(async()=>{
      try{
        const project=projectFor(doc);
        if(project&&doc.isDirty){item.state=tr('runtime.saveProject');return;}
        const result=project
          ?await command(['check',project],{token:source.token,cwd:project})
          :await command(['check-stdin'],{input:doc.getText(),token:source.token});
        if(source.token.isCancellationRequested||doc.isClosed||doc.version!==version)return;
        if(result.code===0){item.state=tr('runtime.ok');return;}
        const entry=diagnostic(result.stderr,doc,project);
        if(entry)diagnostics.set(doc.uri,[entry]);
        else {output.appendLine(result.stderr.trim());item.state=tr('runtime.projectError');return;}
        item.state=tr('runtime.error');
      }catch(error){
        if(!source.token.isCancellationRequested&&!doc.isClosed&&doc.version===version){
          item.state=tr('runtime.unavailable');output.appendLine(error.message);
        }
      }finally{if(tasks.get(key)===item)displayStatus();}
    },250);
  }
  async function action(mode, extra=[]){
    if(!vscode.workspace.isTrusted)return;
    const doc=vscode.window.activeTextEditor?.document;
    if(!doc||!isLocal(doc)){vscode.window.showWarningMessage(tr('runtime.select'));return;}
    if(doc.isDirty&&!await doc.save())return;
    const target=projectFor(doc)||doc.uri.fsPath;
    output.show(true);
    output.appendLine('> inf '+[mode,target,...extra].map(v=>JSON.stringify(v)).join(' '));
    await vscode.window.withProgress({location:vscode.ProgressLocation.Notification,title:'INFINITE: '+mode,cancellable:true},async(_,token)=>{
      try{
        const result=await command([mode,target,...extra],{timeout:120000,token,cwd:projectFor(doc)||path.dirname(doc.uri.fsPath)});
        output.append(result.stdout+result.stderr);
        if(result.code!==0)vscode.window.showErrorMessage(tr('runtime.failed'));
        else if(mode==='check')vscode.window.showInformationMessage(tr('runtime.ok'));
      }catch(error){if(!token.isCancellationRequested)vscode.window.showErrorMessage(error.message);}
    });
  }
  function wordRange(doc,pos){return doc.getWordRangeAtPosition(pos,/[A-Za-z_][A-Za-z_0-9]*(?:\.[A-Za-z_0-9]*)*/);}
  const commands={
    check:()=>action('check'),
    run:()=>action('run'),
    runOptimized:()=>action('run-opt'),
    runIr:()=>action('run-ir'),
    inspect:()=>action('inspect'),
    verify:()=>action('verify',['--native']),
    showIr:()=>action('ir-opt'),
    buildDesktop:async()=>{
      if(!vscode.workspace.isTrusted)return;
      const doc=vscode.window.activeTextEditor?.document;
      if(!doc||!isLocal(doc)){vscode.window.showWarningMessage(tr('runtime.select'));return;}
      // Explicit action, output is selected by the user, never overwritten.
      const folder=path.dirname(doc.uri.fsPath),name=path.basename(doc.uri.fsPath,path.extname(doc.uri.fsPath))+(process.platform==='win32'?'.exe':'-app');
      const target=await vscode.window.showSaveDialog({defaultUri:vscode.Uri.file(path.join(folder,name)),title:tr('command.buildDesktop')});
      if(target?.scheme!=='file')return;
      if(fs.existsSync(target.fsPath)){vscode.window.showWarningMessage(tr('runtime.exists'));return;}
      await action('build',['-o',target.fsPath,'--engine','infinite','--ui','native']);
    },
    buildNative:async()=>{
      const doc=vscode.window.activeTextEditor?.document;
      if(!doc||!isLocal(doc)){vscode.window.showWarningMessage(tr('runtime.select'));return;}
      const folder=path.dirname(doc.uri.fsPath),name=path.basename(doc.uri.fsPath,path.extname(doc.uri.fsPath))+(process.platform==='win32'?'.exe':'-native');
      const target=await vscode.window.showSaveDialog({defaultUri:vscode.Uri.file(path.join(folder,name)),title:tr('command.buildNative')});
      if(target?.scheme==='file'){
        if(fs.existsSync(target.fsPath)){vscode.window.showWarningMessage(tr('runtime.exists'));return;}
        await action('build-native',['-o',target.fsPath]);
      }
    },
    doctor:async()=>{
      try{const r=await command(['doctor'],{timeout:20000});output.append(r.stdout+r.stderr);output.show(true);}
      catch(error){vscode.window.showErrorMessage(error.message);}
    },
    shell:()=>{if(vscode.workspace.isTrusted)vscode.window.createTerminal({name:'INFINITE',shellPath:executable(),shellArgs:['shell']}).show();},
    docs:()=>vscode.env.openExternal(vscode.Uri.parse('https://kbrdevuz.github.io/infinite/'+(locale()==='ja'?'en':locale())+'/docs/')),
    settings:()=>vscode.commands.executeCommand('workbench.action.openSettings','@ext:KBRDevUz.infinite-language')
  };
  context.subscriptions.push(diagnostics,output,status,{dispose(){for(const key of tasks.keys())clearTask(key);tasks.clear();}},
    ...Object.entries(commands).map(([id,fn])=>vscode.commands.registerCommand('infinite.'+id,fn)),
    vscode.workspace.onDidOpenTextDocument(schedule),
    vscode.workspace.onDidSaveTextDocument(schedule),
    vscode.workspace.onDidChangeTextDocument(e=>schedule(e.document)),
    vscode.workspace.onDidCloseTextDocument(doc=>{const key=doc.uri.toString();clearTask(key);tasks.delete(key);diagnostics.delete(doc.uri);}),
    vscode.window.onDidChangeActiveTextEditor(displayStatus),
    vscode.workspace.onDidChangeConfiguration(e=>{if(e.affectsConfiguration('infinite')){refresh();vscode.workspace.textDocuments.forEach(schedule);}}),
    vscode.languages.registerCompletionItemProvider('infinite',{provideCompletionItems(doc,pos){
      const a=analysis(doc),offset=doc.offsetAt(pos);
      if(lexical.ignoredAt(a,offset))return [];
      const range=wordRange(doc,pos);
      const items=new Map();
      for(const c of catalog){
        const item=new vscode.CompletionItem(c.name,vscode.CompletionItemKind.Function);item.detail=c.signature;item.documentation=c.description;if(range)item.range=range;
        items.set(c.name,item);
      }
      for(const word of [...lexical.KEYWORDS,...lexical.TYPES]){
        const item=new vscode.CompletionItem(word,lexical.TYPES.includes(word)?vscode.CompletionItemKind.TypeParameter:vscode.CompletionItemKind.Keyword);
        if(range)item.range=range;items.set(word,item);
      }
      for(const s of lexical.visible(a,offset)){
        const name=s.qualified||s.name,kind=s.kind==='function'?vscode.CompletionItemKind.Function:s.kind==='type'?vscode.CompletionItemKind.Class:vscode.CompletionItemKind.Variable;
        const item=new vscode.CompletionItem(name,kind);item.detail=s.signature;item.sortText='0'+name;if(range)item.range=range;items.set(name,item);
      }
      return [...items.values()];
    }},'.'),
    vscode.languages.registerHoverProvider('infinite',{provideHover(doc,pos){
      const a=analysis(doc),offset=doc.offsetAt(pos),range=wordRange(doc,pos);
      if(!range||lexical.ignoredAt(a,offset))return undefined;
      const word=doc.getText(range);
      const symbol=lexical.symbolAt(a,offset,word);
      const info=symbol||catalog.find(x=>x.name===word);
      if(!info)return undefined;
      const markdown=new vscode.MarkdownString();markdown.appendCodeblock(info.signature||word,'infinite');
      if(info.description)markdown.appendText('\n'+info.description);
      return new vscode.Hover(markdown,range);
    }}),
    vscode.languages.registerDefinitionProvider('infinite',{provideDefinition(doc,pos){
      const range=wordRange(doc,pos);if(!range)return undefined;
      const symbol=lexical.symbolAt(analysis(doc),doc.offsetAt(pos),doc.getText(range));
      return symbol?new vscode.Location(doc.uri,new vscode.Range(doc.positionAt(symbol.start),doc.positionAt(symbol.end))):undefined;
    }}),
    vscode.languages.registerDocumentSymbolProvider('infinite',{provideDocumentSymbols(doc){
      return analysis(doc).symbols.filter(s=>s.kind!=='parameter').map(s=>{
        const range=new vscode.Range(doc.positionAt(s.start),doc.positionAt(s.end));
        const kind=s.kind==='function'?vscode.SymbolKind.Function:s.kind==='type'?vscode.SymbolKind.Class:vscode.SymbolKind.Variable;
        return new vscode.DocumentSymbol(s.qualified||s.name,s.signature||'',kind,range,range);
      });
    }}),
    vscode.languages.registerReferenceProvider('infinite',{provideReferences(doc,pos,options,token){
      const range=wordRange(doc,pos);
      if(!range||token.isCancellationRequested)return [];
      return lexical.referencesAt(analysis(doc),doc.offsetAt(pos),doc.getText(range),options.includeDeclaration)
        .map(r=>new vscode.Location(doc.uri,new vscode.Range(doc.positionAt(r.start),doc.positionAt(r.end))));
    }}),
    vscode.languages.registerDocumentHighlightProvider('infinite',{provideDocumentHighlights(doc,pos,token){
      const range=wordRange(doc,pos);
      if(!range||token.isCancellationRequested)return [];
      return lexical.referencesAt(analysis(doc),doc.offsetAt(pos),doc.getText(range))
        .map(r=>new vscode.DocumentHighlight(new vscode.Range(doc.positionAt(r.start),doc.positionAt(r.end)),vscode.DocumentHighlightKind.Text));
    }}),
    vscode.languages.registerFoldingRangeProvider('infinite',{provideFoldingRanges(doc,_,token){
      if(token.isCancellationRequested)return [];
      return lexical.foldingRanges(analysis(doc)).flatMap(r=>{
        const start=doc.positionAt(r.start).line,end=doc.positionAt(r.end).line;
        return end>start?[new vscode.FoldingRange(start,end)]:[];
      });
    }}),
    vscode.languages.registerSignatureHelpProvider('infinite',{provideSignatureHelp(doc,pos){
      const a=analysis(doc),offset=doc.offsetAt(pos),call=lexical.callAt(a,offset);
      if(!call)return undefined;
      const info=lexical.visible(a,offset).find(s=>(s.qualified||s.name)===call.name&&s.kind==='function')||catalog.find(c=>c.name===call.name);
      if(!info)return undefined;
      const signature=new vscode.SignatureInformation(info.signature,info.description);
      signature.parameters=lexical.parameters(info.signature).map(p=>new vscode.ParameterInformation(p));
      const help=new vscode.SignatureHelp();help.signatures=[signature];help.activeSignature=0;help.activeParameter=Math.max(0,Math.min(call.parameter,signature.parameters.length-1));return help;
    }},'(',','),
    vscode.debug.registerDebugAdapterDescriptorFactory('infinite',{createDebugAdapterDescriptor(){return new vscode.DebugAdapterInlineImplementation(new Adapter());}})
  );
  vscode.workspace.textDocuments.forEach(schedule);displayStatus();
}
module.exports={activate};
