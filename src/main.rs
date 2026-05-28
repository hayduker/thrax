use thrax::lexer::Lexer;

fn main() {
    let lexer = Lexer::new("\"hello\"\"goodbye\"");

    for token in lexer {
        println!("{:?}", token);
    }

}
