use serde::{Deserialize, Serialize};

/// A single BIP-329 label entry. The shape of `label_ref` and the presence of
/// `spendable` / `origin` depend on `label_type`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bip329Label {
    #[serde(rename = "type")]
    pub label_type: Bip329LabelType,
    #[serde(rename = "ref")]
    pub label_ref: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Only meaningful for `xpub` entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// Only meaningful for `output` entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spendable: Option<bool>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bip329LabelType {
    #[default]
    Tx,
    Addr,
    Pubkey,
    Input,
    Output,
    Xpub,
}
