macro_rules! define_tokens {
    {
    #keywords $($kw_n:ident $kw_s:literal)*
    #punctuation $($pn_n:ident $pn_s:literal)*
    #other $($ot_n:ident)*
    } => {
       #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum Token { $($kw_n,)* $($pn_n,)* $($ot_n,)* }
        const PUNCTS: &[(&str, Token)] = &[ $(($pn_s, Token::$pn_n),)* ];
        fn keyword(str: &str) -> Option<Token> {
            match str {
                $($kw_s => Some(Token::$kw_n),)*
                _ => None,
            }
        }
    };
}

define_tokens! {
#keywords
    Sus       "sus"
    Fuck      "fuck"
#punctuation
    DotDotDot "..."
    PlusPlus  "++"
    LPar      "("
    RPar      ")"
    LBrak     "["
    RBrak     "]"
    LBrace    "{"
    RBrace    "}"
    Colon     ":"
    SemiColon ";"
    Star      "*"
    Eq        ""
    Lt        "<"
    Gt        ">"
    Comma     ","
#other
    Ident
    IntegerLit StringLit CharLit
    Error Eof
}

pub struct Lexer {
    source: String,
    pos: LexerPosition,

    pub start_pos: LexerPosition,
    pub string: Option<String>,
    pub integer: Option<u64>,
}

#[derive(Clone, Copy)]
pub struct LexerPosition {
    pub offset: usize,
    pub line_start: usize,
    pub line: usize,
}

impl Lexer {
    pub fn new(source: String) -> Self {
        let pos = LexerPosition {
            offset: 0,
            line_start: 0,
            line: 1,
        };
        Self {
            source,
            pos,
            start_pos: pos,
            string: None,
            integer: None,
        }
    }

    fn peek(&self) -> Option<char> {
        self.source.chars().nth(self.pos.offset)
    }
    fn try_consume(&mut self) -> Option<char> {
        self.peek().inspect(|c| {
            if *c == '\n' {
                self.pos.line += 1;
                self.pos.line_start = self.pos.offset + 1;
            }
            self.pos.offset += 1;
        })
    }
    fn consume(&mut self) -> char {
        self.try_consume().unwrap()
    }

    fn skip(&mut self, pat: &str) -> bool {
        if self.source[self.pos.offset..].starts_with(pat) {
            for _ in 0..pat.len() {
                self.consume();
            }
            true
        } else {
            false
        }
    }
    fn skip_until(&mut self, pat: &str) {
        while !self.source[self.pos.offset..].starts_with(pat) {
            self.consume();
        }
        for _ in 0..pat.len() {
            self.consume();
        }
    }
    fn skip_while(&mut self, f: impl Fn(char) -> bool) {
        while let Some(c) = self.peek()
            && f(c)
        {
            self.consume();
        }
    }

    pub fn next(&mut self) -> Token {
        self.string = None;
        self.integer = None;

        self.skip_while(|c| c.is_whitespace());
        while self.skip("//") {
            self.skip_until("\n");
            self.skip_while(|c| c.is_whitespace());
        }

        self.start_pos = self.pos;

        if let Some((_, token)) = PUNCTS.iter().find(|(pat, _)| self.skip(pat)) {
            return *token;
        }

        let Some(c) = self.try_consume() else {
            return Token::Eof;
        };

        if c.is_ascii_alphabetic() {
            self.skip_while(|c| c.is_ascii_alphanumeric());
            let str = &self.source[self.start_pos.offset..self.pos.offset];
            if let Some(token) = keyword(str) {
                return token;
            } else {
                self.string = Some(str.to_string());
                return Token::Ident;
            }
        }

        if c.is_ascii_digit() {
            self.skip_while(|c| c.is_ascii_digit());
            let str = &self.source[self.start_pos.offset..self.pos.offset];
            self.integer = Some(str.parse().unwrap());
            return Token::IntegerLit;
        }

        if c == '"' || c == '\'' {
            let quote = c;
            let mut buf = String::new();
            while let Some(c) = self.try_consume() {
                match c {
                    c if c == quote => break,
                    '\\' => {
                        let Some(c) = self.try_consume() else {
                            self.string = Some("Unfinished escape sequence".to_string());
                            return Token::Error;
                        };
                        buf.push(match c {
                            'n' => '\n',
                            't' => '\t',
                            'r' => '\r',
                            '\\' => '\\',
                            c if c == quote => quote,
                            _ => {
                                self.string = Some(format!("Unknown escape sequence: \\{c}"));
                                return Token::Error;
                            }
                        });
                    }
                    _ => buf.push(c),
                }
            }
            if quote == '"' {
                self.string = Some(buf);
                return Token::StringLit;
            } else {
                if buf.is_empty() {
                    self.string = Some("Empty character literal".to_string());
                    return Token::Error;
                }
                if buf.len() > 1 {
                    self.string = Some("Character literal is too long".to_string());
                    return Token::Error;
                }
                self.string = Some(buf);
                return Token::CharLit;
            }
        }

        self.string = Some(format!("Unknown char {c}"));
        return Token::Error;
    }
}
