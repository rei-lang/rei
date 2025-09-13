#[derive(PartialEq, Debug)]
pub enum Token {
    Plus(char),
    Minus(char),
    Star(char),
    Slash(char),
    Assign(char),

    Inc(Vec<char>),
    Dec(Vec<char>),

    GT(char),
    LT(char),

    GTE(Vec<char>),
    LTE(Vec<char>),

    EQEQ(Vec<char>),
    NOTEQ(Vec<char>),

    NOT(char),
    AND(Vec<char>),
    OR(Vec<char>),
    RBitShifting(Vec<char>),
    LBitShifting(Vec<char>),

    PLUSEQ(Vec<char>),
    MINUSEQ(Vec<char>),
    MULEQ(Vec<char>),
    DIVEQ(Vec<char>),
    POWEQ(Vec<char>),
    RBITSEQ(Vec<char>),
    LBITSEQ(Vec<char>),
    MODEQ(Vec<char>),
    AMPERSANDEQ(Vec<char>),
    BWISOREQ(Vec<char>),

    DotDotDot(Vec<char>),

    DoubleQoute(char),

    Ident(Vec<char>),
    Fuck,
    Main,
    Return,
    While,
    If,
    Printf,
    True,
    False,
    Null,
    I32,
    String,
    Char,
    Sus,
    Loop,
    Continue,
    Break,

    Number(Vec<char>),
    Colon(char),
    SemiColon(char),
    Oprn(char),
    Cprn(char),
    OCbrk(char),
    CCbrk(char),
    Obrk(char),
    Cbrk(char),
    Comma(char),

    Mod(char),
    Ampersand(char),
    Asterisk(Vec<char>),

    BitwiseOR(char),
    POW(char),

    Illegal,
    EoF,
}

fn get_keyword(ident: &Vec<char>) -> Result<Token, String> {
    let id: String = ident.iter().collect();
    match &id[..] {
        "fuck" => Ok(Token::Fuck),
        "main" => Ok(Token::Main),
        "return" => Ok(Token::Return),
        "while" => Ok(Token::While),
        "if" => Ok(Token::If),
        "printf" => Ok(Token::Printf),
        "true" => Ok(Token::True),
        "false" => Ok(Token::False),
        "i32" => Ok(Token::I32),
        "string" => Ok(Token::String),
        "char" => Ok(Token::Char),
        "null" => Ok(Token::Null),
        "sus" => Ok(Token::Sus),
        "loop" => Ok(Token::Loop),
        "continue" => Ok(Token::Continue),
        "break" => Ok(Token::Break),
        _ => Err(String::from("Not a keyword")),
    }
}

pub struct Lexer {
    input: Vec<char>,
    pub pos: usize,
    pub read_pos: usize,
    pub ch: char,
}

impl Lexer {
    pub fn new(input: Vec<char>) -> Self {
        let mut l = Self {
            input,
            pos: 0,
            read_pos: 0,
            ch: '\0',
        };
        l.read_char(); // <-- grab the first real character
        l
    }

    pub fn peek(&self) -> char {
        if self.read_pos >= self.input.len() {
            '\0'
        } else {
            self.input[self.read_pos]
        }
    }

    pub fn peek_next(&self) -> char {
        if self.read_pos + 1 >= self.input.len() {
            '\0'
        } else {
            self.input[self.read_pos + 1]
        }
    }

    fn skip_comment(&mut self) {
        if self.ch == '/' && self.peek() == '/' {
            while self.ch != '\n' && self.ch != '\0' {
                self.read_char();
            }
        }
    }

    pub fn read_char(&mut self) {
        if self.read_pos >= self.input.len() {
            self.ch = '\0';
        } else {
            self.ch = self.input[self.read_pos];
        }
        self.pos = self.read_pos;
        self.read_pos = self.read_pos + 1;
    }

    pub fn skip_whitespace(&mut self) {
        while self.ch == ' ' || self.ch == '\t' || self.ch == '\n' || self.ch == '\r' {
            self.read_char();
        }
    }

    pub fn next_token(&mut self) -> Token {
        let read_ident = |l: &mut Lexer| -> Vec<char> {
            let pos = l.pos;
            while l.pos < l.input.len() && (l.ch.is_alphanumeric() || l.ch == '_') {
                l.read_char();
            }
            l.input[pos..l.pos].to_vec()
        };

        let read_number = |l: &mut Lexer| -> Vec<char> {
            let pos = l.pos;
            while l.pos < l.input.len() && l.ch.is_numeric() {
                l.read_char();
            }
            l.input[pos..l.pos].to_vec()
        };

        let tok: Token;
        self.skip_whitespace();
        match self.ch {
            '=' => {
                if self.peek() == '=' {
                    self.read_char();
                    tok = Token::EQEQ(vec!['=', '=']);
                } else {
                    tok = Token::Assign(self.ch);
                }
            }
            '+' => {
                if self.peek() == '+' {
                    self.read_char();
                    tok = Token::Inc(vec!['+', '+']);
                } else if self.peek() == '=' {
                    self.read_char();
                    tok = Token::PLUSEQ(vec!['+', '=']);
                } else {
                    tok = Token::Plus(self.ch);
                }
            }
            '-' => {
                if self.peek() == '-' {
                    self.read_char();
                    tok = Token::Dec(vec!['-', '-']);
                } else if self.peek() == '=' {
                    self.read_char();
                    tok = Token::MINUSEQ(vec!['-', '=']);
                } else {
                    tok = Token::Minus(self.ch);
                }
            }

            '*' => {
                if self.peek() == '=' {
                    self.read_char();
                    tok = Token::MULEQ(vec!['*', '=']);
                } else if self.peek() == '*' {
                    self.read_char();
                    tok = Token::Asterisk(vec!['*', '*']);
                } else {
                    tok = Token::Star(self.ch)
                }
            }

            '/' => {
                if self.peek() == '=' {
                    self.read_char();
                    tok = Token::DIVEQ(vec!['/', '=']);
                } else if self.peek() == '/' {
                    self.skip_comment();
                    return self.next_token();
                } else {
                    tok = Token::Slash(self.ch)
                }
            }

            '^' => {
                if self.peek() == '=' {
                    self.read_char();
                    tok = Token::POWEQ(vec!['^', '=']);
                } else {
                    tok = Token::POW(self.ch)
                }
            }

            '>' => {
                if self.peek() == '=' {
                    self.read_char();
                    tok = Token::GTE(vec!['>', '=']);
                } else if self.peek() == '>' {
                    self.read_char();
                    if self.peek() == '=' {
                        self.read_char();
                        tok = Token::RBITSEQ(vec!['>', '>', '=']);
                    } else {
                        tok = Token::RBitShifting(vec!['>', '>']);
                    }
                } else {
                    tok = Token::GT(self.ch)
                }
            }

            '<' => {
                if self.peek() == '=' {
                    self.read_char();
                    tok = Token::LTE(vec!['<', '=']);
                } else if self.peek() == '<' {
                    self.read_char();
                    if self.peek() == '=' {
                        self.read_char();
                        tok = Token::LBITSEQ(vec!['<', '<', '=']);
                    } else {
                        tok = Token::LBitShifting(vec!['<', '<']);
                    }
                } else {
                    tok = Token::LT(self.ch)
                }
            }

            '!' => {
                if self.peek() == '=' {
                    self.read_char();
                    tok = Token::NOTEQ(vec!['!', '=']);
                } else {
                    tok = Token::NOT(self.ch)
                }
            }

            '"' => tok = Token::DoubleQoute(self.ch),

            ':' => tok = Token::Colon(self.ch),
            ';' => tok = Token::SemiColon(self.ch),
            ',' => tok = Token::Comma(self.ch),
            '.' => {
                if self.peek() == '.' && self.peek_next() == '.' {
                    self.read_char();
                    self.read_char();
                    tok = Token::DotDotDot(vec!['.', '.', '.']);
                } else {
                    tok = Token::Illegal;
                }
            }

            '&' => {
                if self.peek() == '&' {
                    self.read_char();
                    tok = Token::AND(vec!['&', '&']);
                } else if self.peek() == '=' {
                    self.read_char();
                    tok = Token::AMPERSANDEQ(vec!['&', '=']);
                } else {
                    tok = Token::Ampersand(self.ch)
                }
            }

            '|' => {
                if self.peek() == '|' {
                    self.read_char();
                    tok = Token::OR(vec!['|', '|']);
                } else if self.peek() == '=' {
                    self.read_char();
                    tok = Token::BWISOREQ(vec!['|', '=']);
                } else {
                    tok = Token::BitwiseOR(self.ch)
                }
            }

            '%' => {
                if self.peek() == '=' {
                    self.read_char();
                    tok = Token::MODEQ(vec!['%', '=']);
                } else {
                    tok = Token::Mod(self.ch)
                }
            }

            '(' => tok = Token::Oprn(self.ch),
            ')' => tok = Token::Cprn(self.ch),

            '{' => tok = Token::OCbrk(self.ch),
            '}' => tok = Token::CCbrk(self.ch),

            '[' => tok = Token::Obrk(self.ch),
            ']' => tok = Token::Cbrk(self.ch),

            '\0' => tok = Token::EoF,
            _ => {
                if self.ch.is_alphabetic() {
                    let id: Vec<char> = read_ident(self);
                    match get_keyword(&id) {
                        Ok(keyword_token) => {
                            return keyword_token;
                        }

                        Err(_err) => {
                            return Token::Ident(id);
                        }
                    }
                } else if self.ch.is_numeric() {
                    let id: Vec<char> = read_number(self);
                    return Token::Number(id);
                } else {
                    return Token::Illegal;
                }
            }
        }
        self.read_char();
        tok
    }
}
