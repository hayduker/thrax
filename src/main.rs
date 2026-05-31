use thrax::lexer::Lexer;

fn main() {
    let mut lexer = Lexer::new();

    for token in lexer.lex("\"hi\"'bye'") {
        println!("{:?}", token);
    }

}
