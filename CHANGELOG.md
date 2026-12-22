# Changelog

All notable changes to this crate are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [1.0.0]

From this release on, a name or a shape is removed only in a new major version. A minor version can
raise the minimum Rust version. The README ends with what to change when you upgrade from 0.x.

### Added

- Types for the fields that were only in `extra`:
  - `Fundamentals`: the income statement, balance sheet, margins, ratios, trailing-twelve-month and
    market fields, the fiscal period and its dates, and `pre_ipo_filing`.
  - `Story::id`, `StoryCluster::primary_event_type`, and `insight_id`, `ticker` and `category` on `Insight`.
  - `shares_outstanding`, `shares_outstanding_as_of` and `institutional_ownership_pct` on
    `TickerHolders`, and `Holder::pct_of_class_outstanding`.
  - `StockProfile`: exchange, currency, country, employees, dates, links and the ETF fields.
  - `AISummary`: the report's status, sections and ratings.
  - `TrackerTableRow`: the `market-heatmap` columns and `url_slug`; `TrackerSnapshot::meta`.
  - `MarketMood`, `MetricsBreakdown` and `InsightDocRef`, which were open JSON.
  - The dates of a `FundamentalsPeriod`, `reported_currency` and `fetched_at` on `TtmFundamentals`,
    `timestamp` on `MarketStatus` and `MetricDistribution`, `listing_coverage` and `listing` on
    `EntitySearchResult`, `properties` on `ServingMetricValue`, `company_name` on `AnalystConsensus`
    and `surprise_flag` on `AnalystEarningsSurprise`.
- `JsonField::json_field("apiName")` reads any field of a model by its API name, typed or not, so
  reading a new field keeps working when a later release types it.
- `FieldError::field()` and `FieldError::plan()`.

### Changed

- Entity ids read `kb-person-65` everywhere, whichever spelling the API sent, and methods that take
  an id accept both. Passing the older `kb/person/65` back failed before. Ids you stored in that
  spelling, and code that compares with it, stop matching: replace the two slashes with dashes.
- `EntityDetail::related_entities` holds the new `RelatedEntity`. It has no `id`, and `relation` is
  there and no longer on `EntityDetailRow`.
- `institutional().activists()` returns `ActivistPosition` rows, which name the company.
- Share counts, volumes, open interest, mentions, market caps in screener rows, and the 13F, insider
  and fund dollar amounts are `i64`, where they were `f64`. Dividing two of them now drops the
  fraction: convert to `f64` first.
- `min_aum_usd`, `start_time` and `end_time` take a plain `i64`, so a large literal needs no suffix.
- `stocks().metrics_breakdown()` requires its window: `&GetMetricsBreakdownOptions::new(start, end)`.
- One missing `ticker`, `id` or other identifying field no longer fails an answer or drops a row. The
  field is empty and a decoding issue is recorded. An answer without a readable `rated` is
  `StockRatingResponse::NotRated`.
- `FieldError` and `DecodeIssue` are `#[non_exhaustive]`.

### Removed

- `id` and `icon_url` on `Entity`, `StockEntity` and related entities, and `icon_url` on
  `EntityDetailRow`: use `url_slug`.
- `StockDetail::name`: use `simple_name` or `company_name`.
- `DocumentSearchResponse::search_ticker`: use `matched_entities`.
- `Fundamentals::shares_outstanding`: use `weighted_average_shares_diluted` or
  `weighted_average_shares_basic`.
- `AnalystConsensus::updated_at` and `AnalystConsensusHistoryPoint::observed_at`: use
  `updated_at_epoch` and `observed_at_epoch`.
- `source` on analyst consensus history points, `RankedEarnings::ranking_version` and `beta_notice` on
  the Rating: nothing replaces them.
- The option `forced` on `stocks().profile()`, and with it `GetProfileOptions`.
- The types `InstitutionalFlowsResponse` (use `InstitutionalFlows`) and `RatingBase`.

## [0.6.0] - 2026-12-22

### Added

- Filter `stories` by `ticker` and search `list_institutions` by name or slug with `q`.
- Page through analyst `market_activity` with `limit` and `offset` and filter by `action_types`.
- Documented the `sharesChange` sort order for `holders` requests with a `limit`.
- `StockPrice::expires_epoch_second` gives the cache expiration in Unix seconds, and
  `InsiderTrade::is_plan_purchase` flags purchases made by a plan.
- `IndexHistoryPoint::smoothed` and `IndexHistoryResponse::smoothing_days`: the trailing mean of
  the published readings, and the number of calendar days behind it.
- `DocumentSearchResponse::matched_entities`: the entities a search resolved to, typed by the new
  `MatchedEntity`. Set by `documents().search` and `documents().by_entity`.
- `EntityDetailRow::cik`: a company's SEC number, as ten-digit text.
- `eps_basis` on quarterly analyst estimates and on past surprises, and `actual_revenue` on past
  surprises.

### Changed

- Refused connections, unknown hosts and a proxy that wants credentials return `Error::Network` at
  once instead of after four attempts. A tunnel the proxy would not open is retried once.
  Temporary DNS failures, dropped connections and timeouts are retried as before.

### Fixed

- `FundamentalsPeriod::fiscal_year` is now `Option<String>`. The API sends the year as text, so the
  integer field was always `None`.
- A curated screen that only sorts, such as "Top volume", keeps its `plan`: `filters` is empty
  instead of the whole plan reading as `None`.

### Deprecated

- `beta_notice` on the Rating, which is now always an empty string.

### Removed

- `MetricBaseline::ttl_days` and `MetricBaselineDay::day_name`. Both values are still in `extra`,
  under `ttlDays` and `dayName`.

## [0.5.0] - 2026-12-19

### Added

- `client.pulse()` tracks product and brand attention with `trending`, `stock_products`,
  `company_social`, `entities` and `discoveries`.
- `client.ontology().entity()` reads a profile by URL slug.
- `client.stocks().what_changed()` compares risk factors in SEC filings, with optional
  `form` and `limit` filters.

## [0.4.0] - 2026-12-18

One null or missing field no longer fails a whole response. Upgrading: read headline values through the
checked accessors (`price.current()?`, `ratings.buy()?`) or handle the `Option`.

### Changed

- **Breaking**. Response scalars and nested objects now use `Option` except for required identities, the rating discriminator and the boolean preview flag. Ordinary collections default to empty. Hidden KPI series are `None`.
- Checked accessors honor exact `withheldFields` paths even when the raw field contains a placeholder zero. The KPI client treats a listed empty series as hidden.
- `client.take_decode_issues()` drains the newest 256 issues. `client.dropped_decode_issues()` reports cumulative evictions. Raw values above 4,096 bytes of compact JSON become text prefixes marked `raw_truncated`. Strict mode still reports the first issue.
- Object previews return `PreviewResponse<Option<T>>`. The institution list and politician directory methods return optional payloads. Request types, method names and errors are unchanged.
- An unexpected field type no longer rejects the whole response. Unknown keys remain available in `extra`.

## [0.3.0] - 2026-12-14

### Removed

- `source` on `Fundamentals`: the API always sends an empty string there.

## [0.2.0] - 2026-12-14

### Added

- `entity_metrics().mean_by(symbol, metric_type, dimension, options)` returns the mean of a metric
  per source, publisher or type as a `HashMap<String, f64>`. `MetricMeanByOptions` takes a window
  (`start_time`, `end_time`) and `weighting("mentions")`, which weights each day by its mentions
  so each mention counts once.
- `entity_metrics().baselines(symbol, metric_type)` returns the weekly historical and peer
  baselines for a metric, typed by the new `MetricBaselines`, `MetricBaseline`,
  `MetricBaselineWeek` and `MetricBaselineDay`. Baseline values are means over stored rows, not the
  daily series' unit; the types' comments say how to compare them. `MetricBaseline::ttl_days` and
  `MetricBaselineDay::day_name` read the two fields the API returns beside the documented ones.

### Deprecated

- `source` on `Fundamentals`. Removed in 1.0.0.

## [0.1.0] - 2026-12-13

### Added

- First release: an async client for the SentiSense API covering stocks (including the trailing
  and forward P/E from `stocks().fundamentals_pe()`), documents and stories, entity metrics, news
  signals, the SentiSense Rating, insights, insider trades, congressional trades, 13F holdings and
  flows, analyst ratings, earnings and the earnings calendar, options, ETFs, the screener, Market
  Mood, the market summary, indexes, trackers and the ontology.
- Typed response models, including `StoryDetail`, `HistoricalRevenue` and `InstitutionDetail`,
  that keep unknown fields in `extra`, and the preview envelope `PreviewResponse<T>` for
  endpoints that shorten their answer on the free plan.
- `client.health()` checks the connection and the key with one request and never returns an
  error.
- Retries for the per-minute `429`, server errors, dropped connections and timeouts that honour
  `Retry-After`, and a wait-and-retry for deep chart history (HTTP 202).
- One `Error` type carrying the HTTP status and the API's error code, with `Error::Network` for
  failures with no HTTP response, whose `code()` names the cause (`"timeout"`, `"ENOTFOUND"`,
  `"ECONNREFUSED"`, ...).
- A `Transport` trait for plugging in another HTTP stack.
- Requires Rust 1.88 or newer.
