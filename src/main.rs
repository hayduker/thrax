use thrax::lexer::{Lexer, Token, TokenClass};

fn main() {
    let mut lexer = Lexer::new("\"\"\"\"");

    loop {
        let token = lexer.next_token();
        println!("{:?}", token);
    
        if token.class == TokenClass::Eos { break }
    }

}
