//! Plain tools for resting limit orders on the Stellar decentralised exchange.
//!
//! Four small parts, no custody, no signing:
//! 1. A planner that suggests opening prices from the day's range.
//! 2. A check that a closing order returns at least the starting amount,
//!    counted in the asset the round started with.
//! 3. A record file for one fixed amount, kept by the user.
//! 4. Read-only helpers for watching offers and trades on Horizon.

pub mod link;

use std::fmt;

/// Money amounts are handled as integer stroop-like units scaled by 10^7,
/// matching Stellar's seven decimal places, so sums stay exact.
pub const SCALE: i128 = 10_000_000;

/// Parse a decimal string with up to seven places into scaled units.
pub fn parse_amount(s: &str) -> Result<i128, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("empty amount".into());
    }
    let neg = s.starts_with('-');
    let s = s.strip_prefix('-').unwrap_or(s);
    let (whole, frac) = match s.split_once('.') {
        Some((w, f)) => (w, f),
        None => (s, ""),
    };
    if frac.len() > 7 {
        return Err("more than seven decimal places".into());
    }
    let whole: i128 = whole.parse().map_err(|_| "bad whole part".to_string())?;
    let mut frac_padded = frac.to_string();
    while frac_padded.len() < 7 {
        frac_padded.push('0');
    }
    let frac_val: i128 = if frac_padded.is_empty() {
        0
    } else {
        frac_padded.parse().map_err(|_| "bad fraction".to_string())?
    };
    let v = whole * SCALE + frac_val;
    Ok(if neg { -v } else { v })
}

/// Format scaled units back to a plain decimal string.
pub fn fmt_amount(v: i128) -> String {
    let neg = v < 0;
    let a = v.abs();
    let whole = a / SCALE;
    let frac = a % SCALE;
    if frac == 0 {
        format!("{}{}", if neg { "-" } else { "" }, whole)
    } else {
        let mut f = format!("{:07}", frac);
        while f.ends_with('0') {
            f.pop();
        }
        format!("{}{}.{}", if neg { "-" } else { "" }, whole, f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trend {
    Up,
    Down,
    Neutral,
}

impl fmt::Display for Trend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Trend::Up => write!(f, "up"),
            Trend::Down => write!(f, "down"),
            Trend::Neutral => write!(f, "neutral"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub mean: i128,
    pub trend: Trend,
    pub starting_sell: i128,
    pub starting_buy: i128,
    /// XLM reserve held for open orders: 0.5 XLM per order.
    pub reserve_xlm: i128,
}

/// Suggest opening prices. Prices are scaled units of quote per base.
///
/// Method, in plain words: take the middle of the 24 hour high and low.
/// If the last price sits more than half a percent above that middle the
/// day is trending up; more than half a percent below, down; else neutral.
/// Starting prices then follow the trend:
/// - up:      sell at the swap price +3%, buy at the last price -1%
/// - down:    sell at the swap price +0.5%, buy at the last price -1%
/// - neutral: sell at the swap price +1%, buy at the middle -1%
/// `swap_price` is the price a straight swap would give right now.
pub fn plan(
    high: i128,
    low: i128,
    last: i128,
    swap_price: i128,
    open_orders: u32,
) -> Result<Plan, String> {
    if high < low {
        return Err("high is below low".into());
    }
    if high <= 0 || last <= 0 || swap_price <= 0 {
        return Err("prices must be positive".into());
    }
    let mean = (high + low) / 2;
    // half a percent of the mean
    let threshold = mean * 5 / 1000;
    let trend = if last > mean + threshold {
        Trend::Up
    } else if last < mean - threshold {
        Trend::Down
    } else {
        Trend::Neutral
    };
    let pct = |v: i128, num: i128| v + v * num / 10000; // num in basis points of percent*100
    let (sell, buy) = match trend {
        Trend::Up => (pct(swap_price, 300), pct(last, -100)),
        Trend::Down => (pct(swap_price, 50), pct(last, -100)),
        Trend::Neutral => (pct(swap_price, 100), pct(mean, -100)),
    };
    Ok(Plan {
        mean,
        trend,
        starting_sell: sell,
        starting_buy: buy,
        reserve_xlm: (open_orders as i128) * SCALE / 2,
    })
}

/// Result of the closing-order check.
#[derive(Debug, Clone)]
pub struct CloseCheck {
    /// Amount of the starting asset the closing order would return.
    pub returns: i128,
    /// True when the return is at least the starting amount.
    pub ok: bool,
}

/// Check a closing order before it is prepared.
///
/// A round starts by selling `start_amount` of the starting asset at the
/// opening price, receiving quote. The closing order buys the starting
/// asset back with that quote at `close_price`. The check passes only
/// when what comes back is at least what the round started with.
pub fn check_close(start_amount: i128, open_price: i128, close_price: i128) -> Result<CloseCheck, String> {
    if start_amount <= 0 || open_price <= 0 || close_price <= 0 {
        return Err("amounts and prices must be positive".into());
    }
    let quote_received = start_amount * open_price / SCALE;
    let returns = quote_received * SCALE / close_price;
    Ok(CloseCheck {
        returns,
        ok: returns >= start_amount,
    })
}

/// One fill, in whole or in part, at its real price.
#[derive(Debug, Clone)]
pub struct Fill {
    pub order_name: String,
    pub amount: i128,
    pub price: i128,
}

/// A record for one fixed amount. Amounts never join this record once it
/// starts; a new amount gets its own record.
#[derive(Debug, Clone)]
pub struct LotRecord {
    pub base_asset: String,
    pub quote_asset: String,
    pub start_amount: i128,
    pub fills: Vec<Fill>,
}

impl LotRecord {
    pub fn new(base_asset: &str, quote_asset: &str, start_amount: i128) -> Self {
        LotRecord {
            base_asset: base_asset.to_string(),
            quote_asset: quote_asset.to_string(),
            start_amount,
            fills: Vec::new(),
        }
    }

    /// Total filled amount across all recorded fills.
    pub fn filled_total(&self) -> i128 {
        self.fills.iter().map(|f| f.amount).sum()
    }

    /// Mean price weighted by fill size, in scaled units.
    pub fn effective_price(&self) -> Option<i128> {
        let total = self.filled_total();
        if total == 0 {
            return None;
        }
        let weighted: i128 = self.fills.iter().map(|f| f.amount * f.price / SCALE).sum();
        Some(weighted * SCALE / total)
    }

    /// Plain JSON, written by hand so the file needs no outside code to read.
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str(&format!("  \"base_asset\": \"{}\",\n", self.base_asset));
        out.push_str(&format!("  \"quote_asset\": \"{}\",\n", self.quote_asset));
        out.push_str(&format!("  \"start_amount\": \"{}\",\n", fmt_amount(self.start_amount)));
        out.push_str("  \"fills\": [");
        for (i, f) in self.fills.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "\n    {{\"order\": \"{}\", \"amount\": \"{}\", \"price\": \"{}\"}}",
                f.order_name,
                fmt_amount(f.amount),
                fmt_amount(f.price)
            ));
        }
        if !self.fills.is_empty() {
            out.push_str("\n  ");
        }
        out.push_str("]\n}\n");
        out
    }
}

/// Horizon address for an account's open offers (read-only).
pub fn horizon_offers_url(horizon: &str, account: &str) -> String {
    format!("{}/accounts/{}/offers", horizon.trim_end_matches('/'), account)
}

/// Horizon address for an account's trades (read-only).
pub fn horizon_trades_url(horizon: &str, account: &str) -> String {
    format!("{}/accounts/{}/trades?limit=50", horizon.trim_end_matches('/'), account)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_round_trip() {
        assert_eq!(parse_amount("1.5").unwrap(), 15_000_000);
        assert_eq!(fmt_amount(15_000_000), "1.5");
        assert_eq!(parse_amount("0.0000001").unwrap(), 1);
        assert!(parse_amount("1.00000001").is_err());
    }

    #[test]
    fn plan_neutral_day() {
        // high 110, low 90, mean 100, last 100 -> neutral
        let p = plan(110 * SCALE, 90 * SCALE, 100 * SCALE, 100 * SCALE, 2).unwrap();
        assert_eq!(p.trend, Trend::Neutral);
        assert_eq!(p.starting_sell, 101 * SCALE);
        assert_eq!(p.starting_buy, 99 * SCALE);
        assert_eq!(p.reserve_xlm, SCALE); // two orders at 0.5 XLM
    }

    #[test]
    fn plan_up_day() {
        let p = plan(110 * SCALE, 90 * SCALE, 106 * SCALE, 100 * SCALE, 1).unwrap();
        assert_eq!(p.trend, Trend::Up);
        assert_eq!(p.starting_sell, 103 * SCALE);
    }

    #[test]
    fn plan_down_day() {
        // high 110, low 90, middle 100, last 94 -> down
        // sell is the swap price +0.5%: 94 * 1.005 = 94.47
        // buy is the last price -1%: 94 * 0.99 = 93.06
        let p = plan(110 * SCALE, 90 * SCALE, 94 * SCALE, 94 * SCALE, 1).unwrap();
        assert_eq!(p.trend, Trend::Down);
        assert_eq!(p.starting_sell, 9447 * SCALE / 100);
        assert_eq!(p.starting_buy, 9306 * SCALE / 100);
    }

    #[test]
    fn close_must_return_at_least_the_start() {
        // sell 100 at 2.0, buy back at 1.9 -> more than 100 returns
        let good = check_close(100 * SCALE, 2 * SCALE, 19 * SCALE / 10).unwrap();
        assert!(good.ok);
        // buy back at 2.1 -> less than 100 returns
        let bad = check_close(100 * SCALE, 2 * SCALE, 21 * SCALE / 10).unwrap();
        assert!(!bad.ok);
    }

    #[test]
    fn record_effective_price_weights_fills() {
        let mut r = LotRecord::new("AAA", "USDC", 100 * SCALE);
        r.fills.push(Fill { order_name: "open-1".into(), amount: 50 * SCALE, price: 2 * SCALE });
        r.fills.push(Fill { order_name: "open-1".into(), amount: 50 * SCALE, price: 3 * SCALE });
        assert_eq!(r.effective_price().unwrap(), 25 * SCALE / 10);
        assert!(r.to_json().contains("\"start_amount\": \"100\""));
    }
}
