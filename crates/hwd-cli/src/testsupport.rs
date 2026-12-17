// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Shared test fixtures, so cmd and app tests don't each keep their own copy.

#[path = "../tests/common/mod.rs"]
mod common;

pub(crate) use common::{
    METAMASK_FORMAT, TEST_PASSWORD, TEST_PHRASE, UNLOCKABLE_VAULT, record, write_leveldb,
};

/// A MetaMask KeyringController vault with zero-filled ciphertext: it parses
/// and describes, but no password unlocks it.
pub(crate) const METAMASK_VAULT: &str = r#"{"data":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=","iv":"AAAAAAAAAAAAAAAAAAAAAA==","salt":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=","keyMetadata":{"algorithm":"PBKDF2","params":{"iterations":600000}}}"#;
