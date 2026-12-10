#[allow(dead_code)]
pub mod grammar {
    use ritter::Language;
    use ritter::Rule;
    use ritter::Spanned;

    #[derive(Debug, Rule, Language)]
    pub struct OptionalsLanguage {
        v: Option<Number>,
        #[leaf("_")]
        _s: (),
        t: Spanned<Option<Number>>,
        #[leaf(".")]
        _d: Option<()>,
    }

    #[derive(Debug, Rule)]
    pub struct Number {
        #[leaf(re(r"\d+"))]
        v: i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ritter::Language;

    #[test]
    fn optional_grammar() {
        insta::assert_debug_snapshot!(grammar::OptionalsLanguage::parse("_"));
        insta::assert_debug_snapshot!(grammar::OptionalsLanguage::parse("_."));
        insta::assert_debug_snapshot!(grammar::OptionalsLanguage::parse("1_"));
        insta::assert_debug_snapshot!(grammar::OptionalsLanguage::parse("1_."));
        insta::assert_debug_snapshot!(grammar::OptionalsLanguage::parse("1_2"));
        insta::assert_debug_snapshot!(grammar::OptionalsLanguage::parse("1_2."));
        insta::assert_debug_snapshot!(grammar::OptionalsLanguage::parse("_2"));
        insta::assert_debug_snapshot!(grammar::OptionalsLanguage::parse("_2."));
    }
}
