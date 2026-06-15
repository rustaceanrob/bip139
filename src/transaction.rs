use bitcoin::{BlockHash, Transaction as RawTransaction, Txid, Wtxid};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub txid: Option<Txid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wtxid: Option<Wtxid>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::serde_helpers::tx_hex_opt"
    )]
    pub hex: Option<RawTransaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_received: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blockhash: Option<BlockHash>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blockheight: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blockindex: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abandoned: Option<bool>,
}
