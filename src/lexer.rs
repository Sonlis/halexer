use crate::token::{Token, TokenKind};

pub struct Lexer {
    source: String,
    position: usize,
    line: usize,
    column: usize,
    current_char: char,
}

impl Lexer {
    pub fn new(source: impl Into<String>) -> Self {
        let source = source.into();
        let current_char = source.chars().next().unwrap_or('\0');
        Self {
            source,
            position: 0,
            line: 1,
            column: 1,
            current_char,
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        if self.current_char == '\0' {
            return Token::new(TokenKind::Eof, self.line, self.column);
        }

        if self.current_char == '\n' {
            let token = Token::new(TokenKind::NewLine, self.line, self.column);
            self.advance();
            return token;
        }

        if self.current_char == '#' {
            self.skip_comment();
            return self.next_token();
        }

        if self.current_char.is_ascii_alphabetic() || self.current_char == '_' {
            return self.read_identifier();
        }

        if self.current_char.is_ascii_digit() {
            return self.read_number();
        }

        match self.current_char {
            '"' => self.read_string(),
            '\'' => self.read_string(),
            ',' => self.single_char_token(TokenKind::Comma),
            ';' => self.single_char_token(TokenKind::Semicolon),
            ':' => self.single_char_token(TokenKind::Colon),
            '{' => self.single_char_token(TokenKind::LBrace),
            '}' => self.single_char_token(TokenKind::RBrace),
            '=' => self.single_char_token(TokenKind::Equals),
            '|' => self.single_char_token(TokenKind::Pipe),
            '&' => self.single_char_token(TokenKind::Ampersand),
            '!' => self.single_char_token(TokenKind::Exclamation),
            '+' => self.single_char_token(TokenKind::Plus),
            '-' => self.single_char_token(TokenKind::Minus),
            '*' => self.single_char_token(TokenKind::Asterisk),
            '/' => self.single_char_token(TokenKind::Slash),
            '%' => self.single_char_token(TokenKind::Percent),
            '<' => self.check_two_char_op('<', '=', TokenKind::Lt, TokenKind::Le),
            '>' => self.check_two_char_op('>', '=', TokenKind::Gt, TokenKind::Ge),
            _ => {
                let token = Token::new(
                    TokenKind::Ident(self.current_char.to_string()),
                    self.line,
                    self.column,
                );
                self.advance();
                token
            }
        }
    }

    fn advance(&mut self) {
        if self.current_char == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        self.position += 1;
        self.current_char = self.source.chars().nth(self.position).unwrap_or('\0');
    }

    fn skip_whitespace(&mut self) {
        while self.current_char.is_ascii_whitespace() && self.current_char != '\n' {
            self.advance();
        }
    }

    fn skip_comment(&mut self) {
        while self.current_char != '\n' && self.current_char != '\0' {
            self.advance();
        }
    }

    fn read_identifier(&mut self) -> Token {
        let line = self.line;
        let col = self.column;
        let mut ident = String::new();

        while self.current_char.is_ascii_alphanumeric()
            || self.current_char == '_'
            || self.current_char == '-'
        {
            ident.push(self.current_char);
            self.advance();
        }

        let kind = self.identifier_to_keyword(&ident);
        Token::new(kind, line, col)
    }

    fn identifier_to_keyword(&self, ident: &str) -> TokenKind {
        let lower = ident.to_lowercase();
        match lower.as_str() {
            "global" => TokenKind::Global,
            "defaults" => TokenKind::Defaults,
            "frontend" => TokenKind::Frontend,
            "backend" => TokenKind::Backend,
            "listen" => TokenKind::Listen,
            "server" => TokenKind::Server,
            "use_backend" => TokenKind::UseBackend,
            "default_backend" => TokenKind::DefaultBackend,
            "bind" => TokenKind::Bind,
            "option" => TokenKind::Option,
            "timeout" => TokenKind::Timeout,
            "mode" => TokenKind::Mode,
            "balance" => TokenKind::Balance,
            "acl" => TokenKind::Acl,
            _ => TokenKind::Ident(ident.to_string()),
        }
    }

    fn read_number(&mut self) -> Token {
        let line = self.line;
        let col = self.column;
        let mut num_str = String::new();

        while self.current_char.is_ascii_digit() || self.current_char == '.' {
            num_str.push(self.current_char);
            self.advance();
        }

        let num = num_str.parse::<f64>().unwrap_or(0.0);
        Token::new(TokenKind::Number(num), line, col)
    }

    fn read_string(&mut self) -> Token {
        let line = self.line;
        let col = self.column;
        let quote = self.current_char;
        self.advance();

        let mut string = String::new();
        while self.current_char != quote && self.current_char != '\0' {
            if self.current_char == '\\' {
                self.advance();
                match self.current_char {
                    'n' => string.push('\n'),
                    't' => string.push('\t'),
                    'r' => string.push('\r'),
                    '\\' => string.push('\\'),
                    '"' => string.push('"'),
                    '\'' => string.push('\''),
                    _ => string.push(self.current_char),
                }
            } else {
                string.push(self.current_char);
            }
            self.advance();
        }

        self.advance();
        Token::new(TokenKind::String(string), line, col)
    }

    fn single_char_token(&mut self, kind: TokenKind) -> Token {
        let token = Token::new(kind, self.line, self.column);
        self.advance();
        token
    }

    fn check_two_char_op(
        &mut self,
        first: char,
        second: char,
        single: TokenKind,
        double: TokenKind,
    ) -> Token {
        let line = self.line;
        let col = self.column;
        self.advance();

        if self.current_char == second {
            self.advance();
            Token::new(double, line, col)
        } else {
            Token::new(single, line, col)
        }
    }
}

pub fn tokenize(source: impl Into<String>) -> Vec<Token> {
    let mut lexer = Lexer::new(source);
    let mut tokens = Vec::new();

    loop {
        let token = lexer.next_token();
        let is_eof = matches!(token.kind, TokenKind::Eof);
        tokens.push(token);
        if is_eof {
            break;
        }
    }

    tokens
}
