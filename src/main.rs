use thrax::lexer::{Lexer, TokenClass};

fn main() {
    let mut lexer = Lexer::new("\"hello\"\"goodbye\"");

    loop {
        let token = lexer.next_token();
        println!("{:?}", token);
    
        if token.class == TokenClass::Eos { break }
    }

}
