//! Reference implementation of [BIP-139] — *Wallet Metadata Backup Format*.
//!
//! [BIP-139]: https://github.com/pythcoiner/bips/blob/master/bip-0139.md
//!
//! Types from `bitcoin` and `miniscript` are reused throughout: `Network`,
//! `Txid`, `Wtxid`, `BlockHash`, `Transaction`, `Psbt`, `OutPoint`, `ScriptBuf`,
//! `Amount`, `bip32::{Fingerprint, DerivationPath}` and
//! `miniscript::Descriptor<DescriptorPublicKey>`.
//!
//! # Example
//! ```
//! use std::str::FromStr;
//! use bip139::{Account, AccountDescriptor, WalletBackup};
//! use bitcoin::Network;
//! use miniscript::{Descriptor, DescriptorPublicKey};
//!
//! let desc: Descriptor<DescriptorPublicKey> = "wpkh([abcd1234/84h/0h/0h]\
//!     xpub6CUGRUonZSQ4TWtTMmzXdrXDtypWKiKrhko4egpiMZbpiaQL2jkwSB1icqYh2c\
//!     fDfVxdx4df189oLKnC5fSwqPfgyP3hooxujYzAu3fDVmz/0/*)"
//!     .parse()
//!     .unwrap();
//!
//! let backup = WalletBackup {
//!     version: Some(bip139::VERSION),
//!     bip: Some(bip139::BIP_NUMBER),
//!     name: Some("My wallet".into()),
//!     accounts: vec![Account {
//!         name: Some("Hot".into()),
//!         account_type: Some("bip_380".into()),
//!         descriptor: Some(desc.into()),
//!         ..Account::default()
//!     }],
//!     network: Some(Network::Signet),
//!     ..WalletBackup::default()
//! };
//! backup.validate().unwrap();
//! let json = backup.to_json_pretty().unwrap();
//! let parsed = WalletBackup::from_json(&json).unwrap();
//! assert_eq!(backup, parsed);
//! ```

pub mod account;
pub mod bip329;
pub mod error;
pub mod key;
pub mod serde_helpers;
pub mod silent_payment;
pub mod transaction;

pub use account::{Account, AccountDescriptor};
pub use bip329::{Bip329Label, Bip329LabelType};
pub use error::Error;
pub use key::{Key, KeyRole, KeyStatus, KeyType, Keys};
pub use silent_payment::{Bip352Labels, SilentPaymentOutput, SpendStatus};
pub use transaction::Transaction;

/// Re-export of `bitcoin::Network`. BIP-139's network identifiers map onto
/// the variants of this enum 1:1, with `Network::Testnet` serializing as
/// `"testnet3"`.
pub use bitcoin::Network;

use serde::{Deserialize, Serialize};

/// Current backup format version defined by BIP-139.
pub const VERSION: u32 = 1;
/// BIP number (139).
pub const BIP_NUMBER: u32 = 139;

/// Returns the BIP-139 spec name for a `bitcoin::Network` (i.e. `"testnet3"`
/// for `Network::Testnet`, where `bitcoin::Network::to_string()` would yield
/// `"testnet"`).
pub fn network_name(n: Network) -> &'static str {
    match n {
        Network::Bitcoin => "bitcoin",
        Network::Testnet => "testnet3",
        Network::Testnet4 => "testnet4",
        Network::Signet => "signet",
        Network::Regtest => "regtest",
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalletBackup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bip: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none", alias = "alias")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub accounts: Vec<Account>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::serde_helpers::network_opt"
    )]
    pub network: Option<Network>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proprietary: Option<serde_json::Value>,
}

impl WalletBackup {
    /// Parse a UTF-8 JSON document into a [`WalletBackup`].
    pub fn from_json(s: &str) -> Result<Self, Error> {
        Ok(serde_json::from_str(s)?)
    }

    /// Serialize this backup to a compact JSON string.
    pub fn to_json(&self) -> Result<String, Error> {
        Ok(serde_json::to_string(self)?)
    }

    /// Serialize this backup to a pretty-printed JSON string.
    pub fn to_json_pretty(&self) -> Result<String, Error> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Enforce the two MUST-rules from BIP-139:
    ///
    /// * the `accounts` array must contain at least one entry;
    /// * `bip39_mnemonic` must not appear on a mainnet (`bitcoin`) backup.
    ///
    /// Mnemonics on a backup whose `network` is unset are *not* rejected —
    /// the implementation cannot prove that the operator intended mainnet.
    pub fn validate(&self) -> Result<(), Error> {
        if self.accounts.is_empty() {
            return Err(Error::NoAccounts);
        }
        if matches!(self.network, Some(Network::Bitcoin)) {
            for account in &self.accounts {
                if account.bip39_mnemonic.is_some() {
                    return Err(Error::MnemonicOnMainnet);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bip329::{Bip329Label, Bip329LabelType};
    use crate::key::{Key, KeyRole, KeyStatus, KeyType};
    use crate::silent_payment::{Bip352Labels, SilentPaymentOutput, SpendStatus};
    use bitcoin::OutPoint;
    use bitcoin::bip32::{DerivationPath, Fingerprint};
    use miniscript::{Descriptor, DescriptorPublicKey};
    use std::str::FromStr;

    const DESCRIPTOR: &str = "wpkh([abcd1234/84h/0h/0h]\
        xpub6CUGRUonZSQ4TWtTMmzXdrXDtypWKiKrhko4egpiMZbpiaQL2jkwSB1icqYh2c\
        fDfVxdx4df189oLKnC5fSwqPfgyP3hooxujYzAu3fDVmz/0/*)";

    fn sample_backup() -> WalletBackup {
        let fp = Fingerprint::from_str("abcd1234").unwrap();
        let desc: Descriptor<DescriptorPublicKey> = DESCRIPTOR.parse().unwrap();

        let mut keys = Keys::new();
        keys.insert(
            fp,
            Key {
                key: Some(fp),
                alias: Some("Master".into()),
                role: Some(KeyRole::Main),
                key_type: Some(KeyType::Internal),
                key_status: Some(KeyStatus::Active),
                bip85_derivation_path: Some(
                    DerivationPath::from_str("m/83696968'/39'/0'/12'/0'").unwrap(),
                ),
            },
        );

        WalletBackup {
            version: Some(VERSION),
            bip: Some(BIP_NUMBER),
            name: Some("My wallet".into()),
            description: Some("Example wallet".into()),
            accounts: vec![Account {
                name: Some("Hot".into()),
                description: Some("Daily spending".into()),
                active: Some(true),
                account_type: Some("bip_380".into()),
                output_type: Some("bech32".into()),
                descriptor: Some(desc.into()),
                change_descriptor: None,
                descriptor_id: Some("d1d1d1d1".into()),
                change_descriptor_id: None,
                receive_index: Some(5),
                change_index: Some(2),
                range_start: Some(0),
                range_end: Some(99),
                change_range_start: None,
                change_range_end: None,
                timestamp: Some(1_700_000_000),
                iso_8601_datetime: Some("2023-11-14T22:13:20Z".into()),
                block_height: Some(815_000),
                last_height: Some(820_000),
                bip352_labels: Some(Bip352Labels::List(vec![0, 1, 2])),
                keys: Some(keys),
                bip329_labels: Some(vec![Bip329Label {
                    label_type: Bip329LabelType::Output,
                    label_ref:
                        "f546156d9044844e02b181026a1a407abfca62e7ea1159f87bbeaa77b4286c74:1"
                            .into(),
                    label: Some("Coinjoin".into()),
                    spendable: Some(true),
                    origin: None,
                }]),
                transactions: Some(vec![Transaction {
                    txid: Some(
                        bitcoin::Txid::from_str(
                            "0e3e2357e806b6cdb1f70b54c3a3a17b6714ee1f0e68bebb44a74b1efd512098",
                        )
                        .unwrap(),
                    ),
                    blockheight: Some(170),
                    abandoned: Some(false),
                    ..Transaction::default()
                }]),
                bip352_outputs: Some(vec![SilentPaymentOutput {
                    outpoint: Some(
                        OutPoint::from_str(
                            "f546156d9044844e02b181026a1a407abfca62e7ea1159f87bbeaa77b4286c74:1",
                        )
                        .unwrap(),
                    ),
                    block_height: Some(815_001),
                    tweak: Some("0102030405".into()),
                    amount: Some(bitcoin::Amount::from_sat(100_000)),
                    script: Some(bitcoin::ScriptBuf::from_hex("0014deadbeef").unwrap()),
                    label: None,
                    spend_status: Some(SpendStatus::Unspent),
                }]),
                bip174_psbts: None,
                bip370_psbts: None,
                psbts: None,
                bip39_mnemonic: None,
                proprietary: Some(serde_json::json!({"vendor": "demo"})),
            }],
            network: Some(Network::Signet),
            last_height: Some(820_000),
            proprietary: None,
        }
    }

    #[test]
    fn roundtrip_full_backup() {
        let backup = sample_backup();
        backup.validate().unwrap();

        let json = backup.to_json_pretty().unwrap();
        let parsed = WalletBackup::from_json(&json).unwrap();

        assert_eq!(backup, parsed);
    }

    #[test]
    fn testnet3_is_serialized_with_spec_name() {
        let backup = WalletBackup {
            accounts: vec![Account::default()],
            network: Some(Network::Testnet),
            ..WalletBackup::default()
        };
        let json = backup.to_json().unwrap();
        assert!(json.contains("\"network\":\"testnet3\""));
        let parsed = WalletBackup::from_json(&json).unwrap();
        assert_eq!(parsed.network, Some(Network::Testnet));
    }

    #[test]
    fn unknown_network_string_rejected() {
        let json = r#"{"accounts":[{}],"network":"testnet"}"#;
        assert!(WalletBackup::from_json(json).is_err());
    }

    #[test]
    fn keys_are_indexed_by_fingerprint_in_json() {
        let backup = sample_backup();
        let value: serde_json::Value =
            serde_json::from_str(&backup.to_json().unwrap()).unwrap();
        let map_keys: Vec<&str> = value["accounts"][0]["keys"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(map_keys, vec!["abcd1234"]);
    }

    #[test]
    fn amount_serialized_as_sats() {
        let backup = sample_backup();
        let value: serde_json::Value =
            serde_json::from_str(&backup.to_json().unwrap()).unwrap();
        assert_eq!(
            value["accounts"][0]["bip352_outputs"][0]["amount"]
                .as_u64()
                .unwrap(),
            100_000
        );
    }

    #[test]
    fn descriptor_is_parsed_via_miniscript() {
        let backup = sample_backup();
        let desc = backup.accounts[0]
            .descriptor
            .as_ref()
            .and_then(AccountDescriptor::as_descriptor)
            .unwrap();
        assert!(desc.to_string().contains('#'));
    }

    #[test]
    fn descriptor_object_form_falls_through_to_other() {
        let json = serde_json::json!({
            "accounts": [{
                "type": "bip_388",
                "descriptor": {
                    "template": "wsh(...)",
                    "keys_info": ["[abcd1234/48'/0'/0'/2']xpub6..."]
                }
            }]
        });
        let backup = WalletBackup::from_json(&json.to_string()).unwrap();
        let descriptor = backup.accounts[0].descriptor.as_ref().unwrap();
        assert!(descriptor.as_descriptor().is_none());
        assert!(descriptor.as_value().is_some());
    }

    #[test]
    fn validate_rejects_empty_accounts() {
        let backup = WalletBackup::default();
        assert!(matches!(backup.validate(), Err(Error::NoAccounts)));
    }

    #[test]
    fn validate_rejects_mainnet_mnemonic() {
        let backup = WalletBackup {
            accounts: vec![Account {
                bip39_mnemonic: Some(
                    "abandon abandon abandon abandon abandon abandon \
                     abandon abandon abandon abandon abandon about"
                        .into(),
                ),
                ..Account::default()
            }],
            network: Some(Network::Bitcoin),
            ..WalletBackup::default()
        };
        assert!(matches!(backup.validate(), Err(Error::MnemonicOnMainnet)));
    }

    #[test]
    fn validate_allows_testnet_mnemonic() {
        let backup = WalletBackup {
            accounts: vec![Account {
                bip39_mnemonic: Some(
                    "abandon abandon abandon abandon abandon abandon \
                     abandon abandon abandon abandon abandon about"
                        .into(),
                ),
                ..Account::default()
            }],
            network: Some(Network::Signet),
            ..WalletBackup::default()
        };
        assert!(backup.validate().is_ok());
    }

    #[test]
    fn aliases_are_honored() {
        let json = serde_json::json!({
            "alias": "Wallet",
            "accounts": [{
                "alias": "Cold",
                "labels": [
                    {"type": "tx", "ref": "deadbeef", "label": "Coffee"}
                ]
            }]
        });
        let backup: WalletBackup = serde_json::from_value(json).unwrap();
        assert_eq!(backup.name.as_deref(), Some("Wallet"));
        let account = &backup.accounts[0];
        assert_eq!(account.name.as_deref(), Some("Cold"));
        assert_eq!(account.bip329_labels.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn minimal_backup_roundtrips() {
        let backup = WalletBackup {
            accounts: vec![Account::default()],
            ..WalletBackup::default()
        };
        let json = backup.to_json().unwrap();
        assert_eq!(json, "{\"accounts\":[{}]}");
        let parsed = WalletBackup::from_json(&json).unwrap();
        assert_eq!(backup, parsed);
    }

    #[test]
    fn bip352_range_string_form_parses() {
        let json =
            serde_json::json!({ "accounts": [{ "bip352_labels": "0-10" }] });
        let backup: WalletBackup = serde_json::from_value(json).unwrap();
        assert_eq!(
            backup.accounts[0].bip352_labels,
            Some(Bip352Labels::Range("0-10".into()))
        );
    }
}
