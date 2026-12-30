use crate::ast::*;
use crate::lexer::{lex, Located, Token};

pub fn parse(source: &str) -> Result<Program> {
    Parser {
        tokens: lex(source)?,
        index: 0,
        depth: 0,
        type_params: Vec::new(),
    }
    .program()
}

struct Parser {
    tokens: Vec<Located>,
    index: usize,
    depth: usize,
    type_params: Vec<String>,
}

impl Parser {
    fn here(&self) -> &Located {
        &self.tokens[self.index]
    }

    fn fail(&self, message: &str) -> Diagnostic {
        Diagnostic::new(self.here().span, message)
    }

    fn bump(&mut self) -> Located {
        let value = self.here().clone();
        if self.index + 1 < self.tokens.len() {
            self.index += 1;
        }
        value
    }

    fn eat(&mut self, token: Token) -> bool {
        if self.here().token == token {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, token: Token, message: &str) -> Result<()> {
        if self.eat(token) {
            Ok(())
        } else {
            Err(self.fail(message))
        }
    }

    fn name(&mut self) -> Result<String> {
        let loc = self.bump();
        match loc.token {
            Token::Ident(name) => Ok(name),
            _ => Err(Diagnostic::new(loc.span, "expected identifier")),
        }
    }

    // A closing generic bracket immediately before assignment may be lexed
    // as >=. Split it here, without changing comparison lexing.
    fn close_angle(&mut self) -> Result<()> {
        if self.eat(Token::Gt) {
            Ok(())
        } else if self.here().token == Token::Ge {
            self.tokens[self.index].token = Token::Eq;
            self.tokens[self.index].span.column += 1;
            Ok(())
        } else {
            Err(self.fail("expected '>'"))
        }
    }

    fn named_type(&self, name: &str) -> Option<Type> {
        concrete_type(name).or_else(|| {
            self.type_params
                .iter()
                .position(|p| p == name)
                .map(|i| Type::Parameter(i as u8))
        })
    }

    fn ty(&mut self) -> Result<Type> {
        let span = self.here().span;
        let name = self.name()?;
        if name == "array" {
            self.expect(Token::Lt, "expected '<' after array")?;
            let element = self.name()?;
            let ty = self.named_type(&element).ok_or_else(|| {
                Diagnostic::new(
                    span,
                    "array element must be a non-array type or type parameter",
                )
            })?;
            let result = match ty {
                Type::Parameter(i) => Type::ArrayParameter(i),
                _ => Type::Array(ty.scalar().ok_or_else(|| {
                    Diagnostic::new(span, "array element must be a non-unit scalar type")
                })?),
            };
            self.close_angle()?;
            Ok(result)
        } else {
            self.named_type(&name)
                .ok_or_else(|| Diagnostic::new(span, "unknown type"))
        }
    }

    fn generic_params(&mut self) -> Result<Vec<String>> {
        let mut params = Vec::new();
        if self.eat(Token::Lt) {
            loop {
                let span = self.here().span;
                let name = self.name()?;
                if concrete_type(&name).is_some() || name == "array" {
                    return Err(Diagnostic::new(
                        span,
                        "type parameter cannot shadow a built-in type",
                    ));
                }
                if params.contains(&name) {
                    return Err(Diagnostic::new(span, "duplicate type parameter"));
                }
                params.push(name);
                if params.len() > 4 {
                    return Err(Diagnostic::new(span, "at most four type parameters"));
                }
                if !self.eat(Token::Comma) {
                    self.close_angle()?;
                    break;
                }
            }
        }
        Ok(params)
    }
    fn type_args(&mut self) -> Result<Vec<Type>> {
        self.expect(Token::Lt, "expected '<' after '::'")?;
        let mut args = Vec::new();
        loop {
            args.push(self.ty()?);
            if args.len() > 4 {
                return Err(self.fail("at most four type arguments"));
            }
            if !self.eat(Token::Comma) {
                self.close_angle()?;
                break;
            }
        }
        Ok(args)
    }

    fn program(&mut self) -> Result<Program> {
        let mut functions = Vec::new();
        while self.here().token != Token::Eof {
            let span = self.here().span;
            self.expect(Token::Fn, "expected fn")?;
            let name = self.name()?;
            self.type_params = self.generic_params()?;
            self.expect(Token::LParen, "expected '('")?;
            let mut params = Vec::new();
            if !self.eat(Token::RParen) {
                loop {
                    let param = self.name()?;
                    self.expect(Token::Colon, "expected ':'")?;
                    params.push((param, self.ty()?));
                    if self.eat(Token::RParen) {
                        break;
                    }
                    self.expect(Token::Comma, "expected ','")?;
                }
            }
            let result = if self.eat(Token::Arrow) {
                self.ty()?
            } else {
                Type::Unit
            };
            let body = self.block()?;
            functions.push(Function {
                span,
                name,
                type_params: std::mem::take(&mut self.type_params),
                params,
                result,
                body,
            });
        }
        Ok(functions)
    }

    fn block(&mut self) -> Result<Vec<Stmt>> {
        self.depth += 1;
        if self.depth > 48 {
            return Err(self.fail("nesting limit exceeded"));
        }
        self.expect(Token::LBrace, "expected '{'")?;
        let mut body = Vec::new();
        while !self.eat(Token::RBrace) {
            if self.here().token == Token::Eof {
                return Err(self.fail("expected '}'"));
            }
            body.push(self.statement()?);
        }
        self.depth -= 1;
        Ok(body)
    }

    fn statement(&mut self) -> Result<Stmt> {
        let span = self.here().span;
        let kind = if self.eat(Token::Let) {
            let mutable = self.eat(Token::Mut);
            let name = self.name()?;
            let ty = if self.eat(Token::Colon) {
                Some(self.ty()?)
            } else {
                None
            };
            self.expect(Token::Eq, "expected '='")?;
            let value = self.expr(0)?;
            self.expect(Token::Semi, "expected ';'")?;
            StmtKind::Let(name, mutable, ty, value)
        } else if self.eat(Token::Print) {
            self.expect(Token::LParen, "expected '('")?;
            let value = self.expr(0)?;
            self.expect(Token::RParen, "expected ')'")?;
            self.expect(Token::Semi, "expected ';'")?;
            StmtKind::Print(value)
        } else if self.eat(Token::Return) {
            let value = if self.here().token == Token::Semi {
                None
            } else {
                Some(self.expr(0)?)
            };
            self.expect(Token::Semi, "expected ';'")?;
            StmtKind::Return(value)
        } else if self.eat(Token::If) {
            let condition = self.expr(0)?;
            let yes = self.block()?;
            let no = if self.eat(Token::Else) {
                self.block()?
            } else {
                Vec::new()
            };
            StmtKind::If(condition, yes, no)
        } else if self.eat(Token::While) {
            let condition = self.expr(0)?;
            StmtKind::While(condition, self.block()?)
        } else if matches!(self.here().token, Token::Ident(_))
            && self
                .tokens
                .get(self.index + 1)
                .is_some_and(|t| t.token == Token::Eq)
        {
            let name = self.name()?;
            self.expect(Token::Eq, "expected '='")?;
            let value = self.expr(0)?;
            self.expect(Token::Semi, "expected ';'")?;
            StmtKind::Assign(name, value)
        } else {
            let value = self.expr(0)?;
            if self.eat(Token::Eq) {
                if let ExprKind::Index(base, index) = value.kind {
                    if let ExprKind::Name(name) = &base.kind {
                        let name = name.clone();
                        let rhs = self.expr(0)?;
                        self.expect(Token::Semi, "expected ';'")?;
                        return Ok(Stmt {
                            span,
                            kind: StmtKind::Assign(
                                name,
                                Expr {
                                    span,
                                    kind: ExprKind::IndexSet(base, index, Box::new(rhs)),
                                },
                            ),
                        });
                    }
                }
                return Err(Diagnostic::new(
                    span,
                    "index assignment requires a mutable named array",
                ));
            }
            self.expect(Token::Semi, "expected ';'")?;
            StmtKind::Expr(value)
        };
        Ok(Stmt { span, kind })
    }

    fn args(&mut self, end: Token) -> Result<Vec<Expr>> {
        let mut args = Vec::new();
        if !self.eat(end.clone()) {
            loop {
                args.push(self.expr(0)?);
                if self.eat(end.clone()) {
                    break;
                }
                self.expect(Token::Comma, "expected ','")?;
            }
        }
        Ok(args)
    }

    fn expr(&mut self, min: u8) -> Result<Expr> {
        self.depth += 1;
        if self.depth > 48 {
            return Err(self.fail("nesting limit exceeded"));
        }
        let loc = self.bump();
        let span = loc.span;
        let kind = match loc.token {
            Token::Int(v) => ExprKind::Int(v),
            Token::Float(v) => ExprKind::Float(v),
            Token::String(v) => ExprKind::String(v),
            Token::True => ExprKind::Bool(true),
            Token::False => ExprKind::Bool(false),
            Token::Minus => ExprKind::Neg(Box::new(self.expr(13)?)),
            Token::Bang => ExprKind::Not(Box::new(self.expr(13)?)),
            Token::Move => ExprKind::Move(self.name()?),
            Token::Ident(mut name) => {
                while self.eat(Token::Dot) {
                    name.push('.');
                    name.push_str(&self.name()?);
                }
                if self.eat(Token::DoubleColon) {
                    let types = self.type_args()?;
                    self.expect(Token::LParen, "expected '(' after type arguments")?;
                    ExprKind::GenericCall(name, types, self.args(Token::RParen)?)
                } else if self.eat(Token::LParen) {
                    ExprKind::Call(name, self.args(Token::RParen)?)
                } else {
                    ExprKind::Name(name)
                }
            }
            Token::LBracket => ExprKind::List(self.args(Token::RBracket)?),
            Token::LParen => {
                let expr = self.expr(0)?;
                self.expect(Token::RParen, "expected ')'")?;
                expr.kind
            }
            _ => return Err(Diagnostic::new(span, "expected expression")),
        };
        let mut left = Expr { span, kind };
        let mut chain = 0;
        while self.eat(Token::LBracket) {
            chain += 1;
            if chain > 64 {
                return Err(self.fail("expression chain limit exceeded"));
            }
            let index = self.expr(0)?;
            self.expect(Token::RBracket, "expected ']'")?;
            left = Expr {
                span,
                kind: ExprKind::Index(Box::new(left), Box::new(index)),
            };
        }
        while let Some((op, l, r)) = binding(&self.here().token) {
            if l < min {
                break;
            }
            chain += 1;
            if chain > 64 {
                return Err(self.fail("expression chain limit exceeded"));
            }
            let span = self.bump().span;
            let right = self.expr(r)?;
            left = Expr {
                span,
                kind: ExprKind::Binary(Box::new(left), op, Box::new(right)),
            };
        }
        self.depth -= 1;
        Ok(left)
    }
}

fn binding(token: &Token) -> Option<(Op, u8, u8)> {
    let (op, priority) = match token {
        Token::Or => (Op::Or, 1),
        Token::And => (Op::And, 3),
        Token::EqEq => (Op::Eq, 5),
        Token::Ne => (Op::Ne, 5),
        Token::Lt => (Op::Lt, 7),
        Token::Le => (Op::Le, 7),
        Token::Gt => (Op::Gt, 7),
        Token::Ge => (Op::Ge, 7),
        Token::Plus => (Op::Add, 9),
        Token::Minus => (Op::Sub, 9),
        Token::Star => (Op::Mul, 11),
        Token::Slash => (Op::Div, 11),
        Token::Percent => (Op::Rem, 11),
        _ => return None,
    };
    Some((op, priority, priority + 1))
}

fn concrete_type(name: &str) -> Option<Type> {
    Some(match name {
        "int" => Type::Int,
        "float" => Type::Float,
        "bool" => Type::Bool,
        "string" => Type::String,
        "floats" => Type::Floats,
        "bigint" => Type::BigInt,
        "decimal" => Type::Decimal,
        "matrix" => Type::Matrix,
        "rational" => Type::Rational,
        "complex" => Type::Complex,
        "unit" => Type::Unit,
        _ => return None,
    })
}
