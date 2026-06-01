use thrax::lexer::Lexer;

fn main() {
    let mut lexer = Lexer::new();

    let source = r#"second_phase = delspace
                                            word
                                            (reduce_spaces word)*
                                            delspace;"#;

    for token in lexer.lex(source) {
        println!("{:?}", token);
    }

}
