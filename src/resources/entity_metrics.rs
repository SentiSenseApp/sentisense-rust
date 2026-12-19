//! `client.entity_metrics()`.

use crate::client::Client;
use crate::error::Result;
#[allow(unused_imports)]
use crate::request::{path, Query};
#[allow(unused_imports)]
use crate::types::*;

/// Reached with `client.entity_metrics()`. API docs: <https://sentisense.ai/docs/api/metrics/>
#[derive(Debug, Clone, Copy)]
pub struct EntityMetrics<'a> {
    client: &'a Client,
}

impl<'a> EntityMetrics<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Get time-series metric data for an entity using the v2 Serving Metrics API.
    ///
    /// `GET /api/v2/metrics/entity/{symbol}/metric/{metricType}`
    ///
    /// - `symbol`: Ticker symbol (e.g. "AAPL") or entity urlSlug (e.g. "Nancy-Pelosi", case-insensitive; discover slugs via stocks().entities()).
    /// - `options`: Metric type and optional time range / resolution. The App Store metrics (`app_review_count`, `app_rating`, `app_all_ratings_count`, `app_all_ratings_avg`) apply to product entities with a tracked app, so pass an entity slug such as "Instagram", not a ticker.
    pub async fn metrics(
        self,
        symbol: &str,
        options: impl Into<Option<MetricsOptions>>,
    ) -> Result<Vec<ServingMetric>> {
        let options: Option<MetricsOptions> = options.into();
        let metric_type = options
            .as_ref()
            .and_then(|o| o.metric_type.clone())
            .unwrap_or_else(|| "sentiment".to_owned());
        let path = path(
            "/api/v2/metrics/entity/{}/metric/{}",
            &[("symbol", symbol), ("metricType", &metric_type)],
        )?;
        let mut qs = Query::new();
        qs.push_options_except(options.as_ref(), &["metricType"])?;
        self.client.get_list(&path, qs.pairs()).await
    }

    /// Get a metric broken down by dimension (default dimension: source).
    ///
    /// `valueType` on the response says what each number in `distribution` is. For a count metric
    /// such as `"mentions"` it is `"SHARE_PERCENT"`: each source's percentage share of the total,
    /// summing to about 100. For `"sentiment"` it is `"MEAN"`: each source's mean polarity over the
    /// window, in [-1, 1]. `"sentisense_score"` has no per-source split and answers with an empty
    /// distribution.
    ///
    /// `GET /api/v2/metrics/entity/{symbol}/distribution/{metricType}`
    ///
    /// - `symbol`: Ticker symbol (e.g. "AAPL") or entity urlSlug.
    /// - `metric_type`: The metric to break down (e.g. "mentions" or "sentiment").
    /// - `options`: Optional dimension, and an optional window as `startTime` / `endTime` in epoch milliseconds. Without a window the API uses the last 7 days.
    pub async fn distribution(
        self,
        symbol: &str,
        metric_type: &str,
        options: impl Into<Option<MetricDistributionOptions>>,
    ) -> Result<MetricDistribution> {
        let options: Option<MetricDistributionOptions> = options.into();
        let path = path(
            "/api/v2/metrics/entity/{}/distribution/{}",
            &[("symbol", symbol), ("metricType", metric_type)],
        )?;
        let mut qs = Query::new();
        let dimension = options
            .as_ref()
            .and_then(|o| o.dimension.clone())
            .unwrap_or_else(|| "source".to_owned());
        qs.push("dimension", dimension);
        qs.push_options_except(options.as_ref(), &["dimension"])?;
        self.client.get(&path, qs.pairs()).await
    }

    /// List the slices the API reports for one entity's metric.
    ///
    /// Today it returns only the entity's own type marker, `[{ dimension: "type", values:
    /// ["root"] }]`, for every entity and metric. It does not list `"source"` or `"publisher"`,
    /// which `distribution()` accepts, so it cannot tell you what a metric breaks down by. To
    /// break a metric down by source, pass `"source"` to `distribution()` directly.
    ///
    /// Returns a plain array. Available on every tier; each call counts against the monthly quota.
    ///
    /// Fails with [`Error::InvalidRequest`](crate::Error::InvalidRequest) before any request when
    /// `symbol` or `metric_type` is empty, whitespace only, `"."` or `".."`.
    ///
    /// `GET /api/v2/metrics/entity/{symbol}/metric/{metricType}/slices`
    ///
    /// - `symbol`: Ticker symbol (e.g. "AAPL") or entity urlSlug (e.g. "Nancy-Pelosi").
    /// - `metric_type`: The metric to look up (e.g. "mentions").
    pub async fn slices(self, symbol: &str, metric_type: &str) -> Result<Vec<MetricSlice>> {
        let path = path(
            "/api/v2/metrics/entity/{}/metric/{}/slices",
            &[("symbol", symbol), ("metricType", metric_type)],
        )?;
        let qs = Query::new();
        self.client.get_list(&path, qs.pairs()).await
    }

    /// Get the mean of a metric per source, publisher or type over a window.
    ///
    /// Returns a map of dimension value to mean, e.g. `{"News": 0.42, "Reddit": -0.05}`. For
    /// `"sentiment"` by `"source"` each value is that source's average polarity in [-1, 1], the
    /// mean of its daily readings with each day counting once: the same numbers
    /// `distribution(symbol, "sentiment", None)` returns. Set `weighting` to `"mentions"` to weight
    /// each day by its mentions instead, so each mention counts once (sentiment only); values with
    /// fewer than 10 mentions in the window are then left out. A window with no data returns an
    /// empty map.
    ///
    /// Available on every tier; each call counts against the monthly quota.
    ///
    /// Fails with [`Error::InvalidRequest`](crate::Error::InvalidRequest) before any request when
    /// `symbol`, `metric_type` or `dimension` is empty, whitespace only, `"."` or `".."`.
    ///
    /// `GET /api/v2/metrics/entity/{symbol}/metric/{metricType}/mean-by/{dimension}`
    ///
    /// - `symbol`: Ticker symbol (e.g. "AAPL") or entity urlSlug (e.g. "Nancy-Pelosi").
    /// - `metric_type`: The metric to average (e.g. "sentiment").
    /// - `dimension`: What to group by: `"source"`, `"publisher"` or `"type"`.
    /// - `options`: Optional window as `start_time` / `end_time` in epoch milliseconds (the API defaults to the last 7 days), and `weighting`.
    pub async fn mean_by(
        self,
        symbol: &str,
        metric_type: &str,
        dimension: &str,
        options: impl Into<Option<MetricMeanByOptions>>,
    ) -> Result<std::collections::HashMap<String, f64>> {
        let options: Option<MetricMeanByOptions> = options.into();
        let path = path(
            "/api/v2/metrics/entity/{}/metric/{}/mean-by/{}",
            &[
                ("symbol", symbol),
                ("metricType", metric_type),
                ("dimension", dimension),
            ],
        )?;
        let mut qs = Query::new();
        qs.push_options_except(options.as_ref(), &[])?;
        self.client
            .get::<crate::de::ResponseMap<f64>>(&path, qs.pairs())
            .await
            .map(|map| map.0)
    }

    /// Get the weekly baselines for one entity's metric: a historical baseline (the entity
    /// against its own past) and a peer baseline (against comparable entities).
    ///
    /// `baselines` holds the types that have been computed, keyed `"HISTORICAL_WEEKLY"` and
    /// `"PEER_WEEKLY"`; `available_baselines` lists those keys. Read the units note on
    /// [`MetricBaselineWeek`] before comparing a baseline with a daily reading: the baseline
    /// values are means over stored rows, not the daily series' unit.
    ///
    /// Available on every tier; each call counts against the monthly quota.
    ///
    /// Fails with [`Error::InvalidRequest`](crate::Error::InvalidRequest) before any request when
    /// `symbol` or `metric_type` is empty, whitespace only, `"."` or `".."`.
    ///
    /// `GET /api/v2/metrics/entity/{symbol}/baselines/{metricType}`
    ///
    /// - `symbol`: Ticker symbol (e.g. "AAPL") or entity urlSlug (e.g. "Tim-Cook").
    /// - `metric_type`: The metric (e.g. "sentiment" or "mentions").
    pub async fn baselines(self, symbol: &str, metric_type: &str) -> Result<MetricBaselines> {
        let path = path(
            "/api/v2/metrics/entity/{}/baselines/{}",
            &[("symbol", symbol), ("metricType", metric_type)],
        )?;
        let qs = Query::new();
        self.client.get(&path, qs.pairs()).await
    }
}
