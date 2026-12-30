use crate::ast::{Diagnostic, Result, Span};

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Fn,
    Let,
    Mut,
    Move,
    Return,
    If,
    Else,
    While,
    Print,
    True,
    False,
    Ident(String),
    Int(i64),
    Float(f64),
    String(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    EqEq,
    Bang,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Arrow,
    Colon,
    DoubleColon,
    Dot,
    Comma,
    Semi,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Eof,
}

#[derive(Clone, Debug)]
pub struct Located {
    pub token: Token,
    pub span: Span,
}

pub fn lex(source: &str) -> Result<Vec<Located>> {
    let mut pos = Span { line: 1, column: 1 };
    if source.len() > 1_048_576 {
        return Err(Diagnostic::new(pos, "source exceeds 1 MiB"));
    }
    let mut input = source.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(c) = input.next() {
        let span = pos;
        if c == '\n' {
            pos.line += 1;
            pos.column = 1;
            continue;
        }
        pos.column += 1;
        if c.is_whitespace() {
            continue;
        }
        if c == '/' && input.peek() == Some(&'/') {
            while input.peek().is_some_and(|c| *c != '\n') {
                input.next();
                pos.column += 1;
            }
            continue;
        }
        let token = if c.is_ascii_alphabetic() || c == '_' {
            let mut name = String::from(c);
            while input
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
            {
                name.push(input.next().unwrap());
                pos.column += 1;
            }
            match name.as_str() {
                "fn" => Token::Fn,
                "let" => Token::Let,
                "mut" => Token::Mut,
                "move" => Token::Move,
                "return" => Token::Return,
                "if" => Token::If,
                "else" => Token::Else,
                "while" => Token::While,
                "print" => Token::Print,
                "true" => Token::True,
                "false" => Token::False,
                _ => Token::Ident(name),
            }
        } else if c.is_ascii_digit() {
            let mut number = String::from(c);
            while input.peek().is_some_and(char::is_ascii_digit) {
                number.push(input.next().unwrap());
                pos.column += 1;
            }
            let mut float = false;
            if input.peek() == Some(&'.') {
                float = true;
                number.push(input.next().unwrap());
                pos.column += 1;
                while input.peek().is_some_and(char::is_ascii_digit) {
                    number.push(input.next().unwrap());
                    pos.column += 1;
                }
            }
            if input.peek().is_some_and(|c| matches!(c, 'e' | 'E')) {
                float = true;
                number.push(input.next().unwrap());
                pos.column += 1;
                if input.peek().is_some_and(|c| matches!(c, '+' | '-')) {
                    number.push(input.next().unwrap());
                    pos.column += 1;
                }
                while input.peek().is_some_and(char::is_ascii_digit) {
                    number.push(input.next().unwrap());
                    pos.column += 1;
                }
            }
            if float {
                let value: f64 = number
                    .parse()
                    .map_err(|_| Diagnostic::new(span, "invalid float"))?;
                if !value.is_finite() {
                    return Err(Diagnostic::new(span, "float out of range"));
                }
                Token::Float(value)
            } else {
                Token::Int(
                    number
                        .parse()
                        .map_err(|_| Diagnostic::new(span, "integer out of range"))?,
                )
            }
        } else if c == '"' {
            let mut value = String::new();
            loop {
                let ch = input
                    .next()
                    .ok_or_else(|| Diagnostic::new(span, "unterminated string"))?;
                pos.column += 1;
                match ch {
                    '"' => break,
                    '\n' | '\r' => return Err(Diagnostic::new(span, "newline in string")),
                    '\\' => {
                        let escape = input
                            .next()
                            .ok_or_else(|| Diagnostic::new(span, "unfinished escape"))?;
                        pos.column += 1;
                        value.push(match escape {
                            'n' => '\n',
                            'r' => '\r',
                            't' => '\t',
                            '"' => '"',
                            '\\' => '\\',
                            _ => return Err(Diagnostic::new(span, "unknown escape")),
                        });
                    }
                    c => value.push(c),
                }
            }
            Token::String(value)
        } else {
            let mut take = |expected| {
                if input.peek() == Some(&expected) {
                    input.next();
                    pos.column += 1;
                    true
                } else {
                    false
                }
            };
            match c {
                '+' => Token::Plus,
                '-' if take('>') => Token::Arrow,
                '-' => Token::Minus,
                '*' => Token::Star,
                '/' => Token::Slash,
                '%' => Token::Percent,
                '=' if take('=') => Token::EqEq,
                '=' => Token::Eq,
                '!' if take('=') => Token::Ne,
                '!' => Token::Bang,
                '<' if take('=') => Token::Le,
                '<' => Token::Lt,
                '>' if take('=') => Token::Ge,
                '>' => Token::Gt,
                '&' if take('&') => Token::And,
                '|' if take('|') => Token::Or,
                ':' if take(':') => Token::DoubleColon,
                ':' => Token::Colon,
                '.' => Token::Dot,
                ',' => Token::Comma,
                ';' => Token::Semi,
                '(' => Token::LParen,
                ')' => Token::RParen,
                '{' => Token::LBrace,
                '}' => Token::RBrace,
                '[' => Token::LBracket,
                ']' => Token::RBracket,
                _ => return Err(Diagnostic::new(span, format!("unexpected character {c:?}"))),
            }
        };
        tokens.push(Located { token, span });
        if tokens.len() > 20_000 {
            return Err(Diagnostic::new(span, "token limit exceeded"));
        }
    }
    tokens.push(Located {
        token: Token::Eof,
        span: pos,
    });
    Ok(tokens)
}
