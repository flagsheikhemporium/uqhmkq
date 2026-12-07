// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Minimal prelude for `risk-rs`, re-exporting core, portfolio, and analytics
//! types enabled by active crate features.

pub use risk_core::prelude::*;

#[cfg(feature = "decimal")]
pub use risk_portfolio::prelude::*;

#[cfg(feature = "analytics")]
pub use risk_analytics::prelude::*;
