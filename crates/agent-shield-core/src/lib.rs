//! Agent-Shield core: capability graph interlock.
//!
//! Architected by Luke Roach (BDNRG).

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

// Sprint 1: graph extractor, freeze, sticky taint, signature verification, CETT minting.
