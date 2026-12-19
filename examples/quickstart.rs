//! A first look at the API.
//!
//! ```bash
//! SENTISENSE_API_KEY=your-key cargo run --example quickstart
//! ```

use sentisense::types::{GetStoriesByTickerOptions, MetricsOptions};
use sentisense::Client;

#[tokio::main(flavor = "current_thread")]
async fn main() -> sentisense::Result<()> {
    let client = Client::from_env()?; // reads SENTISENSE_API_KEY, or use Client::new(key)

    let price = client.stocks().price("NVDA").await?;
    if let (Some(last), Some(change)) = (price.current_price, price.change_percent) {
        println!("NVDA {last} ({change:+.2}%)");
    }

    let score = client
        .entity_metrics()
        .metrics(
            "NVDA",
            MetricsOptions::new().metric_type("sentisense_score"),
        )
        .await?;
    println!(
        "SentiSense Score: {:?}",
        score.last().and_then(|point| point.value)
    );

    let stories = client
        .documents()
        .stories_by_ticker("NVDA", GetStoriesByTickerOptions::new().limit(3))
        .await?;
    for story in stories {
        if let Some(title) = story.cluster.and_then(|c| c.title) {
            println!("{title}");
        }
    }

    // Endpoints that shorten their answer on the free plan return the preview envelope.
    let trades = client.insider().trades("NVDA", None).await?;
    // A missing total means the endpoint returned everything.
    match trades.total_count {
        Some(total) => println!("{} of {} insider trades", trades.data.len(), total),
        None => println!("{} insider trades", trades.data.len()),
    }
    Ok(())
}
