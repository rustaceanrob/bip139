//! CLI for encoding and decoding BIP-139 wallet backups.
//!
//! Invoke via `cargo run --example bip139 -- <subcommand>`.

use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

use anyhow::{Context, Result};
use bip139::{Account, AccountDescriptor, Network, WalletBackup, network_name};
use clap::{Parser, Subcommand};
use miniscript::{Descriptor, DescriptorPublicKey};

#[derive(Parser)]
#[command(name = "bip139", version, about = "BIP-139 Wallet Metadata Backup tool")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Parse a backup JSON and re-emit it in canonical form.
    Decode {
        /// Path to the backup JSON. Reads stdin when omitted.
        path: Option<PathBuf>,
        /// Emit compact rather than pretty JSON.
        #[arg(long)]
        compact: bool,
    },
    /// Run the BIP-139 validate() rules. Exits non-zero on failure.
    Validate {
        path: Option<PathBuf>,
    },
    /// Print a human-readable summary of a backup.
    Inspect {
        path: Option<PathBuf>,
    },
    /// Construct a minimal backup from CLI flags and emit it as JSON.
    Encode {
        /// Wallet name.
        #[arg(long)]
        name: Option<String>,
        /// Wallet description.
        #[arg(long)]
        description: Option<String>,
        /// Network identifier.
        #[arg(long, value_parser = parse_network)]
        network: Option<Network>,
        /// Output descriptor for the single account.
        #[arg(long)]
        descriptor: Option<String>,
        /// Change descriptor for the single account.
        #[arg(long)]
        change_descriptor: Option<String>,
        /// Account name.
        #[arg(long)]
        account_name: Option<String>,
        /// Account type; defaults to `bip_380` when a descriptor is supplied.
        #[arg(long)]
        account_type: Option<String>,
        /// Emit compact rather than pretty JSON.
        #[arg(long)]
        compact: bool,
    },
}

fn parse_network(s: &str) -> Result<Network, String> {
    Ok(match s {
        "bitcoin" => Network::Bitcoin,
        "testnet3" => Network::Testnet,
        "testnet4" => Network::Testnet4,
        "signet" => Network::Signet,
        "regtest" => Network::Regtest,
        _ => {
            return Err(format!(
                "expected one of bitcoin, testnet3, testnet4, signet, regtest; got {s}"
            ));
        }
    })
}

fn read_input(path: Option<PathBuf>) -> Result<String> {
    match path {
        Some(p) => {
            fs::read_to_string(&p).with_context(|| format!("reading {}", p.display()))
        }
        None => {
            let mut s = String::new();
            io::stdin()
                .read_to_string(&mut s)
                .context("reading stdin")?;
            Ok(s)
        }
    }
}

fn emit_json(backup: &WalletBackup, compact: bool) -> Result<()> {
    let s = if compact {
        backup.to_json()?
    } else {
        backup.to_json_pretty()?
    };
    let mut out = io::stdout().lock();
    out.write_all(s.as_bytes())?;
    out.write_all(b"\n")?;
    Ok(())
}

fn parse_descriptor(s: &str) -> Result<AccountDescriptor> {
    let d: Descriptor<DescriptorPublicKey> =
        s.parse().context("parsing descriptor")?;
    Ok(d.into())
}

fn cmd_decode(path: Option<PathBuf>, compact: bool) -> Result<()> {
    let json = read_input(path)?;
    let backup = WalletBackup::from_json(&json).context("parsing backup JSON")?;
    emit_json(&backup, compact)
}

fn cmd_validate(path: Option<PathBuf>) -> Result<()> {
    let json = read_input(path)?;
    let backup = WalletBackup::from_json(&json).context("parsing backup JSON")?;
    backup.validate().context("validating backup")?;
    eprintln!("ok");
    Ok(())
}

fn cmd_inspect(path: Option<PathBuf>) -> Result<()> {
    let json = read_input(path)?;
    let backup = WalletBackup::from_json(&json).context("parsing backup JSON")?;
    print_summary(&backup)
}

fn print_summary(backup: &WalletBackup) -> Result<()> {
    let out = io::stdout();
    let mut out = out.lock();

    fn row<W: Write>(w: &mut W, label: &str, value: &str) -> io::Result<()> {
        writeln!(w, "{label:<18}{value}")
    }

    if let Some(n) = backup.name.as_deref() {
        row(&mut out, "Name:", n)?;
    }
    if let Some(d) = backup.description.as_deref() {
        row(&mut out, "Description:", d)?;
    }
    if let Some(v) = backup.version {
        row(&mut out, "Version:", &v.to_string())?;
    }
    if let Some(b) = backup.bip {
        row(&mut out, "BIP:", &b.to_string())?;
    }
    if let Some(n) = backup.network {
        row(&mut out, "Network:", network_name(n))?;
    }
    if let Some(h) = backup.last_height {
        row(&mut out, "Last height:", &h.to_string())?;
    }
    row(&mut out, "Accounts:", &backup.accounts.len().to_string())?;

    for (i, account) in backup.accounts.iter().enumerate() {
        writeln!(out)?;
        writeln!(
            out,
            "[{i}] {}",
            account.name.as_deref().unwrap_or("<unnamed>")
        )?;
        if let Some(d) = account.description.as_deref() {
            row(&mut out, "  Description:", d)?;
        }
        if let Some(t) = account.account_type.as_deref() {
            row(&mut out, "  Type:", t)?;
        }
        if let Some(t) = account.output_type.as_deref() {
            row(&mut out, "  Output type:", t)?;
        }
        if let Some(d) = &account.descriptor {
            row(&mut out, "  Descriptor:", &describe_descriptor(d))?;
        }
        if let Some(d) = &account.change_descriptor {
            row(&mut out, "  Change desc:", &describe_descriptor(d))?;
        }
        if let Some(i) = account.receive_index {
            row(&mut out, "  Receive idx:", &i.to_string())?;
        }
        if let Some(i) = account.change_index {
            row(&mut out, "  Change idx:", &i.to_string())?;
        }
        if let Some(keys) = &account.keys {
            row(&mut out, "  Keys:", &keys.len().to_string())?;
        }
        if let Some(txs) = &account.transactions {
            row(&mut out, "  Transactions:", &txs.len().to_string())?;
        }
        if let Some(p) = &account.bip174_psbts {
            row(&mut out, "  BIP-174 PSBTs:", &p.len().to_string())?;
        }
        if let Some(p) = &account.bip370_psbts {
            row(&mut out, "  BIP-370 PSBTs:", &p.len().to_string())?;
        }
        if let Some(p) = &account.psbts {
            row(&mut out, "  PSBTs:", &p.len().to_string())?;
        }
        if account.bip39_mnemonic.is_some() {
            row(&mut out, "  BIP-39:", "<present>")?;
        }
    }
    Ok(())
}

fn describe_descriptor(d: &AccountDescriptor) -> String {
    match d {
        AccountDescriptor::Output(d) => d.to_string(),
        AccountDescriptor::Other(v) => v.to_string(),
    }
}

#[allow(clippy::too_many_arguments)]
fn cmd_encode(
    name: Option<String>,
    description: Option<String>,
    network: Option<Network>,
    descriptor: Option<String>,
    change_descriptor: Option<String>,
    account_name: Option<String>,
    account_type: Option<String>,
    compact: bool,
) -> Result<()> {
    let desc = descriptor.as_deref().map(parse_descriptor).transpose()?;
    let change_desc = change_descriptor
        .as_deref()
        .map(parse_descriptor)
        .transpose()?;
    let account_type = account_type.or_else(|| {
        (desc.is_some() || change_desc.is_some()).then(|| "bip_380".into())
    });

    let account = Account {
        name: account_name,
        account_type,
        descriptor: desc,
        change_descriptor: change_desc,
        ..Account::default()
    };

    let backup = WalletBackup {
        version: Some(bip139::VERSION),
        bip: Some(bip139::BIP_NUMBER),
        name,
        description,
        accounts: vec![account],
        network,
        last_height: None,
        proprietary: None,
    };

    backup
        .validate()
        .context("validating constructed backup")?;
    emit_json(&backup, compact)
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Decode { path, compact } => cmd_decode(path, compact),
        Command::Validate { path } => cmd_validate(path),
        Command::Inspect { path } => cmd_inspect(path),
        Command::Encode {
            name,
            description,
            network,
            descriptor,
            change_descriptor,
            account_name,
            account_type,
            compact,
        } => cmd_encode(
            name,
            description,
            network,
            descriptor,
            change_descriptor,
            account_name,
            account_type,
            compact,
        ),
    }
}
