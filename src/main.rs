mod lexer;
use lexer::*;

fn main() {
    let content = std::fs::read_to_string("./main.rei").unwrap();
    let mut lexer = Lexer::new(content);
    loop {
        let token = lexer.next();
        print!(
            ":{}:{} ",
            lexer.start_pos.line,
            lexer.start_pos.offset - lexer.start_pos.line_start
        );
        print!("{token:?}");
        if let Some(s) = lexer.string.take() {
            println!(" {s:?}")
        } else if let Some(s) = lexer.integer.take() {
            println!(" {s:?}")
        } else {
            println!()
        }
        if token == Token::Eof || token == Token::Error {
            break;
        }
    }
}
