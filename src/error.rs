use std::fmt;

#[derive(Debug)]
pub enum Error {
    NoAccounts,
    MnemonicOnMainnet,
    Json(serde_json::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAccounts => {
                write!(f, "wallet backup must contain at least one account")
            }
            Self::MnemonicOnMainnet => write!(
                f,
                "bip39_mnemonic MUST NOT be stored on mainnet (bitcoin) backups"
            ),
            Self::Json(e) => write!(f, "json error: {e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(e) => Some(e),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}
