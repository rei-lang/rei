mod lexer;
use lexer::{Lexer, Token};

fn main() {
    let input = std::fs::read_to_string("./main.rei").expect("failed to read file");

    let mut lexer = Lexer::new(input.chars().collect());

    loop {
        let tok = lexer.next_token();
        if let Token::EoF = tok {
            break;
        } else if let Token::Illegal = tok {
            break;
        } else {
            println!("{:?}", tok);
        }
    }
    println!("{}", char::from(lexer.ch));
}
