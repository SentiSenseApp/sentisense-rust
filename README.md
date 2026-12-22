# sentisense

[![crates.io](https://img.shields.io/crates/v/sentisense.svg)](https://crates.io/crates/sentisense)
[![docs.rs](https://img.shields.io/docsrs/sentisense)](https://docs.rs/sentisense)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)

The official Rust client for the [SentiSense](https://sentisense.ai) API. It covers prices and fundamentals, news and social sentiment, the SentiSense Score and Rating, insider and congressional trades, 13F holdings, analyst ratings, earnings, options positioning, ETFs and a screener that mixes all of them.

The client is async (tokio), uses rustls for TLS and needs Rust 1.88 or newer.

From version 1.0.0 on, a public name or shape is removed only in a new major version. Coming from 0.x? See [Upgrading from 0.x](#upgrading-from-0x).

## Install

```bash
cargo add sentisense
cargo add tokio --features macros,rt-multi-thread
```

You need an API key. The free one at [app.sentisense.ai/get-api-key](https://app.sentisense.ai/get-api-key) works with every endpoint.

## Quick start

Set `SENTISENSE_API_KEY`, put these ten lines in `src/main.rs` and run `cargo run`. Tesla is a sample company, so a free key gets its full ratings.

```rust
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
```

In a clone of this repository, `cargo run --example quickstart` runs the same program.

## Configuration

```rust
use sentisense::Client;
use std::time::Duration;

let client = Client::builder()
    .api_key("your-key")               // default: the SENTISENSE_API_KEY environment variable
    .timeout(Duration::from_secs(20))  // per request, default 30 s
    .max_retries(5)                    // default 3; 0 turns retries off
    .user_agent_suffix("my-bot/1.4")   // appended to sentisense-rust/<version>
    .build()?;
```

A missing key fails at `build()`, before any request. Calls, POST included, retry the per-minute `429`, server errors and network failures, honouring `Retry-After`. They never retry `quota_exceeded`, a refused connection or an unknown host. A `10Y` or `MAX` chart that is still being built (HTTP 202) is waited on and retried. Redirects are not followed, so the key is only ever sent to the API host. A custom HTTP stack plugs in through the `Transport` trait.

`client.health().await` checks the connection and the key with one request and no retries, and never returns an error: read `ok`, `reachable`, `key_valid`, `status` and `error` on the result. It does not count toward the monthly allowance.

## Response shapes

Models live in `sentisense::types`. Field names are the snake_case of the API's camelCase names (`changePercent` is `change_percent`). Epoch timestamps, and the counts and amounts the API documents as whole numbers, are `i64` (each field's docs give the unit). Other numbers are `f64`, and dates are `"YYYY-MM-DD"` strings.

Entity ids read `kb-person-65`, whichever spelling the API sent. Methods that take an id accept that and the older `kb/person/65`.

For `PreviewResponse<T>`, read rows from `data` and compare with `total_count` and `is_preview`. Consumer Pulse returns preview fields beside `rows` or `products`. Optional parameters take an options struct built with `new()` and setters, or `None`.

## Missing and null fields

1. **Missing is never 0.** Checked accessors such as `ratings.strong_buy()` return `FieldError::Withheld { field, plan }` whenever the exact path appears in `withheldFields`, even if the API sends a placeholder zero. The raw field still holds `Some(0)`. An unlisted zero returns `Ok(0)`, and an unlisted absent or null value returns `FieldError::Missing { field }`. If the API omits the plan, the error says `unspecified`.
2. **Hidden is never an empty list.** The KPI client returns `None` for a listed empty series and `Some(vec![])` for a visible empty list. Ordinary lists and maps default to empty. An absent or null `isPreview` reads as `false`.
3. **Nothing is dropped silently.** The client and its clones share the newest 256 decoding issues. Call `client.take_decode_issues()` to drain them oldest first. `client.dropped_decode_issues()` counts older issues evicted since the client was built. Draining leaves that count intact.

Each issue records the endpoint, field path, expected type and raw value. If the compact JSON exceeds 4,096 bytes, `raw_truncated` is true and `raw` holds a text prefix that fits the same limit when JSON encoded. Use `Client::builder().strict(true).build()?` to return `Error::Decode` on the first issue. The text a record is known by, such as `ticker`, is a plain `String`: if the API ever left it out, it would be empty and reported here, and the rest of the answer would still arrive.

A field this version does not type stays in the model's `extra` map. A later 1.x release can type it, and it then leaves `extra`, so read it by its API name instead. That works before and after:

```rust
use sentisense::JsonField;

let status = client.stocks().market_status().await?;
println!("{:?}", status.json_field("status"));
```

Read object previews through `response.data.as_ref()`. List previews still expose a vector. On the envelope, `is_withheld("data.strongBuy")`, `is_withheld("strongBuy")` and `is_withheld("strong_buy")` all recognize the same restriction.

Consensus offers `strong_buy()`, `buy()`, `hold()`, `sell()`, `strong_sell()`, `target_median()` and `recommendation_mean()`. Use `sentisense_score()` on the sentiment envelope and `fy1()` or `fy2()` on the P/E response.

## API reference

Each section lists the calls and links to the API docs page that explains every field. Every call returns a future, so finish it with `.await?`. They need a client and the option types in scope, as here:

```rust
use sentisense::{types::*, Client};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env()?;
    let bars = client.stocks().chart("AAPL", GetChartOptions::new().timeframe("6M")).await?;
    println!("{} bars", bars.data.len());
    Ok(())
}
```

### Stocks

```rust
client.stocks().list()                                   // every ticker we cover
client.stocks().list_detailed()                          // the same, with names and entity ids
client.stocks().list_popular()                           // the most-followed tickers
client.stocks().list_popular_detailed()                  // the same, with names
client.stocks().what_changed("AAPL", None)                // changes in SEC risk factors
client.stocks().price("AAPL")                            // latest price, delayed 15 minutes
client.stocks().prices(&["AAPL", "NVDA"])                // several at once
client.stocks().quote("AAPL")                            // day range, 52-week range, market cap, P/E
client.stocks().profile("AAPL")                          // company profile
client.stocks().chart("AAPL", GetChartOptions::new().timeframe("6M"))  // price bars
client.stocks().market_status()                          // is the market open
client.stocks().similar("AAPL", None)                    // peers
client.stocks().etfs("NVDA", None)                       // ETFs that hold it, heaviest weight first
client.stocks().graph("AAPL", None)                      // people, products and peers
client.stocks().entities("AAPL")                         // entities linked to the stock
client.stocks().sentiment("AAPL")                        // the headline sentiment picture
client.stocks().metrics_breakdown("AAPL", "mentions",    // a metric split by entity, over a window
    &GetMetricsBreakdownOptions::new(1_797_206_400_000, 1_797_811_200_000))
client.stocks().ai_summary("AAPL", GetAISummaryOptions::new().depth("deep"))  // our research report
client.stocks().fundamentals("AAPL", None)               // statements, as filed
client.stocks().fundamentals_history("AAPL", None)       // up to 40 quarters or 20 years
client.stocks().fundamentals_pe("AAPL", None)            // trailing and forward P/E, and P/E over time
client.stocks().fundamentals_periods("AAPL")             // the fiscal periods available
client.stocks().current_fundamentals("AAPL")             // trailing-twelve-month ratios
client.stocks().historical_revenue("AAPL")               // revenue, profit and EPS per recent period
client.stocks().short_interest("GME", None)              // short interest by settlement date
client.stocks().short_volume("GME", None)                // daily short volume
client.stocks().float("GME")                             // shares available to trade
client.stocks().images(&["AAPL"], None)                  // logos
client.stocks().descriptions(&["AAPL"], None)            // company profiles by ticker
client.stocks().kpis("TSLA")                             // company KPIs from earnings filings
client.stocks().list_kpi_coverage()                      // tickers with KPIs
client.stocks().kpi_types("TSLA")                        // the KPIs a ticker has
```

For a fund, use `etfs().quote()`. Statement figures are in the company's own currency (`reported_currency`). Free keys get full KPI series for the sample companies and a preview for the rest. [Stocks API docs](https://sentisense.ai/docs/api/stocks/)

### Documents and news

```rust
client.documents().by_ticker("AAPL", None)                // news and social posts about a stock
client.documents().by_ticker_range("AAPL", &GetByTickerRangeOptions::new("2026-11-01", "2026-11-07"))
client.documents().by_entity("Nancy-Pelosi", None)        // posts about an entity
client.documents().by_source("reddit", None)              // the latest from one source
client.documents().search("NVDA earnings", None)          // plain-language search
client.documents().stories(GetStoriesOptions::new().ticker("NVDA").filter_hours(48))
client.documents().stories_by_ticker("AAPL", None)        // stories about one stock
client.documents().search_stories(&SearchStoriesOptions::new("fed decision"))
client.documents().story_detail(story_id)                 // one story in full, by the id of a row above
```

Documents carry sentiment, entities and a link, not the article text. [Documents API docs](https://sentisense.ai/docs/api/documents/)

### Entity metrics

```rust
client.entity_metrics().metrics("AAPL", MetricsOptions::new().metric_type("sentisense_score"))
client.entity_metrics().distribution("AAPL", "mentions", None)  // split by source
client.entity_metrics().slices("AAPL", "mentions")              // the slices reported for a metric
client.entity_metrics().mean_by("AAPL", "sentiment", "source", MetricMeanByOptions::new().weighting("mentions"))  // mean sentiment per source, each mention counted once
client.entity_metrics().baselines("AAPL", "mentions")           // weekly historical and peer baselines
```

Baseline values are means over stored rows, not the daily series' unit, so compare a day with the metric's own trailing daily values rather than with `average_value`.

Sentiment runs from -1 to 1. The SentiSense Score has no fixed range. `start_time` and `end_time` are epoch milliseconds. [Metrics API docs](https://sentisense.ai/docs/api/metrics/)

### News signals

```rust
client.news_signals().event_counts("NVDA", NewsSignalsOptions::new().days(7))  // headlines per event category, per day
client.news_signals().market_event_counts(None)          // the same, market-wide
client.news_signals().headline_scores("NVDA", None)      // headlines scored for uncertainty, promotion, resolution
client.news_signals().market_headline_scores(NewsSignalsOptions::new().from("2026-11-01").to("2026-11-22"))
```

Pass `days` (1 to 90, default 30), or `from` and `to` as `"YYYY-MM-DD"`. Event counts and headline scores are daily counts over closed US Eastern days, not the SentiSense Score; a free key receives the last 7 days. [News Signals API docs](https://sentisense.ai/docs/api/news-signals/)

### SentiSense Rating

```rust
client.stocks().rating("AAPL")   // StockRatingResponse::Rated or ::NotRated
```

An unrated stock is a normal response, not an error. Show `disclaimer` next to a grade. [Rating API docs](https://sentisense.ai/docs/api/sentisense-rating/)

### Insights

```rust
client.insights().stock("AAPL", None)        // AI insights for a stock
client.insights().stock_range("AAPL", &GetStockInsightsRangeOptions::new("2026-11-01", "2026-11-07"))
client.insights().market()                   // market-level insights
client.insights().latest(None)               // newest across all stocks
client.insights().user(None)                 // personalized for your account
client.insights().types("AAPL")              // insight types a stock has
```

[Insights API docs](https://sentisense.ai/docs/api/insights/)

### Insider trading (Form 4)

```rust
client.insider().activity(None)              // market-wide buys and sells by ticker
client.insider().trades("NVDA", None)        // one stock's transactions, newest first
client.insider().cluster_buys(None)          // stocks where three or more insiders bought
```

[Insider API docs](https://sentisense.ai/docs/api/insider-trading/)

### Options

```rust
client.stocks().options_summary("SPY")                 // the end-of-day dossier; data is None without coverage
client.stocks().options_history("SPY", None)           // daily aggregates over time
client.stocks().options_intraday_history("SPY", None)  // one session's 15-minute cycles (PRO)
client.options().overview()                            // the market-wide radar, stocks and ETFs ranked apart
```

[Options API docs](https://sentisense.ai/docs/api/options/)

### Congressional trading

```rust
client.politicians().activity(None)                // recent STOCK Act trades, paged with limit and offset
client.politicians().filings("NVDA", None)         // trades in one stock
client.politicians().members()                     // members in office, with summaries
client.politicians().member("Ro-Khanna", None)     // one member's profile and trades
client.politicians().directory(None)               // everyone tracked, former members included
```

[Politicians API docs](https://sentisense.ai/docs/api/politicians/)

### Institutional flows (13F)

```rust
client.institutional().quarters()                              // 13F quarters, newest first
client.institutional().flows(None, None)                       // activity per ticker for a quarter
client.institutional().holders("AAPL", None, GetHoldersOptions::new().limit(10).sort_by("sharesChange"))
client.institutional().holders_history("AAPL", None)           // ownership quarter by quarter
client.institutional().activists("2026-06-30")                 // activist positions
client.institutional().bond_flows("2026-06-30")                // convertible bond positions
client.institutional().option_flows("2026-06-30")              // reported call and put positions
client.institutional().list_institutions(ListInstitutionsOptions::new().q("Vanguard"))
client.institutional().institution_detail("Berkshire-Hathaway", None)   // one filer's holdings
client.institutional().institution_history("Berkshire-Hathaway", None)  // one filer's book over time
```

[13F API docs](https://sentisense.ai/docs/api/institutional-flows/)

### Analyst ratings

```rust
client.analyst().consensus("AMD")                 // price target band and rating counts
client.analyst().consensus_history("AMD", None)   // the consensus day by day
client.analyst().actions("AMD", None)             // upgrades and downgrades
client.analyst().market_activity(GetAnalystMarketActivityOptions::new()
    .action_types(["UPGRADE", "DOWNGRADE"]).limit(10).offset(10))
client.analyst().estimates("AMD")                 // forward EPS and revenue, past surprises
client.analyst().coverage("AMD", None)            // who covers it, by firm
client.analyst().profile("dan-ives")              // one analyst's firms and book
client.analyst().calls("dan-ives", None)          // one analyst's notes, paged
client.analyst().called_it("AMD", None)           // calls around big moves
```

`price_target` on an action row is `None` when the firm stated none, never zero. [Analyst API docs](https://sentisense.ai/docs/api/analyst-ratings/)

### Earnings

```rust
client.earnings().summaries("NVDA", None)    // per-quarter analysis, newest first
client.earnings().recent(None)               // who reported lately
client.earnings().reactions("NVDA")          // measured price reactions to past reports
client.earnings().statistics(None)           // market-wide beat rates and moves
client.earnings().ranked(None)               // the reports that matter most, both directions
client.calendar().earnings(None)             // upcoming dates and consensus EPS
client.calendar().list()                     // the calendars the API serves
```

[Earnings API docs](https://sentisense.ai/docs/api/earnings/), [Calendar API docs](https://sentisense.ai/docs/api/calendar/)

### ETFs

```rust
client.etfs().list()                         // every tracked fund
client.etfs().quote("QQQ")                   // price, AUM, expense ratio, NAV
client.etfs().holdings("QQQ")                // composition and weights
client.etfs().analyst_aggregate("QQQ")       // holdings-weighted analyst consensus
client.etfs().insider_aggregate("QQQ", None) // holdings-weighted insider flow
client.etfs().sentiment_aggregate("QQQ")     // weighted and direct SentiSense Score
```

[ETF API docs](https://sentisense.ai/docs/api/etfs/)

### Screener

```rust
client.screener().fields()                   // every filterable field, both universes
client.screener().screens()                  // the curated screens, each with a runnable plan
```

Build a plan, then run it:

```rust
let plan = ScreenerPlan::new(vec![ScreenerFilter::new("GTE").field_name("SENTI_SCORE_7D").value(13)]);
let stocks = client.screener().run(&ScreenerExecuteOptions::new(plan).limit(25)).await?;
let plan = ScreenerPlan::new(vec![ScreenerFilter::new("GTE").field_name("HOLDINGS_COUNT").value(100)]);
let funds = client.screener().run_etfs(&ScreenerExecuteOptions::new(plan)).await?;
```

`ANALYST_RATING_MEAN` runs backwards (1 is strong buy), so prefer `ANALYST_BUY_RATIO_PCT`. [Screener API docs](https://sentisense.ai/docs/api/screener/)

### Market mood

```rust
client.market_mood().get(None)               // the fear-to-greed reading, history and sectors
client.market_mood().sentiment_sectors()     // each sector against the market's tone
client.market_mood().sentiment_breadth()     // daily share of stocks leaning bullish or bearish
client.market_summary().get()                // our written market summary
```

[Market Mood API docs](https://sentisense.ai/docs/api/market-mood/), [Market Summary API docs](https://sentisense.ai/docs/api/market-summary/)

### Indexes and trackers

```rust
client.indexes().list()                      // every index we publish
client.indexes().get("fed-sentiment")        // the latest reading
client.indexes().history("fed-sentiment", Some(90))
client.trackers().list()                     // every public tracker
client.trackers().get("market-heatmap", TrackerGetParams::new().scope("nasdaq100"))
```

Every tracker uses the same envelope, so render by its `view_type`. [Indexes API docs](https://sentisense.ai/docs/api/indexes/), [Trackers API docs](https://sentisense.ai/docs/api/trackers/)

### Consumer Pulse (product and brand attention)

Track product attention as a signal for public companies. These readings do not recommend purchases.

```rust
let trends = client.pulse().trending(PulseTrendingOptions::new().kind("product").window("7d")).await?;
for row in trends.rows {
    println!("{:?} {:?}", row.name, row.attention.and_then(|a| a.change));
}
```

Use `client.pulse().stock_products("MSFT", None)` for a stock's products and `client.pulse().company_social("MSFT", None)` for brand mentions.
`client.pulse().entities(&["MSFT", "Google-Maps"], None)` returns attention rows.
`client.pulse().discoveries(None)` lists newly discovered products and companies.
[Consumer Pulse API docs](https://sentisense.ai/docs/api/pulse/), [Social Pulse API docs](https://sentisense.ai/docs/api/social-pulse/)

### Ontology

```rust
client.ontology().search_entities("Tesla", None)   // resolve a name, alias or ticker to entities
client.ontology().entity("Google-Maps")            // profile and relationships by URL slug
client.ontology().popular_entities()               // popular entities for search suggestions
```

`search_entities` returns a plain list, empty when nothing matches. [Ontology API docs](https://sentisense.ai/docs/api/ontology/)

## Error handling

```rust
use sentisense::Error;

match client.stocks().price("AAPL").await {
    Ok(price) => println!("{:?}", price.current_price),
    Err(Error::NotFound { code, .. }) => println!("not covered: {code:?}"),
    Err(e @ Error::RateLimit { .. }) => println!("{e} (code {:?})", e.code()),
    Err(e) => println!("{e}"),
}
```

| Variant | HTTP status | When |
|---------|-------------|------|
| `Authentication` | 401, 403 | The key is wrong or not allowed |
| `NotFound` | 404 | We don't track that symbol, or hold nothing of that kind for it |
| `RateLimit` | 429 | The per-minute limit (`retry_after`) or the monthly allowance (`code` is `"quota_exceeded"`) |
| `DeepHistoryUnavailable` | 202 | A `10Y` or `MAX` chart is still being built. Try again shortly |
| `TemporarilyUnavailable` | 503 | The server stayed busy through the retries, or asked for a longer wait than the client allows (`retry_after`) |
| `Api` | other | Anything else |
| `Network` | none | No response arrived after the retries: DNS, refused or reset connection, proxy, TLS or timeout. `code()` says which (`"timeout"`, `"ENOTFOUND"`, `"ECONNREFUSED"`, ...) |

When the server asks for a wait longer than 120 seconds, the error comes back at once with the server's figure in `retry_after()`: a `RateLimit` for a 429, a `TemporarilyUnavailable` for a 503.

API errors carry `status()`, `code()` and `body()`, the parsed error response: a 404's `suggestions` and `coverage` block, a free key's 429 `upgrade` block. `MissingApiKey`, `Config`, `InvalidRequest` and `Decode` (a body that is not the expected JSON) cover the rest. An account without market prices gets `Authentication` with the code `"market_price_data_app_only"` from the price, chart, `market-heatmap` and screener-run calls, and `None` for the price fields of the others. The client already retried what it could before returning.

## Upgrading from 0.x

The compiler finds every change in this table.

| In 0.x | In 1.0 |
|---|---|
| `id` and `icon_url` on `Entity`, `StockEntity` and related entities | `url_slug`. The entity you ask `ontology().entity()` for keeps its `id` |
| `related_entities` as `Vec<EntityDetailRow>` | `Vec<RelatedEntity>`, which holds the `relation` |
| `name` on `StockDetail` | `simple_name` or `company_name` |
| `search_ticker` on document searches | `matched_entities` |
| `shares_outstanding` on `Fundamentals` | `weighted_average_shares_diluted` or `weighted_average_shares_basic` |
| `updated_at` and `observed_at` on the analyst consensus | `updated_at_epoch` and `observed_at_epoch` |
| `source` on consensus history, `ranking_version` on ranked earnings, `beta_notice` on the Rating | nothing: drop it |
| `Holder` rows from `institutional().activists()` | `ActivistPosition`, with the company the stake is in |
| `MarketMood` and `MetricsBreakdown` as JSON maps, `doc_refs` on `Insight` as maps | structs: `mood.market`, `breakdown.entities`, `doc_ref.url` |
| `stocks().profile(ticker, options)` | `stocks().profile(ticker)`. The `forced` option is gone, so you get the cached profile |
| `stocks().metrics_breakdown(ticker, metric, options)` | the window is required: `&GetMetricsBreakdownOptions::new(start, end)` |
| the `InstitutionalFlowsResponse` and `RatingBase` types | `InstitutionalFlows`; `StockRating` or `StockNotRated` |
| a number passed to `min_aum_usd()`, `start_time()` or `end_time()` | an `i64`, so a literal needs no suffix |
| matching `FieldError::Missing { field }` | `FieldError::Missing { field, .. }`, or `error.field()` and `error.plan()` |

Four changes the compiler does not always find:

- Share counts, volumes, open interest, mentions, market caps in screener rows, and the 13F, insider and fund dollar amounts are `i64`, where they were `f64`. Dividing two of them now drops the fraction, so convert first: `shares as f64 / total as f64`.
- Ids you stored as `kb/person/65`, and code that compares with that spelling, stop matching. Replace the two slashes with dashes.
- Many fields that were only in `extra` are now typed, such as `revenue` on `Fundamentals`, `id` on `Story` and `ticker` on `Insight`. They are no longer in `extra`. The [changelog](./CHANGELOG.md) lists them.
- A row without its `ticker` or `id` is kept, with that field empty, where 0.x skipped it or failed the call.

## Links

- API docs: [sentisense.ai/docs/api](https://sentisense.ai/docs/api/)
- Help with keys, limits and previews: [sentisense.ai/docs/support](https://sentisense.ai/docs/support/)
- Changelog: [CHANGELOG.md](./CHANGELOG.md)

SentiSense provides research data for informational and educational purposes, not investment advice.

## License

MIT
