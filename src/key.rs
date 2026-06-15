use bitcoin::bip32::{DerivationPath, Fingerprint};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Map of BIP32 key fingerprints to descriptor-key metadata.
///
/// The key type is [`bitcoin::bip32::Fingerprint`], which serializes as a
/// lower-case 8-character hex string in JSON. This is unrelated to
/// [`miniscript::descriptor::KeyMap`] (a signer key map).
pub type Keys = BTreeMap<Fingerprint, Key>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Key {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<Fingerprint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<KeyRole>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_type: Option<KeyType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_status: Option<KeyStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bip85_derivation_path: Option<DerivationPath>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyRole {
    Main,
    Recovery,
    Inheritance,
    Cosigning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyType {
    Internal,
    External,
    ThirdParty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyStatus {
    Active,
    Inactive,
    Revoked,
}
