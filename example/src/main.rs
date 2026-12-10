use ritter::Language;
use std::{fmt::Debug, io::Write};

use codemap::CodeMap;
use codemap_diagnostic::{ColorConfig, Diagnostic, Emitter, Level, SpanLabel, SpanStyle};
use ritter::error::ParseError;

mod arithmetic;
mod optionals;
mod repetitions;
mod words;

fn convert_parse_error_to_diagnostics(file_span: &codemap::Span, error: &ParseError) -> Diagnostic {
    let mut message = format!("syntax error. reason: {:?}", error.reason);
    if !error.lookaheads.is_empty() {
        message += &format!(
            "\nPossible expected inputs: {}",
            error.lookaheads.join(" | ")
        );
    }

    Diagnostic {
        level: Level::Error,
        spans: vec![SpanLabel {
            span: file_span.subspan(
                error.error_position.bytes.start as u64,
                error.error_position.bytes.end as u64,
            ),
            style: SpanStyle::Primary,
            label: None, // TODO
        }],
        code: None,
        message,
    }
}

fn main() {
    env_logger::init();
    let args: Vec<_> = std::env::args().collect();
    let grammar = if args.len() == 1 {
        "Expression"
    } else if args.len() == 2 {
        &args[1]
    } else {
        panic!("Unexpected inputs")
    };
    let stdin = std::io::stdin();

    loop {
        print!("> ");
        std::io::stdout().flush().unwrap();

        let mut input = String::new();
        stdin.read_line(&mut input).unwrap();
        let input = input.trim();
        if input.is_empty() {
            break;
        }

        match grammar {
            "Expression" => process_input::<arithmetic::grammar::Expression>(input),
            "Repetition" => process_input::<repetitions::grammar::Repetitions>(input),
            "Optional" => process_input::<optionals::grammar::OptionalsLanguage>(input),
            "Word" => process_input::<words::grammar::Words>(input),
            _ => {}
        }
    }
}

fn process_input<T: Debug + Language>(input: &str) {
    let result = T::parse(input);
    match T::parse(input).result {
        Some(expr) => println!("{expr:#?}"),
        None => eprintln!("Could not parse"),
    }
    if !result.errors.is_empty() {
        let mut codemap = CodeMap::new();
        let file_span = codemap.add_file("<input>".to_string(), input.to_string());
        let mut diagnostics = vec![];
        for error in result.errors {
            let d = convert_parse_error_to_diagnostics(&file_span.span, &error);
            diagnostics.push(d);
        }
        let mut emitter = Emitter::stderr(ColorConfig::Always, Some(&codemap));
        emitter.emit(&diagnostics);
    }
}

/// Checks that the grammar generated at build time from the source file matches the grammar
/// produced at runtime by the derive macro.
#[cfg(test)]
mod grammar_tests {
    use ritter::Language;

    fn assert_grammars_match<T: Language>(source_file: &str) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join(source_file);
        let file = syn_inline_mod::parse_and_inline_modules(&path);
        let expected = ritter_common::expansion::generate_grammar(file.items)
            .unwrap()
            .expect("grammar should be generated");

        let actual = T::produce_grammar();
        assert_eq!(actual, expected);

        // Test EBNF form here as well.
        let ebnf = actual.to_ebnf();
        insta::assert_snapshot!(source_file, ebnf);
    }

    #[test]
    fn arithmetic() {
        assert_grammars_match::<crate::arithmetic::grammar::Expression>("arithmetic.rs");
    }

    #[test]
    fn optionals() {
        assert_grammars_match::<crate::optionals::grammar::OptionalsLanguage>("optionals.rs");
    }

    #[test]
    fn repetitions() {
        assert_grammars_match::<crate::repetitions::grammar::Repetitions>("repetitions.rs");
    }

    #[test]
    fn words() {
        assert_grammars_match::<crate::words::grammar::Words>("words.rs");
    }
}
