//! Custom serde modules for `bitcoin` crate types whose default JSON shape
//! does not match the textual form required by BIP-139.
//!
//! `ScriptBuf` is not represented here because the `bitcoin` crate already
//! serializes it as a lower-case hex string in JSON.

/// `Option<bitcoin::Network>` serialized using the BIP-139 spec names.
///
/// The bitcoin crate's default serde maps `Network::Testnet` to `"testnet"`,
/// but BIP-139 mandates `"testnet3"` for that network. This adapter remaps
/// that one variant in both directions; the others are identical.
pub mod network_opt {
    use bitcoin::Network;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    fn name(n: Network) -> &'static str {
        match n {
            Network::Bitcoin => "bitcoin",
            Network::Testnet => "testnet3",
            Network::Testnet4 => "testnet4",
            Network::Signet => "signet",
            Network::Regtest => "regtest",
        }
    }

    fn from_name(s: &str) -> Option<Network> {
        Some(match s {
            "bitcoin" => Network::Bitcoin,
            "testnet3" => Network::Testnet,
            "testnet4" => Network::Testnet4,
            "signet" => Network::Signet,
            "regtest" => Network::Regtest,
            _ => return None,
        })
    }

    pub fn serialize<S: Serializer>(
        n: &Option<Network>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        match n {
            Some(n) => name(*n).serialize(s),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Network>, D::Error> {
        let opt: Option<String> = Option::deserialize(d)?;
        opt.map(|s| {
            from_name(&s).ok_or_else(|| {
                serde::de::Error::custom(format!("unknown network: {s}"))
            })
        })
        .transpose()
    }
}

/// `Option<bitcoin::OutPoint>` serialized as `"<txid>:<vout>"`. The bitcoin
/// crate's default derive serializes `OutPoint` as a JSON object, which is
/// not what BIP-139 specifies.
pub mod outpoint_str_opt {
    use bitcoin::OutPoint;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::str::FromStr;

    pub fn serialize<S: Serializer>(
        op: &Option<OutPoint>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        match op {
            Some(o) => o.to_string().serialize(s),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<OutPoint>, D::Error> {
        let opt: Option<String> = Option::deserialize(d)?;
        opt.map(|s| OutPoint::from_str(&s).map_err(serde::de::Error::custom))
            .transpose()
    }
}

/// `Option<bitcoin::Transaction>` serialized as a lower-case hex string of the
/// raw consensus encoding (including witness data).
pub mod tx_hex_opt {
    use bitcoin::Transaction;
    use bitcoin::consensus::encode;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(
        tx: &Option<Transaction>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        match tx {
            Some(t) => encode::serialize_hex(t).serialize(s),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Transaction>, D::Error> {
        let opt: Option<String> = Option::deserialize(d)?;
        opt.map(|s| {
            encode::deserialize_hex::<Transaction>(&s)
                .map_err(serde::de::Error::custom)
        })
        .transpose()
    }
}

/// `Option<Vec<bitcoin::Psbt>>` serialized as an array of base64 strings,
/// matching the canonical PSBT wire format.
pub mod psbt_vec_opt {
    use bitcoin::Psbt;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::str::FromStr;

    pub fn serialize<S: Serializer>(
        psbts: &Option<Vec<Psbt>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        match psbts {
            Some(v) => {
                let strs: Vec<String> = v.iter().map(|p| p.to_string()).collect();
                strs.serialize(s)
            }
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Vec<Psbt>>, D::Error> {
        let opt: Option<Vec<String>> = Option::deserialize(d)?;
        match opt {
            Some(strs) => strs
                .iter()
                .map(|s| Psbt::from_str(s).map_err(serde::de::Error::custom))
                .collect::<Result<Vec<_>, _>>()
                .map(Some),
            None => Ok(None),
        }
    }
}
