use stellar_rest_planner::*;
use std::env;
use std::process::exit;

fn scaled(s: &str) -> i128 {
    parse_amount(s).unwrap_or_else(|e| {
        eprintln!("bad amount '{s}': {e}");
        exit(2);
    })
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "plan" => {
            // plan <high> <low> <last> <swap-price> <open-orders>
            if args.len() != 7 {
                eprintln!("use: plan <high> <low> <last> <swap-price> <open-orders>");
                exit(2);
            }
            let orders: u32 = args[6].parse().unwrap_or_else(|_| {
                eprintln!("bad open-orders");
                exit(2);
            });
            match plan(scaled(&args[2]), scaled(&args[3]), scaled(&args[4]), scaled(&args[5]), orders) {
                Ok(p) => {
                    println!("mean: {}", fmt_amount(p.mean));
                    println!("trend: {}", p.trend);
                    println!("starting sell: {}", fmt_amount(p.starting_sell));
                    println!("starting buy: {}", fmt_amount(p.starting_buy));
                    println!("reserve needed: {} XLM", fmt_amount(p.reserve_xlm));
                }
                Err(e) => {
                    eprintln!("{e}");
                    exit(1);
                }
            }
        }
        "check-close" => {
            // check-close <start-amount> <open-price> <close-price>
            if args.len() != 5 {
                eprintln!("use: check-close <start-amount> <open-price> <close-price>");
                exit(2);
            }
            match check_close(scaled(&args[2]), scaled(&args[3]), scaled(&args[4])) {
                Ok(c) => {
                    println!("returns: {}", fmt_amount(c.returns));
                    println!("{}", if c.ok { "ok: returns at least the starting amount" } else { "not ok: returns less than the starting amount" });
                    if !c.ok {
                        exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    exit(1);
                }
            }
        }
        "link-check" => {
            // link-check <smart C...> <trading G...> <lot-amount> <asset>
            if args.len() != 6 {
                eprintln!("use: link-check <smart-account> <trading-account> <lot-amount> <asset>");
                exit(2);
            }
            match stellar_rest_planner::link::Link::new(&args[2], &args[3], &args[4], &args[5]) {
                Ok(l) => print!("{}", l.to_json()),
                Err(e) => {
                    eprintln!("{e}");
                    exit(1);
                }
            }
        }
        "watch" => {
            // watch <account> [horizon]
            if args.len() < 3 {
                eprintln!("use: watch <account> [horizon]");
                exit(2);
            }
            let horizon = args.get(3).map(|s| s.as_str()).unwrap_or("https://horizon.stellar.org");
            println!("offers: {}", horizon_offers_url(horizon, &args[2]));
            println!("trades: {}", horizon_trades_url(horizon, &args[2]));
        }
        _ => {
            eprintln!("commands: plan, check-close, watch");
            exit(2);
        }
    }
}
