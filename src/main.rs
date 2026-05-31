use thrax::lexer::Lexer;

fn main() {
    let mut lexer = Lexer::new();

    let source = "\
\"hi\" 'bye'\t123\r\n4.5
import 'byte.grm' as HEY_THERE
export something
func return byte utf8
()=:;[]{}|*+@,.?$/";

    for token in lexer.lex(source) {
        println!("{:?}", token);
    }

}
