use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Add, Sub, Div, Mul, // + - / *
    Eq, NotEq, And, Or, Not, // == != && || !
    LessThan, GreaterThan, LessThanEqual, GreaterThanEqual, // < > <= >=
    Assign, AddAssign, SubAssign, DivAssign, MulAssign, // = += -= /= *=
    LParen, RParen, LSquareBracet, RSquareBracet, LCurlyBracet, RCurlyBracet, // ( ) [ ] { }
    Dot, Colon, Comma, SemiColon, // . : , ;
    Forward, // ->

    // TYPES
    String(String),
    Integer(String),
    Float(String),
    Identifier(String),

    // KEYWORDS
    True,    // true
    False,   // false
    If,      // if
    Else,    // else
    Let,     // let
    Fn,      // fn
    New,     // new
    Mut,     // mut
    Struct,  // struct
    For,     // for
    While,   // while
    Return,  // return
    ForEach, // foreach
    
    // MISCELLANEOUS
    Illegal(String),
    EOF, // End of file
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Add => write!(f, "+"), Token::Sub => write!(f, "-"), Token::Div => write!(f, "/"), Token::Mul => write!(f, "*"),
            Token::AddAssign => write!(f, "+="), Token::SubAssign => write!(f, "-="), Token::DivAssign => write!(f, "/="), Token::MulAssign => write!(f, "*="),
            Token::Eq => write!(f, "=="), Token::NotEq => write!(f, "!="), Token::And => write!(f, "&&"), Token::Or => write!(f, "||"), Token::Not => write!(f, "!"),
            Token::LessThan => write!(f, "<"), Token::GreaterThan => write!(f, ">"), 
            Token::LessThanEqual => write!(f, "<="), Token::GreaterThanEqual => write!(f, ">="),
            Token::LParen => write!(f, "("), Token::RParen => write!(f, ")"),
            Token::LSquareBracet => write!(f, "["), Token::RSquareBracet => write!(f, "]"),
            Token::LCurlyBracet => write!(f, "{{"), Token::RCurlyBracet => write!(f, "}}"),
            Token::Dot => write!(f, "."), Token::Colon => write!(f, ":"), Token::Comma => write!(f, ","), Token::SemiColon => write!(f, ";"),
            Token::Forward => write!(f, "->"),
            Token::Assign => write!(f, "="),
            Token::String(val) => write!(f, "\"{}\"", val),
            Token::Integer(val) => write!(f, "{}", val),
            Token::Float(val) => write!(f, "{}", val),
            Token::Identifier(val) => write!(f, "{}", val),
            Token::True => write!(f, "true"),
            Token::False => write!(f, "false"),
            Token::If => write!(f, "if"),
            Token::Else => write!(f, "else"),
            Token::Let => write!(f, "let"),
            Token::Fn => write!(f, "fn"),
            Token::New => write!(f, "new"),
            Token::Mut => write!(f, "mut"),
            Token::Struct => write!(f, "struct"),
            Token::For => write!(f, "for"),
            Token::While => write!(f, "while"),
            Token::Return => write!(f, "return"),
            Token::ForEach => write!(f, "foreach"),
            Token::Illegal(val) => write!(f, "ILLEGAL: {}", val),
            Token::EOF => write!(f, "EOF")
        }
    }
}

pub struct Tokenizer {
    current_char: u8,
    peak_char: u8,
    current: usize,
    chars: Vec<u8>,
    pub tokens: Vec<Token>,
}

impl Tokenizer {
    pub fn new(code: String) -> Tokenizer {
        let chars = code.as_bytes();
        let mut t = Tokenizer { current_char: 0, peak_char: 0, current: 0, chars: Vec::from(chars), tokens: Vec::new() };
        match (chars.get(0), chars.get(1)) {
            (Some(cur), Some(peak)) => {
                t.current_char = *cur;
                t.peak_char = *peak;
            },
            (Some(cur), None) => {
                t.current_char = *cur;
            },
            _ => {},
        };

        t
    }

    fn next_char(&mut self) {
        self.current += 1;
        match (self.chars.get(self.current), self.chars.get(self.current + 1)) {
            (Some(cur), Some(peak)) => {
                self.current_char = *cur;
                self.peak_char = *peak;
            },
            (Some(cur), None) => {
                self.current_char = *cur;
                self.peak_char = 0;
            }
            _ => {
                self.current_char = 0;
                self.peak_char = 0;
            },
        }
    }

    #[inline]
    fn handle_double_chars(&mut self, next_char: u8, single_token: Token, double_token: Token) {
        if self.peak_char == next_char {
            self.tokens.push(double_token);
            self.next_char();
        } else {
            self.tokens.push(single_token);
        }
    }

    fn get_illegal(&self) -> Token {
        Token::Illegal(self.current_char.to_string())
    }

    fn check_alpabetic(char: u8) -> bool {
        char.is_ascii_alphabetic() || char == b'_'
    }

    fn check_nameable(char: u8) -> bool {
        Tokenizer::check_alpabetic(char) || char.is_ascii_digit()
    }

    pub fn _print_tokens(&self) {
        for token in &self.tokens {
            print!("{token}");
            if token == &Token::SemiColon {
                print!("\n");
            } else {
                print!(" ");
            }
        }
        print!("\n");
    }

    pub fn tokenize(&mut self) {
        while self.current < self.chars.len() {
            match self.current_char {
                b'.' => self.tokens.push(Token::Dot),
                b',' => self.tokens.push(Token::Comma),
                b':' => self.tokens.push(Token::Colon),
                b';' => self.tokens.push(Token::SemiColon),
                b'(' => self.tokens.push(Token::LParen),
                b')' => self.tokens.push(Token::RParen),
                b'{' => self.tokens.push(Token::LCurlyBracet),
                b'}' => self.tokens.push(Token::RCurlyBracet),
                b'[' => self.tokens.push(Token::LSquareBracet),
                b']' => self.tokens.push(Token::RSquareBracet),
                b'+' => self.handle_double_chars(b'=', Token::Add, Token::AddAssign),
                b'-' => {
                    if self.peak_char == b'=' {
                        self.tokens.push(Token::SubAssign);
                        self.next_char();
                    } else if self.peak_char == b'>' {
                        self.tokens.push(Token::Forward);
                        self.next_char();
                    } else {
                        self.tokens.push(Token::Sub);
                    }
                },
                b'*' => self.handle_double_chars(b'=', Token::Mul, Token::MulAssign),
                b'/' => self.handle_double_chars(b'=', Token::Div, Token::DivAssign),
                b'=' => self.handle_double_chars(b'=', Token::Assign, Token::Eq),
                b'!' => self.handle_double_chars(b'=', Token::Not, Token::NotEq),
                b'&' => self.handle_double_chars(b'&', self.get_illegal(), Token::And),
                b'|' => self.handle_double_chars(b'|', self.get_illegal(), Token::Or),
                b'<' => self.handle_double_chars(b'=', Token::LessThan, Token::LessThanEqual),
                b'>' => self.handle_double_chars(b'=', Token::GreaterThan, Token::GreaterThanEqual),
                b'"' => self.tokenize_strings(),
                c if Tokenizer::check_alpabetic(c) => self.tokenize_identifier(),
                c if c.is_ascii_digit() => self.tokenize_numbers(),
                c if c.is_ascii_whitespace() => {},
                0 => self.tokens.push(Token::EOF),
                _ => self.tokens.push(self.get_illegal()),
            }
            self.next_char();
        }
        self.tokens.push(Token::EOF);
    }

    fn tokenize_strings(&mut self) {
        self.next_char();
        let mut string = Vec::new();
        while self.peak_char != b'"' && self.peak_char != 0 {
            string.push(self.current_char);
            self.next_char();
        }
        string.push(self.current_char);
        self.next_char();

        let string = String::from_utf8(string).unwrap(); // UTF-8 errors are not checked

        self.tokens.push(Token::String(string));
    }

    fn tokenize_numbers(&mut self) {
        let mut number = Vec::new();
        while self.peak_char.is_ascii_digit() {
            number.push(self.current_char);
            self.next_char();
        }
        if self.current_char.is_ascii_digit() {
            number.push(self.current_char);
        }
        
        if self.peak_char == b'.' {
            self.next_char();
            while self.peak_char.is_ascii_digit() {
                number.push(self.current_char);
                self.next_char();
            }
            if self.current_char.is_ascii_digit() {
                number.push(self.current_char);
            }

            let number = String::from_utf8(number).unwrap(); // UTF-8 errors are not checked
            self.tokens.push(Token::Float(number));
            return;
        }

        let number = String::from_utf8(number).unwrap(); // UTF-8 errors are not checked
        self.tokens.push(Token::Integer(number));
    }

    fn tokenize_identifier(&mut self) {
        let mut identifier = Vec::new();
        while Tokenizer::check_nameable(self.peak_char) {
            identifier.push(self.current_char);
            self.next_char();
        }
        if Tokenizer::check_nameable(self.current_char) {
            identifier.push(self.current_char);
        }

        let identifier = String::from_utf8(identifier).unwrap(); // UTF-8 errors are not checked

        match identifier.as_str() {
            "true" => self.tokens.push(Token::True),
            "false" => self.tokens.push(Token::False),
            "if" => self.tokens.push(Token::If),
            "else" => self.tokens.push(Token::Else),
            "fn" => self.tokens.push(Token::Fn),
            "new" => self.tokens.push(Token::New),
            "for" => self.tokens.push(Token::For),
            "mut" => self.tokens.push(Token::Mut),
            "while" => self.tokens.push(Token::While),
            "return" => self.tokens.push(Token::Return),
            "foreach" => self.tokens.push(Token::ForEach),
            "struct" => self.tokens.push(Token::Struct),
            "let" => self.tokens.push(Token::Let),
            _ => {
                self.tokens.push(Token::Identifier(identifier.clone()));
            }
        }
    }
}
