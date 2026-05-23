//! Kannada text analysis plugin for INFINI Pizza.
//!
//! Provides a dedicated `"kannada"` analyzer with:
//!
//! ```text
//! StandardTokenizer → IndicNormalization → KannadaNormalization → Lowercase
//!     → DecimalDigit → Stop → KannadaStem
//! ```
//!
//! ## Components
//!
//! - **KannadaNormalizationFilter** — Kannada-specific normalizations:
//!   - Kannada digit normalization (೦-೯ → 0-9)
//!   - Zero-width character removal
//! - **KannadaStopFilter** — 90+ Kannada stop words with O(1) lookup
//! - Reuses `IndicNormalizationFilter`, `KannadaStemTokenFilter` from `analysis-core`

#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

mod normalize;
mod register;
mod stop;

pub use normalize::KannadaNormalizationFilter;
pub use register::register_all;
pub use stop::KannadaStopFilter;
