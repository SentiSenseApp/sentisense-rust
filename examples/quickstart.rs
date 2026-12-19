//! Run with `cargo run --example quickstart` after setting `SENTISENSE_API_KEY`.

use sentisense::Client;
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env()?;
    let price = client.stocks().price("TSLA").await?;
    let ratings = client.analyst().consensus("TSLA").await?;
    println!("Price: {}", price.current()?);
    println!("Buy ratings: {}", ratings.buy()?);
    Ok(())
}
