const vscode = require('vscode');
const {spawn} = require('child_process');
const readline = require('readline');

function executable() {
  return vscode.workspace.getConfiguration('infinite').get('executable', 'inf');
}
function command(args, input = '') {
  return new Promise((resolve, reject) => {
    const proc = spawn(executable(), args, {shell:false, windowsHide:true});
    let stdout = '', stderr = '', total = 0;
    const timer = setTimeout(() => { proc.kill(); reject(new Error('INFINITE command timed out')); }, 5000);
    function collect(value, error) {
      total += value.length;
      if (total > 2 * 1024 * 1024) { proc.kill(); reject(new Error('INFINITE command output limit')); return; }
      if (error) stderr += value; else stdout += value;
    }
    proc.stdout.on('data', v => collect(v, false));
    proc.stderr.on('data', v => collect(v, true));
    proc.on('error', e => {clearTimeout(timer); reject(e);});
    proc.stdin.on('error', () => {});
    proc.on('close', code => {clearTimeout(timer); resolve({code,stdout,stderr});});
    proc.stdin.end(input);
  });
}
function parseCatalog(text) {
  return text.split(/\r?\n/).map(line => {
    const [signature, description] = line.split(' — ', 2);
    return {name: signature.split('(')[0], signature, description};
  }).filter(item => item.signature.includes('('));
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
        if(typeof a.program!=='string'||!a.program.endsWith('.inf')){this.reply(req,{},false,'Select an .inf file');break;}
        this.start(a);this.reply(req);this.event('initialized');break;
      case 'setBreakpoints':{
        const same=a.source&&a.source.path===this.program;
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
  const timers=new Map();
  let catalog=[];
  async function refresh(){try{catalog=parseCatalog((await command(['builtins'])).stdout);}catch(_){catalog=[];}}
  refresh();
  function schedule(doc){
    if(doc.languageId!=='infinite')return;
    const key=doc.uri.toString();clearTimeout(timers.get(key));
    const version=doc.version;
    timers.set(key,setTimeout(async()=>{
      let result;
      try {result=await command(['check-stdin'],doc.getText());}
      catch(error){result={code:1,stderr:error.message};}
      if(documentClosed(doc)||doc.version!==version)return;
      if(result.code===0){diagnostics.delete(doc.uri);return;}
      const match=/error: (\d+):(\d+): (.*)/.exec(result.stderr);
      const line=Math.max(0,Math.min(doc.lineCount-1,match?Number(match[1])-1:0));
      const chars=[...doc.lineAt(line).text];
      const column=chars.slice(0,match?Number(match[2])-1:0).join('').length;
      const range=new vscode.Range(line,column,line,Math.min(column+1,doc.lineAt(line).text.length));
      diagnostics.set(doc.uri,[new vscode.Diagnostic(range,match?match[3]:result.stderr.trim(),vscode.DiagnosticSeverity.Error)]);
    },250));
  }
  function documentClosed(doc){return doc.isClosed;}
  context.subscriptions.push(diagnostics,
    vscode.workspace.onDidOpenTextDocument(schedule),
    vscode.workspace.onDidChangeTextDocument(e=>schedule(e.document)),
    vscode.workspace.onDidCloseTextDocument(doc=>{clearTimeout(timers.get(doc.uri.toString()));timers.delete(doc.uri.toString());diagnostics.delete(doc.uri);}),
    vscode.workspace.onDidChangeConfiguration(e=>{if(e.affectsConfiguration('infinite.executable'))refresh();}),
    vscode.languages.registerCompletionItemProvider('infinite',{provideCompletionItems(doc,pos){
      const range=doc.getWordRangeAtPosition(pos,/[A-Za-z_0-9.]+/);
      const names=[...catalog,...[...doc.getText().matchAll(/\b(?:fn|class|record|let(?:\s+mut)?)\s+(\w+)/g)].map(m=>({name:m[1],signature:'Local declaration'}))];
      return names.map(x=>{const c=new vscode.CompletionItem(x.name,vscode.CompletionItemKind.Function);c.detail=x.signature;c.documentation=x.description;if(range)c.range=range;return c;});
    }},'.'),
    vscode.languages.registerHoverProvider('infinite',{provideHover(doc,pos){
      const range=doc.getWordRangeAtPosition(pos,/[A-Za-z_0-9.]+/);
      const info=range&&catalog.find(x=>x.name===doc.getText(range));
      return info?new vscode.Hover(info.signature+'\n\n'+info.description):undefined;
    }}),
    vscode.debug.registerDebugAdapterDescriptorFactory('infinite',{createDebugAdapterDescriptor(){return new vscode.DebugAdapterInlineImplementation(new Adapter());}})
  );
  vscode.workspace.textDocuments.forEach(schedule);
}
module.exports={activate};
