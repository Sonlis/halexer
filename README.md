# HAProxy Lexer

A basic lexer for HAProxy configuration files written in Rust.

## Architecture

```
┌─────────────────────────────────────┐
│           Main Entry               │
│           src/main.rs               │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│         Lexer Module               │
│          src/lexer.rs               │
│                                     │
│  ┌────────────┐  ┌─────────────┐   │
│  │  Lexer     │  │  tokenize() │   │
│  │  struct    │  │  function   │   │
│  └────────────┘  └─────────────┘   │
└──────────────┬──────────────────────┘
               │
       Produces Tokens
               │
               ▼
┌─────────────────────────────────────┐
│         Token Module               │
│          src/token.rs               │
│                                     │
│  TokenKind enum:                    │
│  - Keywords (global, frontend...)   │
│  - Literals (ident, string, num)    │
│  - Operators (+-*/, etc)            │
│  - Punctuation                      │
│  - Special (NewLine, Eof)           │
└─────────────────────────────────────┘
```

## Features

- **Token Types**: Supports all common HAProxy tokens including keywords, identifiers, strings, numbers, and operators
- **Comments**: HAProxy-style comments (starting with `#`) are skipped
- **Keywords**: Recognizes HAProxy-specific keywords like `global`, `frontend`, `backend`, `server`, etc.
- **Line/Column Tracking**: Each token tracks its position in the source for error reporting
- **Strings**: Supports both single and double-quoted strings with escape sequences

## Usage

```rust
use halexer::lexer::tokenize;

let source = "frontend http\n  bind *:80\n";
let tokens = tokenize(source);

for token in tokens {
    println!("{:?}", token);
}
```

## Running

```bash
nix develop      # Enter development shell
cargo run        # Run the demo
```
