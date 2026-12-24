//! Hourly pool prices, decoded from an invented response. Offline: `cargo run --example showcase`.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let hours =
        aeso::decode::pool_price(include_str!("../tests/fixtures/pool_price_20261116.json"))?;
    println!("AESO pool price, CAD/MWh");
    println!(
        "{:<17} {:>8} {:>9} {:>12}",
        "hour (Mountain)", "price", "forecast", "30-day avg"
    );
    let show = |price: Option<f64>| price.map_or_else(|| "-".to_owned(), |p| format!("{p:.2}"));
    for h in hours.iter().skip(6).take(8) {
        println!(
            "{:<17} {:>8} {:>9} {:>12}",
            h.begin_mpt.format("%Y-%m-%d %H:%M"),
            show(h.pool_price),
            show(h.forecast_pool_price),
            show(h.rolling_30day_average),
        );
    }
    Ok(())
}
