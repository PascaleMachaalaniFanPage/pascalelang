#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Keywords
    SaharSahar,
    Khayala,
    NourElShams,
    Melhem,
    Tazakar,
    Iza,
    WallaIza,
    Illa,
    Sahar,
    Khalas,
    Kammel,
    DaqetGalbi,
    HobbiMeshHaky,
    Sarkha,
    Jarrib,
    Samah,
    Akid,
    Kizb,
    Fadi,

    // Identifiers & Literals
    Identifier(String),
    Int(i64),
    Float(f64),
    StringVal(String),

    // Operators & Symbols
    Plus,
    Minus,
    Star,
    Slash,
    Assign,
    DoubleAssign,
    Neq,
    Lt,
    Gt,
    Lte,
    Gte,
    And,
    Or,
    Not,
    Dot,

    // Punctuation
    OpenParen,
    CloseParen,
    OpenBrace,
    CloseBrace,
    OpenBracket,
    CloseBracket,
    Comma,
    Semicolon,

    EOF,
}

#[derive(Debug, Clone)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone)]
pub struct TokenInfo {
    pub token: Token,
    pub pos: Position,
}

pub struct Lexer<'a> {
    _input: &'a str,
    chars: std::iter::Peekable<std::str::CharIndices<'a>>,
    line: usize,
    column: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            _input: input,
            chars: input.char_indices().peekable(),
            line: 1,
            column: 1,
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.chars.peek().map(|&(_, c)| c)
    }

    fn advance(&mut self) -> Option<char> {
        if let Some((_, c)) = self.chars.next() {
            if c == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
            Some(c)
        } else {
            None
        }
    }

    pub fn next_token(&mut self) -> Result<TokenInfo, String> {
        self.skip_whitespace_and_comments();

        let current_pos = Position {
            line: self.line,
            column: self.column,
        };

        let c = match self.peek() {
            Some(c) => c,
            None => {
                return Ok(TokenInfo {
                    token: Token::EOF,
                    pos: current_pos,
                })
            }
        };

        // Identifiers and Keywords
        if c.is_alphabetic() || c == '_' {
            let mut ident = String::new();
            while let Some(ch) = self.peek() {
                if ch.is_alphanumeric() || ch == '_' {
                    ident.push(self.advance().unwrap());
                } else {
                    break;
                }
            }

            let token = match ident.as_str() {
                "sahar_sahar" => Token::SaharSahar,
                "khayala" => Token::Khayala,
                "nour_el_shams" => Token::NourElShams,
                "melhem" => Token::Melhem,
                "tazakar" => Token::Tazakar,
                "iza" => Token::Iza,
                "walla_iza" => Token::WallaIza,
                "illa" => Token::Illa,
                "sahar" => Token::Sahar,
                "khalas" => Token::Khalas,
                "kammel" => Token::Kammel,
                "daqet_galbi" => Token::DaqetGalbi,
                "hobbi_mesh_haky" => Token::HobbiMeshHaky,
                "sarkha" => Token::Sarkha,
                "jarrib" => Token::Jarrib,
                "samah" => Token::Samah,
                "akid" => Token::Akid,
                "kizb" => Token::Kizb,
                "fadi" => Token::Fadi,
                _ => Token::Identifier(ident),
            };

            return Ok(TokenInfo {
                token,
                pos: current_pos,
            });
        }

        // Numbers
        if c.is_ascii_digit() {
            let mut num_str = String::new();
            let mut is_float = false;

            while let Some(ch) = self.peek() {
                if ch.is_ascii_digit() {
                    num_str.push(self.advance().unwrap());
                } else if ch == '.' {
                    // Check if the next char is also a digit to prevent matching dots in library calls like 'abou_chedid.mutlaq'
                    // We peek ahead manually or check if the dot is followed by a digit.
                    // Let's look ahead to see what's after the dot.
                    let mut temp_chars = self.chars.clone();
                    temp_chars.next(); // skip dot index
                    if let Some((_, next_ch)) = temp_chars.next() {
                        if next_ch.is_ascii_digit() {
                            is_float = true;
                            num_str.push(self.advance().unwrap()); // consume '.'
                            num_str.push(self.advance().unwrap()); // consume first digit of decimal
                            continue;
                        }
                    }
                    break;
                } else {
                    break;
                }
            }

            let token = if is_float {
                match num_str.parse::<f64>() {
                    Ok(val) => Token::Float(val),
                    Err(e) => return Err(format!("Invalid float literal '{}': {}", num_str, e)),
                }
            } else {
                match num_str.parse::<i64>() {
                    Ok(val) => Token::Int(val),
                    Err(e) => return Err(format!("Invalid integer literal '{}': {}", num_str, e)),
                }
            };

            return Ok(TokenInfo {
                token,
                pos: current_pos,
            });
        }

        // Strings
        if c == '"' {
            self.advance(); // consume opening quote
            let mut string_val = String::new();
            let mut closed = false;

            while let Some(ch) = self.peek() {
                if ch == '"' {
                    self.advance();
                    closed = true;
                    break;
                } else if ch == '\\' {
                    self.advance(); // consume '\'
                    if let Some(escaped) = self.advance() {
                        match escaped {
                            'n' => string_val.push('\n'),
                            't' => string_val.push('\t'),
                            'r' => string_val.push('\r'),
                            '\\' => string_val.push('\\'),
                            '"' => string_val.push('"'),
                            _ => return Err(format!("Unknown escape sequence \\{}", escaped)),
                        }
                    } else {
                        return Err("Unterminated escape sequence in string literal".to_string());
                    }
                } else {
                    string_val.push(self.advance().unwrap());
                }
            }

            if !closed {
                return Err("Unterminated string literal".to_string());
            }

            return Ok(TokenInfo {
                token: Token::StringVal(string_val),
                pos: current_pos,
            });
        }

        // Operators & Punctuation
        self.advance(); // consume current character

        let token = match c {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '.' => Token::Dot,
            ',' => Token::Comma,
            ';' => Token::Semicolon,
            '(' => Token::OpenParen,
            ')' => Token::CloseParen,
            '{' => Token::OpenBrace,
            '}' => Token::CloseBrace,
            '[' => Token::OpenBracket,
            ']' => Token::CloseBracket,
            '=' => {
                if self.peek() == Some('=') {
                    self.advance();
                    Token::DoubleAssign
                } else {
                    Token::Assign
                }
            }
            '!' => {
                if self.peek() == Some('=') {
                    self.advance();
                    Token::Neq
                } else {
                    Token::Not
                }
            }
            '<' => {
                if self.peek() == Some('=') {
                    self.advance();
                    Token::Lte
                } else {
                    Token::Lt
                }
            }
            '>' => {
                if self.peek() == Some('=') {
                    self.advance();
                    Token::Gte
                } else {
                    Token::Gt
                }
            }
            '&' => {
                if self.peek() == Some('&') {
                    self.advance();
                    Token::And
                } else {
                    return Err(format!("Unexpected character '&' at line {}, column {}", current_pos.line, current_pos.column));
                }
            }
            '|' => {
                if self.peek() == Some('|') {
                    self.advance();
                    Token::Or
                } else {
                    return Err(format!("Unexpected character '|' at line {}, column {}", current_pos.line, current_pos.column));
                }
            }
            _ => return Err(format!("Unexpected character '{}' at line {}, column {}", c, current_pos.line, current_pos.column)),
        };

        Ok(TokenInfo {
            token,
            pos: current_pos,
        })
    }

    fn skip_whitespace_and_comments(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else if c == '#' {
                // Shell/Python style single-line comment
                while let Some(ch) = self.peek() {
                    self.advance();
                    if ch == '\n' {
                        break;
                    }
                }
            } else if c == '/' {
                // Lookahead to see if it's a comment //
                let mut temp_chars = self.chars.clone();
                temp_chars.next(); // skip first slash index
                if let Some((_, '/')) = temp_chars.next() {
                    // C-style single-line comment
                    while let Some(ch) = self.peek() {
                        self.advance();
                        if ch == '\n' {
                            break;
                        }
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lex_basic() {
        let input = "khayala x = 10.5; # This is a comment\nsahar_sahar()";
        let mut lexer = Lexer::new(input);

        let t1 = lexer.next_token().unwrap();
        assert_eq!(t1.token, Token::Khayala);
        assert_eq!(t1.pos.line, 1);
        assert_eq!(t1.pos.column, 1);

        let t2 = lexer.next_token().unwrap();
        assert_eq!(t2.token, Token::Identifier("x".to_string()));

        let t3 = lexer.next_token().unwrap();
        assert_eq!(t3.token, Token::Assign);

        let t4 = lexer.next_token().unwrap();
        assert_eq!(t4.token, Token::Float(10.5));

        let t5 = lexer.next_token().unwrap();
        assert_eq!(t5.token, Token::Semicolon);

        let t6 = lexer.next_token().unwrap();
        assert_eq!(t6.token, Token::SaharSahar);

        let t7 = lexer.next_token().unwrap();
        assert_eq!(t7.token, Token::OpenParen);

        let t8 = lexer.next_token().unwrap();
        assert_eq!(t8.token, Token::CloseParen);

        let t9 = lexer.next_token().unwrap();
        assert_eq!(t9.token, Token::EOF);
    }
}
