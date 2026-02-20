mod lexer;
mod token;

use lexer::tokenize;

fn main() {
    let config = r#"
global
    maxconn 4096
    user haproxy
    group haproxy

defaults
    timeout connect 5000ms
    timeout client 50000ms

frontend http_front
    bind *:80
    default_backend http_back

backend http_back
    balance roundrobin
    server server1 127.0.0.1:8080 check
    server server2 127.0.0.1:8081 check
"#;

    println!("HAProxy Lexer Demo\n");
    println!("Input configuration:");
    println!("{}", config);
    println!("\nTokens:");
    println!("{:<20} {:<10} {:<10}", "Kind", "Line", "Column");
    println!("{}", "-".repeat(40));

    let tokens = tokenize(config);
    for token in tokens {
        let kind_str = format!("{:?}", token.kind);
        println!("{:<20} {:<10} {:<10}", kind_str, token.line, token.column);
    }
}
