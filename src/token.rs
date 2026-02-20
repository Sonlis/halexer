#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Special tokens
    Eof,
    NewLine,

    // Literals
    Ident(String),
    String(String),
    Number(f64),

    // Keywords
    Global,
    Defaults,
    Frontend,
    Backend,
    Listen,
    Server,
    UseBackend,
    DefaultBackend,
    Bind,
    Option,
    Timeout,
    Mode,
    Balance,
    Acl,
    Rule,
    Stats,

    // Punctuation
    Colon,
    Comma,
    Semicolon,
    LBrace,
    RBrace,
    Equals,
    Pipe,
    Ampersand,
    Exclamation,

    // Operators
    Plus,
    Minus,
    Asterisk,
    Slash,
    Percent,
    Lt,
    Gt,
    Le,
    Ge,
    Eq,
    Neq,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(kind: TokenKind, line: usize, column: usize) -> Self {
        Token { kind, line, column }
    }
}
