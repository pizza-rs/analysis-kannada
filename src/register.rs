//! Registration of Kannada analysis components into the analysis factory.

use alloc::boxed::Box;
use alloc::vec;
use pizza_engine::analysis::AnalysisFactory;
use pizza_engine::analysis::Analyzer;
use pizza_engine::analysis::LowercaseTokenFilter;
use pizza_engine::analysis::StandardTokenizer;
use pizza_engine::analysis::TokenFilter;

use pizza_analysis_core::DecimalDigitTokenFilter;
use pizza_analysis_core::IndicNormalizationTokenFilter;
use pizza_analysis_core::KannadaStemTokenFilter;

use crate::normalize::KannadaNormalizationFilter;
use crate::stop::KannadaStopFilter;

/// Register all Kannada analysis components.
///
/// Registers:
/// - `"kannada"` analyzer (NEW: indic_norm → kannada_norm → lowercase → decimal_digit → stop → stem)
/// - `"kannada_normalization"` token filter
/// - `"kannada_stop"` token filter
pub fn register_all(factory: &mut AnalysisFactory) {
    factory.register_token_filter(
        "kannada_normalization",
        Box::new(KannadaNormalizationFilter::new()),
    );
    factory.register_token_filter("kannada_stop", Box::new(KannadaStopFilter::new()));

    let filters: Vec<Box<dyn TokenFilter>> = vec![
        Box::new(IndicNormalizationTokenFilter::new()),
        Box::new(KannadaNormalizationFilter::new()),
        Box::new(LowercaseTokenFilter::new()),
        Box::new(DecimalDigitTokenFilter::new()),
        Box::new(KannadaStopFilter::new()),
        Box::new(KannadaStemTokenFilter::new()),
    ];

    factory.register_analyzer(
        "kannada",
        Analyzer::new(vec![], Box::new(StandardTokenizer::new()), filters),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_all_no_panic() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
    }

    #[test]
    fn test_filters_registered() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        assert!(factory.get_token_filter("kannada_normalization").is_some());
        assert!(factory.get_token_filter("kannada_stop").is_some());
    }

    #[test]
    fn test_analyzer_registered() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        assert!(factory.get_analyzer("kannada").is_some());
    }

    #[test]
    fn test_end_to_end() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        let analyzer = factory.get_analyzer("kannada").unwrap();
        let mut text = String::from("ಮತ್ತು ಕನ್ನಡ ಭಾಷೆ");
        let tokens = analyzer.analyze_and_return_tokens(&mut text);
        let terms: Vec<&str> = tokens.iter().map(|t| t.term.as_ref()).collect();
        assert!(!terms.contains(&"ಮತ್ತು"));
        assert!(!terms.is_empty());
    }
}
