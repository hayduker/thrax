use thrax::lexer::{TokenClass, Token, Lexer};

macro_rules! tok {
    ($class:ident) => {
        Token { class: TokenClass::$class }
    };
}

fn run_lexer_test<'src>(input: &'src str, expected: Vec<Token<'src>>) {
    let tokens = Lexer::new().lex(input);
    assert_eq!(tokens, expected);
}

// Connector characters

#[test]
fn lex_lparen() {
    run_lexer_test("(", vec![tok!(LParen), tok!(Eos)]);
}

#[test]
fn lex_rparen() {
    run_lexer_test(")", vec![tok!(RParen), tok!(Eos)]);
}

#[test]
fn lex_equal() {
    run_lexer_test("=", vec![tok!(Equal), tok!(Eos)]);
}

#[test]
fn lex_colon() {
    run_lexer_test(":", vec![tok!(Colon), tok!(Eos)]);
}

#[test]
fn lex_semicolon() {
    run_lexer_test(";", vec![tok!(Semicolon), tok!(Eos)]);
}

#[test]
fn lex_lsqr() {
    run_lexer_test("[", vec![tok!(LSqr), tok!(Eos)]);
}

#[test]
fn lex_rsqr() {
    run_lexer_test("]", vec![tok!(RSqr), tok!(Eos)]);
}

#[test]
fn lex_lcurly() {
    run_lexer_test("{", vec![tok!(LCurly), tok!(Eos)]);
}

#[test]
fn lex_rcurly() {
    run_lexer_test("}", vec![tok!(RCurly), tok!(Eos)]);
}

#[test]
fn lex_pipe() {
    run_lexer_test("|", vec![tok!(Pipe), tok!(Eos)]);
}

#[test]
fn lex_star() {
    run_lexer_test("*", vec![tok!(Star), tok!(Eos)]);
}

#[test]
fn lex_plus() {
    run_lexer_test("+", vec![tok!(Plus), tok!(Eos)]);
}

#[test]
fn lex_minus() {
    run_lexer_test("-", vec![tok!(Minus), tok!(Eos)]);
}

#[test]
fn lex_at() {
    run_lexer_test("@", vec![tok!(At), tok!(Eos)]);
}

#[test]
fn lex_comma() {
    run_lexer_test(",", vec![tok!(Comma), tok!(Eos)]);
}

#[test]
fn lex_dot() {
    run_lexer_test(".", vec![tok!(Dot), tok!(Eos)]);
}

#[test]
fn lex_question() {
    run_lexer_test("?", vec![tok!(Question), tok!(Eos)]);
}

#[test]
fn lex_dollar() {
    run_lexer_test("$", vec![tok!(Dollar), tok!(Eos)]);
}

#[test]
fn lex_slash() {
    run_lexer_test("/", vec![tok!(Slash), tok!(Eos)]);
}

#[test]
fn lex_langle() {
    run_lexer_test("<", vec![tok!(LAngle), tok!(Eos)]);
}

#[test]
fn lex_rangle() {
    run_lexer_test(">", vec![tok!(RAngle), tok!(Eos)]);
}

#[test]
fn lex_double_string_literal_0() {
    run_lexer_test("\"hello\"", vec![
        Token { class: TokenClass::DoubleQuotedString("hello") },
        tok!(Eos),
    ]);
}

#[test]
fn lex_double_string_literal_1() {
    run_lexer_test("\"hel'lo\"", vec![
        Token { class: TokenClass::DoubleQuotedString("hel'lo") },
        tok!(Eos),
    ]);
}

#[test]
fn lex_string_literal_0() {
    run_lexer_test("'hello'", vec![
        Token { class: TokenClass::QuotedString("hello") },
        tok!(Eos),
    ]);
}

#[test]
fn lex_string_literal_1() {
    run_lexer_test("'hel\"lo'", vec![
        Token { class: TokenClass::QuotedString("hel\"lo") },
        tok!(Eos),
    ]);
}

#[test]
fn lex_whitespace() {
    run_lexer_test(" \t\r\n", vec![tok!(Eos)]);
}

#[test]
fn lex_integer() {
    run_lexer_test("123", vec![
        Token { class: TokenClass::Integer(123) },
        tok!(Eos),
    ]);
}

#[test]
fn lex_float() {
    run_lexer_test("123.456", vec![
        Token { class: TokenClass::Float(123.456) },
        tok!(Eos),
    ]);
}

#[test]
fn lex_identifier() {
    run_lexer_test("insspace", vec![
        Token { class: TokenClass::Descriptor("insspace") },
        tok!(Eos),
    ]);
}

#[test]
fn lex_import() {
    run_lexer_test("import", vec![
        tok!(Import),
        tok!(Eos),
    ]);
}

#[test]
fn lex_as() {
    run_lexer_test("as", vec![
        tok!(As),
        tok!(Eos),
    ]);
}

#[test]
fn lex_export() {
    run_lexer_test("export", vec![
        tok!(Export),
        tok!(Eos),
    ]);
}

#[test]
fn lex_func() {
    run_lexer_test("func", vec![
        tok!(Func),
        tok!(Eos),
    ]);
}

#[test]
fn lex_return() {
    run_lexer_test("return", vec![
        tok!(Return),
        tok!(Eos),
    ]);
}

#[test]
fn lex_byte() {
    run_lexer_test("byte", vec![
        tok!(Byte),
        tok!(Eos),
    ]);
}

#[test]
fn lex_utf8() {
    run_lexer_test("utf8", vec![
        tok!(Utf8),
        tok!(Eos),
    ]);
}

#[should_panic]
#[test]
fn lex_missing_decimal() {
    run_lexer_test("123.", vec![]);
}

#[test]
fn lex_real_input_00() {
    run_lexer_test("import 'byte.grm' as bytelib;", vec![
        tok!(Import),
        Token { class: TokenClass::QuotedString("byte.grm") },
        tok!(As),
        Token { class: TokenClass::Descriptor("bytelib") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_01() {
    run_lexer_test("import 'byte.grm' as bytelib;", vec![
        tok!(Import),
        Token { class: TokenClass::QuotedString("byte.grm") },
        tok!(As),
        Token { class: TokenClass::Descriptor("bytelib") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_02() {
    run_lexer_test("import 'numbers.grm' as numbers;", vec![
        tok!(Import),
        Token { class: TokenClass::QuotedString("numbers.grm") },
        tok!(As),
        Token { class: TokenClass::Descriptor("numbers") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_03() {
    run_lexer_test(r#"insspace = "" : " ";"#, vec![
        Token { class: TokenClass::Descriptor("insspace") },
        tok!(Equal),
        Token { class: TokenClass::DoubleQuotedString("") },
        tok!(Colon),
        Token { class: TokenClass::DoubleQuotedString(" ") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_04() {
    run_lexer_test(r#"reduce_spaces = bytelib.kSpace+ : " ";"#, vec![
        Token { class: TokenClass::Descriptor("reduce_spaces") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("bytelib") },
        tok!(Dot),
        Token { class: TokenClass::Descriptor("kSpace") },
        tok!(Plus),
        tok!(Colon),
        Token { class: TokenClass::DoubleQuotedString(" ") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_05() {
    run_lexer_test(r#"delspace = bytelib.kSpace* : "";"#, vec![
        Token { class: TokenClass::Descriptor("delspace") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("bytelib") },
        tok!(Dot),
        Token { class: TokenClass::Descriptor("kSpace") },
        tok!(Star),
        tok!(Colon),
        Token { class: TokenClass::DoubleQuotedString("") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_06() {
    run_lexer_test(r#"sigma_star = bytelib.kBytes*;"#, vec![
        Token { class: TokenClass::Descriptor("sigma_star") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("bytelib") },
        tok!(Dot),
        Token { class: TokenClass::Descriptor("kBytes") },
        tok!(Star),
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_07() {
    run_lexer_test(r#"punct_not_period = bytelib.kPunct - ".";"#, vec![
        Token { class: TokenClass::Descriptor("punct_not_period") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("bytelib") },
        tok!(Dot),
        Token { class: TokenClass::Descriptor("kPunct") },
        tok!(Minus),
        Token { class: TokenClass::DoubleQuotedString(".") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_08() {
    run_lexer_test(r#"separate_punct1 = CDRewrite["" : " ", "", punct_not_period, sigma_star];"#, vec![
        Token { class: TokenClass::Descriptor("separate_punct1") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("CDRewrite") },
        tok!(LSqr),
        Token { class: TokenClass::DoubleQuotedString("") },
        tok!(Colon),
        Token { class: TokenClass::DoubleQuotedString(" ") },
        tok!(Comma),
        Token { class: TokenClass::DoubleQuotedString("") },
        tok!(Comma),
        Token { class: TokenClass::Descriptor("punct_not_period") },
        tok!(Comma),
        Token { class: TokenClass::Descriptor("sigma_star") },
        tok!(RSqr),
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_09() {
    run_lexer_test(r#"separate_punct2 = CDRewrite["" : " ", punct_not_period, "", sigma_star];"#, vec![
        Token { class: TokenClass::Descriptor("separate_punct2") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("CDRewrite") },
        tok!(LSqr),
        Token { class: TokenClass::DoubleQuotedString("") },
        tok!(Colon),
        Token { class: TokenClass::DoubleQuotedString(" ") },
        tok!(Comma),
        Token { class: TokenClass::Descriptor("punct_not_period") },
        tok!(Comma),
        Token { class: TokenClass::DoubleQuotedString("") },
        tok!(Comma),
        Token { class: TokenClass::Descriptor("sigma_star") },
        tok!(RSqr),
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_10() {
    run_lexer_test(r#"separate_punct = separate_punct1 @ separate_punct2;"#, vec![
        Token { class: TokenClass::Descriptor("separate_punct") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("separate_punct1") },
        tok!(At),
        Token { class: TokenClass::Descriptor("separate_punct2") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_11() {
    run_lexer_test(r#"
        separate_final_period = CDRewrite["" : " ",
                                          "",
                                          "."
                                          (bytelib.kPunct | bytelib.kSpace)* "[EOS]",
                                          sigma_star];"#, vec![
        Token { class: TokenClass::Descriptor("separate_final_period") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("CDRewrite") },
        tok!(LSqr),
        Token { class: TokenClass::DoubleQuotedString("") },
        tok!(Colon),
        Token { class: TokenClass::DoubleQuotedString(" ") },
        tok!(Comma),
        Token { class: TokenClass::DoubleQuotedString("") },
        tok!(Comma),
        Token { class: TokenClass::DoubleQuotedString(".") },
        tok!(LParen),
        Token { class: TokenClass::Descriptor("bytelib") },
        tok!(Dot),
        Token { class: TokenClass::Descriptor("kPunct") },
        tok!(Pipe),
        Token { class: TokenClass::Descriptor("bytelib") },
        tok!(Dot),
        Token { class: TokenClass::Descriptor("kSpace") },
        tok!(RParen),
        tok!(Star),
        Token { class: TokenClass::DoubleQuotedString("[EOS]") },
        tok!(Comma),
        Token { class: TokenClass::Descriptor("sigma_star") },
        tok!(RSqr),
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_12() {
    run_lexer_test(r#"first_phase = Optimize[separate_punct @ separate_final_period];"#, vec![
        Token { class: TokenClass::Descriptor("first_phase") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("Optimize") },
        tok!(LSqr),
        Token { class: TokenClass::Descriptor("separate_punct") },
        tok!(At),
        Token { class: TokenClass::Descriptor("separate_final_period") },
        tok!(RSqr),
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_13() {
    run_lexer_test(r#"ernest_equivalents = StringFile['ernest.txt'];"#, vec![
        Token { class: TokenClass::Descriptor("ernest_equivalents") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("StringFile") },
        tok!(LSqr),
        Token { class: TokenClass::QuotedString("ernest.txt") },
        tok!(RSqr),
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_14() {
    run_lexer_test(r#"ernest = ernest_equivalents : "Ernest";"#, vec![
        Token { class: TokenClass::Descriptor("ernest") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("ernest_equivalents") },
        tok!(Colon),
        Token { class: TokenClass::DoubleQuotedString("Ernest") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_15() {
    run_lexer_test(r#"anyword = bytelib.kNotSpace+;"#, vec![
        Token { class: TokenClass::Descriptor("anyword") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("bytelib") },
        tok!(Dot),
        Token { class: TokenClass::Descriptor("kNotSpace") },
        tok!(Plus),
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_16() {
    run_lexer_test(r#"number = numbers.NUMBERS;"#, vec![
        Token { class: TokenClass::Descriptor("number") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("numbers") },
        tok!(Dot),
        Token { class: TokenClass::Descriptor("NUMBERS") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_17() {
    run_lexer_test(r#"word = (anyword <1.5>) | number | ernest;"#, vec![
        Token { class: TokenClass::Descriptor("word") },
        tok!(Equal),
        tok!(LParen),
        Token { class: TokenClass::Descriptor("anyword") },
        tok!(LAngle),
        Token { class: TokenClass::Float(1.5) },
        tok!(RAngle),
        tok!(RParen),
        tok!(Pipe),
        Token { class: TokenClass::Descriptor("number") },
        tok!(Pipe),
        Token { class: TokenClass::Descriptor("ernest") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_18() {
    run_lexer_test(r#"second_phase = delspace
                                            word
                                            (reduce_spaces word)*
                                            delspace;"#, vec![
        Token { class: TokenClass::Descriptor("second_phase") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("delspace") },
        Token { class: TokenClass::Descriptor("word") },
        tok!(LParen),
        Token { class: TokenClass::Descriptor("reduce_spaces") },
        Token { class: TokenClass::Descriptor("word") },
        tok!(RParen),
        tok!(Star),
        Token { class: TokenClass::Descriptor("delspace") },
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_19() {
    run_lexer_test(r#"regroupings = ("n ' t" : " n't") | (" ' s" : " 's") ;"#, vec![
        Token { class: TokenClass::Descriptor("regroupings") },
        tok!(Equal),
        tok!(LParen),
        Token { class: TokenClass::DoubleQuotedString("n ' t") },
        tok!(Colon),
        Token { class: TokenClass::DoubleQuotedString(" n't") },
        tok!(RParen),
        tok!(Pipe),
        tok!(LParen),
        Token { class: TokenClass::DoubleQuotedString(" ' s") },
        tok!(Colon),
        Token { class: TokenClass::DoubleQuotedString(" 's") },
        tok!(RParen),
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_20() {
    run_lexer_test(r#"final_phase = CDRewrite[regroupings, "", (bytelib.kSpace | "[EOS]"), sigma_star];"#, vec![
        Token { class: TokenClass::Descriptor("final_phase") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("CDRewrite") },
        tok!(LSqr),
        Token { class: TokenClass::Descriptor("regroupings") },
        tok!(Comma),
        Token { class: TokenClass::DoubleQuotedString("") },
        tok!(Comma),
        tok!(LParen),
        Token { class: TokenClass::Descriptor("bytelib") },
        tok!(Dot),
        Token { class: TokenClass::Descriptor("kSpace") },
        tok!(Pipe),
        Token { class: TokenClass::DoubleQuotedString("[EOS]") },
        tok!(RParen),
        tok!(Comma),
        Token { class: TokenClass::Descriptor("sigma_star") },
        tok!(RSqr),
        tok!(Semicolon),
        tok!(Eos),
    ])
}

#[test]
fn lex_real_input_21() {
    run_lexer_test(r#"export TOKENIZER = Optimize[first_phase @ second_phase @ final_phase];"#, vec![
        tok!(Export),
        Token { class: TokenClass::Descriptor("TOKENIZER") },
        tok!(Equal),
        Token { class: TokenClass::Descriptor("Optimize") },
        tok!(LSqr),
        Token { class: TokenClass::Descriptor("first_phase") },
        tok!(At),
        Token { class: TokenClass::Descriptor("second_phase") },
        tok!(At),
        Token { class: TokenClass::Descriptor("final_phase") },
        tok!(RSqr),
        tok!(Semicolon),
        tok!(Eos),
    ]);
}

#[test]
fn lex_real_comments() {
    run_lexer_test(r#"
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

# Import grammars from byte.grm and numbers.grm into their own named namespaces
# ("as <namespace>"). The way this is written it is assumed that byte.grm and
# numbers.grm exist in the directory in which this file exists, and that you are
# building in this directory.
#
# To compile this grammar, the easiest way is to run
#
# thraxmakedep example.grm
#
# And then run "make". "thraxmakedepend" is a python script that reads in a
# top-level grammar, figures out the dependencies, and writes out a makefile (by
# default named "Makefile") that contains the relevant targets and build
# commands, consisting of calls to "thraxcompiler". For this grammar, the
# Makefile should look as follows:
#
# example.far: example.grm byte.far numbers.far
#	thraxcompiler --input_grammar=$< --output_far=$@
#
# byte.far: byte.grm
#	thraxcompiler --input_grammar=$< --output_far=$@
#
# numbers.far: numbers.grm byte.far
#       thraxcompiler --input_grammar=$< --output_far=$@
#
# clean:
#       rm -f byte.far numbers.far
#
# As indicated, the final target is the FST archive example.far, which will
# contain a single fst named TOKENIZER.fst (see below). After compiling the
# whole suite of grammars, it is safe to run "make clean", which will remove all
# but the top-level FST archive. (Of course if you do that and need the other
# archives later on you will have to rebuild them.)
#
# If one wishes to build the grammar in a different directory from the one where
# one or more of the grammars reside, then one must specify pathnames that are
# either relative to the build directory, or else full pathnames. For example:
#
# import '../byte.grm' as bytelib;
#
# In any case, one must have read and write permissions to the directories since
# thraxcompiler will by default build fars in the same directory as the grammar.
#
# [TODO(rws): Add comment on specifying different directory for output of far.]
#
# To test this grammar one can use thraxrewrite-tester as follows:
#
# $ thraxrewrite-tester --far=example.far --rules=TOKENIZER
# Input string: Well, I can't eat muffins in an agitated manner.
# Output string: Well , I ca n't eat muffins in an agitated manner .
# Input string: Mr. Ernest Worthing, B. 4, The Albany.
# Output string: Mr. Ernest Worthing , B. four , The Albany .
# Input string: Lieutenant 1840,
# Output string: Lieutenant eighteen forty ,
# Input string: Uncle Jack!
# Output string: Uncle Ernest !

# Simple example of a mapping between strings: this transducer does nothing
# except insert a space:

# Use the transducer defined by kSpace in byte.grm to map a sequence of one or
# more spaces to exactly one space:

# This deletes a sequence of zero or more spaces:

# For context-dependent rewrite rules, one must specify the alphabet over which
# the rule is to apply. This should be specified as the transitive closure of
# all characters that one might expect to see in the input.  The simplest way to
# do this in general is to allow it to consist of any sequence of bytes as
# below. This is not necessarily the most efficient way to specify it. If you
# know that your input will be much more restricted, then you can specify a
# smaller alphabet, which in turn will yield gains in compilation efficiency:

# This rule illustrates the difference operator. One can specify the difference
# between any pair of regular expressions that specify *acceptors*. In this case
# we specify any punctuation symbol that is not a period:

# Here are some examples of context-dependent-rewrite rules. The basic format
# for a context-dependent rewrite rule is:
#
# CDRewrite[change, left_context, right_context, sigma_star]
#
# where change is a transducer that specifies a mapping between input and
# output.
#
# In phonological rewrite rule notation this would be:
#
# input -> output / left_context _ right_context
#
# where "change" is a transducer, left_context and right_context acceptors, and
# sigma_star as described above.  This specifies a left-to-right obligatory
# rewrite rule. See the documentation for other options.
#
# In the first rule below the change is to insert a space, the left context
# anything at all (hence null) and the right context the acceptor specified
# above as punct_not_period:

# Similar to the above, except that we insert a space after the punctuation
# symbol:

# The following illustrates composition: we construct the rule separate_punct by
# composing separate_punct1 with separate_punct2:

# This rule illustrates the use of the string delimiter tag "[EOS]". Assuming
# that any sentence internal period marks something like an abbreviation or
# maybe a decimal number, we only want to split off final periods. These may be
# followed by spaces or other puncutation symbols. So the following rule states
# that we insert a space when followed by a period that is itself followed by an
# optional string of spaces or punctuation symbols, followed by the end of the
# string. For the left context, one may specify the beginning of the string as
# "[BOS]".

# The following rule composes two transducers, and optimizes the
# result. Optimize performs various optimizations on the transducer: removing
# epsilon arcs, summing arc weights, determinizing and minimizing. The resulting
# transducers is in general more compact and efficient. Especially in large
# grammars, it is a good idea to optimize at least some of the intermediate
# transducers. This can significantly speed up compilation.

# This illustrates the use of the StringFile functionality. A stringfile is
# simply a list of literal strings:
#
# string1
# string2
# string3
# ...
#
# It is equivalent to the following disjunction:
#
# string1 | string2 | string3 | ...
#
# but for very large lists it is much more efficient.

# We define a "word" as either "anyword", as above or a number, handled by the
# number grammar in numbers.grm, or the (silly) ernest rule. This rule
# illustrates the use of weights. We want to favor a number if it matches the
# input. That is we want "123" to map to "one hundred twenty three", not to
# "123". We can implement this using weights by disfavoring the "anyword"
# analysis. For any non-space sequence, the analyzer will allow both analyses,
# but the "anyword" analysis will always be disfavored. So when the TOKENIZER
# rule (below) is composed with a string, the best (shortest path) analysis will
# be the one with the number analysis, if that's available.  Weights are
# interpreted according to the tropical (+, min) semiring (see
# http://www.openfst.org under "FST Weights"), so a weight of <1.0> as below
# will disfavor "anyword", which has an implicit weight of 0. Negative weights
# are also allowed, so this could have been written:
#
# word = anyword | (number <-1.0>) | ernest;
#
# Note that the grouping parentheses are *required* in this instance:

# A sentence consists of a sequence of words interspersed with spaces. Initial
# and final spaces get deleted, and interword spaces get reduced to exactly one
# space:

# Some sequences involving apostrophes are overzealously tokenized. These rules
# fix that and produces more reasonable tokenizations. Note that the grouping
# parentheses are required when one is construction a disjunction of
# transductions:

# The whole tokenizer is the composition of the three phases. We export this
# rule since we want it available in the final FST archive:

"#, vec![tok!(Eos)]);
}