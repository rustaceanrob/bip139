use bitcoin::{Amount, OutPoint, ScriptBuf};
use serde::{Deserialize, Serialize};

/// BIP-352 labels for an account: either an explicit list of integers or a
/// `"start-end"` range string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Bip352Labels {
    List(Vec<u32>),
    Range(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SilentPaymentOutput {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::serde_helpers::outpoint_str_opt"
    )]
    pub outpoint: Option<OutPoint>,
    /// `Some(h)` if confirmed at height `h`; `None` if unconfirmed at backup
    /// time (encoded as JSON `null`) or absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tweak: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "bitcoin::amount::serde::as_sat::opt"
    )]
    pub amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<ScriptBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spend_status: Option<SpendStatus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpendStatus {
    Unconfirmed,
    Replaced,
    Unspent,
    Spent,
}
