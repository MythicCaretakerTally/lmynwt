// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
use tenorquant::prelude::*;

fn main() -> Result<()> {
    let quotes = datasets::desk_quotes()?;
    let market = datasets::calibrate_desk_market(&quotes)?;
    let rep = market.report();
    println!("{rep}");
    rep.show();
    Ok(())
}
