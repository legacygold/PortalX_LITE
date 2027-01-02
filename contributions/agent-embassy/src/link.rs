//! Linking a passkey smart account to classic limit orders.
//!
//! Why a link is needed, in plain protocol terms:
//! - A passkey signs with secp256r1. A classic account (G...) only checks
//!   Ed25519 signatures, pre-authorized transaction hashes, and hash(x)
//!   signers. A passkey can never sign for a classic account directly.
//! - A smart account (C...) is a contract. It can only act through
//!   contract calls, and the Stellar Asset Contract cannot reach the
//!   classic order book, so a contract account cannot place, change, or
//!   cancel a classic offer.
//! - Classic offers live on a classic account: the offer is a subentry of
//!   that account and its balances carry the offer's liabilities.
//!
//! The working shape is therefore two accounts with a recorded link:
//! 1. The smart account holds the user's funds. The user signs transfers
//!    out of it with their passkey, through a contract call.
//! 2. One fixed amount at a time moves to a linked classic trading
//!    account. That account holds nothing else.
//! 3. The trading account places the classic limit orders for that
//!    amount, signed by an order key held on the user's own device.
//! 4. When the round ends, what remains moves back to the smart account.
//!    The link record names that return address, and the checks below
//!    refuse any other return address.
//!
//! The bound is honest and simple: the trading account only ever holds
//! the one fixed amount, so the order key's reach is that amount, never
//! the user's whole balance.

use crate::{fmt_amount, parse_amount};

/// Check a Stellar strkey: version letter, base32 body, and the
/// CRC16-XMODEM checksum carried in the last two bytes.
pub fn valid_strkey(s: &str, version: char) -> bool {
    if !s.starts_with(version) || s.len() != 56 {
        return false;
    }
    let data = match base32_decode(s) {
        Some(d) if d.len() == 35 => d,
        _ => return false,
    };
    let (payload, check) = data.split_at(33);
    crc16_xmodem(payload) == u16::from_le_bytes([check[0], check[1]])
}

fn base32_decode(s: &str) -> Option<Vec<u8>> {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut bits: u32 = 0;
    let mut nbits: u32 = 0;
    let mut out = Vec::new();
    for c in s.bytes() {
        let v = alphabet.iter().position(|&a| a == c)? as u32;
        bits = (bits << 5) | v;
        nbits += 5;
        if nbits >= 8 {
            nbits -= 8;
            out.push((bits >> nbits) as u8);
        }
    }
    Some(out)
}

fn crc16_xmodem(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { (crc << 1) ^ 0x1021 } else { crc << 1 };
        }
    }
    crc
}

/// The recorded link between one smart account and one trading account.
#[derive(Debug, Clone)]
pub struct Link {
    pub smart_account: String,   // C...
    pub trading_account: String, // G...
    pub lot_amount: i128,        // scaled units, the one fixed amount
    pub lot_asset: String,
}

impl Link {
    pub fn new(smart: &str, trading: &str, lot: &str, asset: &str) -> Result<Link, String> {
        if !valid_strkey(smart, 'C') {
            return Err("smart account is not a valid contract address".into());
        }
        if !valid_strkey(trading, 'G') {
            return Err("trading account is not a valid classic address".into());
        }
        if smart == trading {
            return Err("smart and trading accounts must differ".into());
        }
        let lot_amount = parse_amount(lot)?;
        if lot_amount <= 0 {
            return Err("lot amount must be positive".into());
        }
        Ok(Link {
            smart_account: smart.to_string(),
            trading_account: trading.to_string(),
            lot_amount,
            lot_asset: asset.to_string(),
        })
    }

    /// A move out of the smart account may only fund this link's trading
    /// account, and only with exactly the lot amount.
    pub fn check_funding(&self, to: &str, amount: i128) -> Result<(), String> {
        if to != self.trading_account {
            return Err("funding must go to the linked trading account".into());
        }
        if amount != self.lot_amount {
            return Err(format!(
                "funding must be exactly the lot amount {}",
                fmt_amount(self.lot_amount)
            ));
        }
        Ok(())
    }

    /// A move out of the trading account may only return to this link's
    /// smart account.
    pub fn check_return(&self, to: &str) -> Result<(), String> {
        if to != self.smart_account {
            return Err("funds may only return to the linked smart account".into());
        }
        Ok(())
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\n  \"smart_account\": \"{}\",\n  \"trading_account\": \"{}\",\n  \"lot_asset\": \"{}\",\n  \"lot_amount\": \"{}\"\n}}\n",
            self.smart_account,
            self.trading_account,
            self.lot_asset,
            fmt_amount(self.lot_amount)
        )
    }
}

/// Operations the trading account is for. Anything else in a proposed
/// transaction for that account is refused by `check_ops`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassicOp {
    ManageSellOffer,
    ManageBuyOffer,
    CreatePassiveSellOffer,
    PaymentBackToSmartAccount,
    ChangeTrust,
    Other,
}

pub fn check_ops(ops: &[ClassicOp]) -> Result<(), String> {
    for op in ops {
        match op {
            ClassicOp::ManageSellOffer
            | ClassicOp::ManageBuyOffer
            | ClassicOp::CreatePassiveSellOffer
            | ClassicOp::PaymentBackToSmartAccount
            | ClassicOp::ChangeTrust => {}
            ClassicOp::Other => {
                return Err("an operation outside the order set was found".into());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Public example addresses used only as format examples in tests.
    const SMART: &str = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC";
    const TRADING: &str = "GBRPYHIL2CI3FNQ4BXLFMNDLFJUNPU2HY3ZMFSHONUCEOASW7QC7OX2H";

    #[test]
    fn strkeys_validate_by_version() {
        assert!(valid_strkey(SMART, 'C'));
        assert!(valid_strkey(TRADING, 'G'));
        assert!(!valid_strkey(SMART, 'G'));
        assert!(!valid_strkey("GABC", 'G'));
    }

    #[test]
    fn link_bounds_funding_and_return() {
        let link = Link::new(SMART, TRADING, "25", "USDC").unwrap();
        assert!(link.check_funding(TRADING, 25 * crate::SCALE).is_ok());
        assert!(link.check_funding(SMART, 25 * crate::SCALE).is_err());
        assert!(link.check_funding(TRADING, 24 * crate::SCALE).is_err());
        assert!(link.check_return(SMART).is_ok());
        assert!(link.check_return(TRADING).is_err());
    }

    #[test]
    fn only_order_operations_pass() {
        assert!(check_ops(&[ClassicOp::ManageSellOffer, ClassicOp::ManageBuyOffer]).is_ok());
        assert!(check_ops(&[ClassicOp::ManageSellOffer, ClassicOp::Other]).is_err());
    }
}
