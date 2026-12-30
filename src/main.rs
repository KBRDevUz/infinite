use std::{collections::HashMap,env,fmt,fs,path::Path,process};
#[derive(Clone,Debug,PartialEq)]
enum Tok { Fn,Let,Print,True,False,Ident(String),Number(i64),Str(String),Plus,Minus,Star,Slash,Eq,Semi,LParen,RParen,LBrace,RBrace,Eof }
#[derive(Clone,Debug)]
struct Token { kind:Tok,line:usize,col:usize }
#[derive(Debug)]
struct Error(String);
impl fmt::Display for Error { fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result {f.write_str(&self.0)} }
type Res<T>=Result<T,Error>;
fn lex(source:&str)->Res<Vec<Token>> {
    let chars:Vec<char>=source.chars().collect();
    let (mut i,mut line,mut col)=(0usize,1usize,1usize);
    let mut tokens=Vec::new();
    while i<chars.len() {
        let c=chars[i];
        if c=='\n' {i+=1;line+=1;col=1;continue;}
        if c.is_whitespace() {i+=1;col+=1;continue;}
        if c=='/' && chars.get(i+1)==Some(&'/') {
            while i<chars.len() && chars[i]!='\n' {i+=1;col+=1;}
            continue;
        }
        let start=col;
        let kind=match c {
            '+'=>{i+=1;col+=1;Tok::Plus},'-'=>{i+=1;col+=1;Tok::Minus},
            '*'=>{i+=1;col+=1;Tok::Star},'/'=>{i+=1;col+=1;Tok::Slash},
            '='=>{i+=1;col+=1;Tok::Eq},';'=>{i+=1;col+=1;Tok::Semi},
            '('=>{i+=1;col+=1;Tok::LParen},')'=>{i+=1;col+=1;Tok::RParen},
            '{'=>{i+=1;col+=1;Tok::LBrace},'}'=>{i+=1;col+=1;Tok::RBrace},
            '"'=>{
                i+=1;col+=1;let mut s=String::new();let mut closed=false;
                while i<chars.len() {
                    let ch=chars[i];
                    if ch=='"' {i+=1;col+=1;closed=true;break;}
                    if ch=='\n' {return Err(Error(format!("{line}:{col}: newline in string")));}
                    if ch=='\\' {
                        i+=1;col+=1;
                        let esc=*chars.get(i).ok_or_else(||Error(format!("{line}:{col}: unfinished escape")))?;
                        s.push(match esc {'n'=>'\n','t'=>'\t','"'=>'"','\\'=>'\\',_=>return Err(Error(format!("{line}:{col}: unknown escape")))});
                    } else {s.push(ch);}
                    i+=1;col+=1;
                }
                if !closed {return Err(Error(format!("{line}:{start}: unterminated string")));}
                Tok::Str(s)
            },
            '0'..='9'=>{
                let begin=i;while i<chars.len() && chars[i].is_ascii_digit() {i+=1;col+=1;}
                let s:String=chars[begin..i].iter().collect();
                Tok::Number(s.parse().map_err(|_|Error(format!("{line}:{start}: integer out of range")))?)
            },
            'a'..='z'|'A'..='Z'|'_'=>{
                let begin=i;while i<chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i]=='_') {i+=1;col+=1;}
                let s:String=chars[begin..i].iter().collect();
                match s.as_str() {"fn"=>Tok::Fn,"let"=>Tok::Let,"print"=>Tok::Print,"true"=>Tok::True,"false"=>Tok::False,_=>Tok::Ident(s)}
            },
            _=>return Err(Error(format!("{line}:{col}: unexpected character {c:?}"))),
        };
        tokens.push(Token{kind,line,col:start});
    }
    tokens.push(Token{kind:Tok::Eof,line,col});
    Ok(tokens)
}
#[derive(Clone,Debug)]
enum Expr { Number(i64),Str(String),Bool(bool),Name(String),Neg(Box<Expr>),Binary(Box<Expr>,Op,Box<Expr>) }
#[derive(Clone,Copy,Debug,PartialEq)]
enum Op { Add,Sub,Mul,Div }
#[derive(Debug)]
enum Stmt { Let(String,Expr),Print(Expr) }
struct Program {body:Vec<Stmt>}
struct Parser {tokens:Vec<Token>,index:usize}
impl Parser {
    fn new(tokens:Vec<Token>)->Self {Self{tokens,index:0}}
    fn here(&self)->&Token {&self.tokens[self.index]}
    fn fail(&self,msg:&str)->Error {let t=self.here();Error(format!("{}:{}: {}",t.line,t.col,msg))}
    fn advance(&mut self) {if self.index+1<self.tokens.len() {self.index+=1;}}
    fn eat(&mut self,t:Tok)->bool {if self.here().kind==t {self.advance();true} else {false}}
    fn require(&mut self,t:Tok,description:&str)->Res<()> {if self.eat(t) {Ok(())} else {Err(self.fail(description))}}
    fn ident(&mut self)->Res<String> {
        if let Tok::Ident(s)=self.here().kind.clone() {self.advance();Ok(s)}
        else {Err(self.fail("expected identifier"))}
    }
    fn program(&mut self)->Res<Program> {
        self.require(Tok::Fn,"expected 'fn main() { ... }'")?;
        if self.ident()?!="main" {return Err(self.fail("only main function is supported"));}
        self.require(Tok::LParen,"expected '('")?;
        self.require(Tok::RParen,"expected ')'")?;
        self.require(Tok::LBrace,"expected '{'")?;
        let mut body=Vec::new();
        while !matches!(self.here().kind,Tok::RBrace|Tok::Eof) {body.push(self.stmt()?);}
        self.require(Tok::RBrace,"expected '}'")?;
        self.require(Tok::Eof,"unexpected tokens after main")?;
        Ok(Program{body})
    }
    fn stmt(&mut self)->Res<Stmt> {
        if self.eat(Tok::Let) {
            let name=self.ident()?;
            self.require(Tok::Eq,"expected '=' in variable declaration")?;
            let expr=self.expr(0)?;
            self.require(Tok::Semi,"expected ';' after declaration")?;
            Ok(Stmt::Let(name,expr))
        } else if self.eat(Tok::Print) {
            self.require(Tok::LParen,"expected '(' after print")?;
            let expr=self.expr(0)?;
            self.require(Tok::RParen,"expected ')' after print argument")?;
            self.require(Tok::Semi,"expected ';' after print")?;
            Ok(Stmt::Print(expr))
        } else {Err(self.fail("expected 'let' or 'print' statement"))}
    }
    fn expr(&mut self,min_bp:u8)->Res<Expr> {
        let mut lhs=match self.here().kind.clone() {
            Tok::Number(n)=>{self.advance();Expr::Number(n)},
            Tok::Str(s)=>{self.advance();Expr::Str(s)},
            Tok::True=>{self.advance();Expr::Bool(true)},
            Tok::False=>{self.advance();Expr::Bool(false)},
            Tok::Ident(s)=>{self.advance();Expr::Name(s)},
            Tok::Minus=>{self.advance();Expr::Neg(Box::new(self.expr(5)?))},
            Tok::LParen=>{self.advance();let e=self.expr(0)?;self.require(Tok::RParen,"expected ')' in expression")?;e},
            _=>return Err(self.fail("expected expression")),
        };
        loop {
            let (op,l,r)=match self.here().kind {
                Tok::Plus=>(Op::Add,1,2),Tok::Minus=>(Op::Sub,1,2),
                Tok::Star=>(Op::Mul,3,4),Tok::Slash=>(Op::Div,3,4),_=>break,
            };
            if l<min_bp {break;}
            self.advance();
            let rhs=self.expr(r)?;
            lhs=Expr::Binary(Box::new(lhs),op,Box::new(rhs));
        }
        Ok(lhs)
    }
}
#[derive(Clone,Debug,PartialEq)]
enum Value {Number(i64),Str(String),Bool(bool)}
impl fmt::Display for Value {
    fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result {
        match self {Self::Number(n)=>write!(f,"{n}"),Self::Str(s)=>f.write_str(s),Self::Bool(b)=>write!(f,"{b}")}
    }
}
fn eval(expr:&Expr,vars:&HashMap<String,Value>)->Res<Value> {
    match expr {
        Expr::Number(n)=>Ok(Value::Number(*n)),
        Expr::Str(s)=>Ok(Value::Str(s.clone())),
        Expr::Bool(b)=>Ok(Value::Bool(*b)),
        Expr::Name(n)=>vars.get(n).cloned().ok_or_else(||Error(format!("undefined variable '{n}'"))),
        Expr::Neg(e)=>match eval(e,vars)? {
            Value::Number(n)=>n.checked_neg().map(Value::Number).ok_or_else(||Error("integer overflow".into())),
            _=>Err(Error("unary '-' requires integer".into())),
        },
        Expr::Binary(l,op,r)=>{
            let a=eval(l,vars)?;let b=eval(r,vars)?;
            match (a,b,op) {
                (Value::Number(a),Value::Number(b),op)=>{
                    let n=match op {Op::Add=>a.checked_add(b),Op::Sub=>a.checked_sub(b),Op::Mul=>a.checked_mul(b),Op::Div=>a.checked_div(b)};
                    n.map(Value::Number).ok_or_else(||Error(if *op==Op::Div && b==0 {"division by zero".into()} else {"integer overflow".into()}))
                },
                (Value::Str(a),Value::Str(b),Op::Add)=>Ok(Value::Str(a+&b)),
                _=>Err(Error("unsupported operand types".into())),
            }
        }
    }
}
fn parse(source:&str)->Res<Program> {Parser::new(lex(source)?).program()}
fn check(program:&Program)->Res<()> {
    let mut vars=HashMap::new();
    for stmt in &program.body {
        match stmt {
            Stmt::Let(name,e)=>{
                if vars.contains_key(name) {return Err(Error(format!("duplicate variable '{name}'")));}
                let value=eval(e,&vars)?;vars.insert(name.clone(),value);
            },
            Stmt::Print(e)=>{eval(e,&vars)?;},
        }
    }
    Ok(())
}
fn run(source:&str)->Res<String> {
    let program=parse(source)?;check(&program)?;
    let mut vars=HashMap::new();let mut output=String::new();
    for stmt in program.body {
        match stmt {
            Stmt::Let(name,e)=>{let v=eval(&e,&vars)?;vars.insert(name,v);},
            Stmt::Print(e)=>{output.push_str(&eval(&e,&vars)?.to_string());output.push('\n');},
        }
    }
    Ok(output)
}
fn help()->&'static str {"INFINITE 0.1.0 experimental interpreter\nUsage: inf <command> [file]\nCommands:\n  run <file.inf>    Execute supported language subset\n  check <file.inf>  Validate syntax and expressions\n  version           Print version\n  help              Print help"}
fn cli(args:&[String])->Res<String> {
    match args.get(1).map(String::as_str) {
        None|Some("help")|Some("--help")=>Ok(help().into()),
        Some("version")|Some("--version")=>Ok(format!("inf {}",env!("CARGO_PKG_VERSION"))),
        Some(command @ ("run"|"check"))=>{
            let path=args.get(2).ok_or_else(||Error(format!("usage: inf {command} <file.inf>")))?;
            if args.len()!=3 {return Err(Error(format!("usage: inf {command} <file.inf>")));}
            if Path::new(path).extension().and_then(|s|s.to_str())!=Some("inf") {return Err(Error("source must have .inf extension".into()));}
            let src=fs::read_to_string(path).map_err(|e|Error(format!("cannot read {path}: {e}")))?;
            if command=="run" {run(&src)} else {check(&parse(&src)?)?;Ok("OK".into())}
        },
        Some(other)=>Err(Error(format!("unknown command '{other}'\n{}",help()))),
    }
}
fn main() {
    let args:Vec<String>=env::args().collect();
    match cli(&args) {Ok(out)=>print!("{out}"),Err(err)=>{eprintln!("error: {err}");process::exit(1);}}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hello() {assert_eq!(run("fn main(){print(\"Hello!\");}").unwrap(),"Hello!\n");}
    #[test] fn precedence() {assert_eq!(run("fn main(){let x=2+3*4;print(x);}").unwrap(),"14\n");}
    #[test] fn parens() {assert_eq!(run("fn main(){print((2+3)*4);}").unwrap(),"20\n");}
    #[test] fn bools() {assert_eq!(run("fn main(){print(true);print(false);}").unwrap(),"true\nfalse\n");}
    #[test] fn strings() {assert_eq!(run("fn main(){print(\"hello\"+\" world\");}").unwrap(),"hello world\n");}
    #[test] fn comments() {assert_eq!(run("// hi\nfn main(){print(42);}").unwrap(),"42\n");}
    #[test] fn unknown() {assert!(run("fn main(){print(x);}").is_err());}
    #[test] fn duplicate() {assert!(run("fn main(){let x=1;let x=2;}").is_err());}
    #[test] fn divzero() {assert!(run("fn main(){print(1/0);}").is_err());}
    #[test] fn overflow() {assert!(run("fn main(){print(9223372036854775807+1);}").is_err());}
    #[test] fn unterminated() {assert!(lex("\"wrong").is_err());}
    #[test] fn syntax() {assert!(parse("fn main(){print(2)}").is_err());}
    #[test] fn double_main() {assert!(parse("fn main(){} fn main(){}").is_err());}
}