use bitcoin::Psbt;
use miniscript::{Descriptor, DescriptorPublicKey};
use serde::{Deserialize, Serialize};

use crate::bip329::Bip329Label;
use crate::key::Keys;
use crate::silent_payment::{Bip352Labels, SilentPaymentOutput};
use crate::transaction::Transaction;

/// Either a textual output descriptor parsed via the `miniscript` crate, or
/// an arbitrary JSON value for descriptor forms outside BIP-380/389 (e.g. a
/// BIP-388 wallet policy object, or a BIP-392 silent-payment descriptor).
///
/// When serializing back to JSON, the [`Output`](Self::Output) variant emits
/// `miniscript`'s canonical descriptor form, which always carries a `#xxxxxxxx`
/// checksum even if the input string lacked one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AccountDescriptor {
    /// A parsed BIP-380 / BIP-389 output script descriptor. Boxed because
    /// `miniscript`'s descriptor tree is much larger than `serde_json::Value`.
    Output(Box<Descriptor<DescriptorPublicKey>>),
    /// Any JSON value not parseable as a descriptor.
    Other(serde_json::Value),
}

impl AccountDescriptor {
    /// View as a parsed `miniscript` descriptor, if it is one.
    pub fn as_descriptor(&self) -> Option<&Descriptor<DescriptorPublicKey>> {
        match self {
            Self::Output(d) => Some(d),
            Self::Other(_) => None,
        }
    }

    /// View as a raw JSON value, if it is not a parsed descriptor.
    pub fn as_value(&self) -> Option<&serde_json::Value> {
        match self {
            Self::Output(_) => None,
            Self::Other(v) => Some(v),
        }
    }
}

impl From<Descriptor<DescriptorPublicKey>> for AccountDescriptor {
    fn from(d: Descriptor<DescriptorPublicKey>) -> Self {
        Self::Output(Box::new(d))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    #[serde(skip_serializing_if = "Option::is_none", alias = "alias")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub descriptor: Option<AccountDescriptor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_descriptor: Option<AccountDescriptor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub descriptor_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_descriptor_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receive_index: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_index: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range_start: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range_end: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_range_start: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_range_end: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iso_8601_datetime: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bip352_labels: Option<Bip352Labels>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keys: Option<Keys>,
    #[serde(skip_serializing_if = "Option::is_none", alias = "labels")]
    pub bip329_labels: Option<Vec<Bip329Label>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<Vec<Transaction>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bip352_outputs: Option<Vec<SilentPaymentOutput>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::serde_helpers::psbt_vec_opt"
    )]
    pub bip174_psbts: Option<Vec<Psbt>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::serde_helpers::psbt_vec_opt"
    )]
    pub bip370_psbts: Option<Vec<Psbt>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::serde_helpers::psbt_vec_opt"
    )]
    pub psbts: Option<Vec<Psbt>>,
    /// BIP-39 mnemonic. MUST only be present on test networks. Enforced by
    /// [`crate::WalletBackup::validate`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bip39_mnemonic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proprietary: Option<serde_json::Value>,
}
