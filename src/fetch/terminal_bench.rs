//! Terminal-Bench 4.1 leaderboard via the Harbor API. Live-only: there is no
//! published snapshot to fall back to, so failures surface as errors rather
//! than stale-gen data. (4.1 replaced 4.0 as the official board when AA's
//! v5.0.2 index regraded on it — 2026-11-25 — and this fetch moved with it,
//! the same way 3.0 was retired for 4.0 in 0.32.0. The 4-0-0 board is still
//! served but its population froze at the previous generation.)

use anyhow::{Result, anyhow};
use reqwest::blocking::Client;
use serde_json::Value;

use super::http::fetch_json_post;
use super::parse::{json_shape, number_value};
use crate::model_id::normalize;
use crate::types::{Benchmark, BenchmarkKind, TERMINAL_BENCH_4_LEADERBOARD, score_benchmark};

pub(crate) const TERMINAL_BENCH_HARBOR_URL: &str =
    "https://ofhuhcpkvzjlejydnvyd.supabase.co/functions/v1/leaderboard-read";
pub(crate) const TERMINAL_BENCH_PACKAGE: &str = "terminal-bench/terminal-bench";

/// Terminal-Bench 4.1: live Harbor leaderboard only. Like 4.0 there is no
/// published snapshot to fall back to, so failures surface as errors rather
/// than stale-gen data.
pub(crate) fn fetch_terminal_bench_4(client: &Client) -> Result<Vec<Benchmark>> {
    let rows = fetch_terminal_bench_version(client, TERMINAL_BENCH_4_LEADERBOARD, "4.1")
        .and_then(|value| parse_terminal_bench_harbor(&value))?;
    if rows.is_empty() {
        return Err(anyhow!(
            "Terminal-Bench 4.1 Harbor leaderboard contained no usable rows"
        ));
    }
    Ok(rows)
}

pub(crate) fn fetch_terminal_bench_version(
    client: &Client,
    leaderboard: &str,
    version_label: &str,
) -> Result<Value> {
    fetch_json_post(
        client,
        TERMINAL_BENCH_HARBOR_URL,
        &serde_json::json!({
            "package": TERMINAL_BENCH_PACKAGE,
            "name": leaderboard,
        }),
        &format!("Terminal-Bench {version_label} Harbor"),
    )
}

pub(crate) fn parse_terminal_bench_harbor(root: &Value) -> Result<Vec<Benchmark>> {
    let rows = root
        .get("rows")
        .and_then(Value::as_array)
        .or_else(|| {
            root.get("leaderboard")
                .and_then(|v| v.get("rows"))
                .and_then(Value::as_array)
        })
        .ok_or_else(|| {
            anyhow!(
                "Terminal-Bench Harbor JSON has no rows array; shape: {}",
                json_shape(root)
            )
        })?;

    let mut out = Vec::new();
    for row in rows {
        let status = row
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("display");
        if !status.eq_ignore_ascii_case("display") && !status.eq_ignore_ascii_case("hide") {
            continue;
        }
        let metadata = row.get("metadata").and_then(Value::as_object);
        let metrics = row.get("metrics").and_then(Value::as_object);
        let (Some(metadata), Some(metrics)) = (metadata, metrics) else {
            continue;
        };
        let Some(model) = metadata
            .get("model_display")
            .and_then(leaderboard_display_label)
            .or_else(|| metadata.get("model").and_then(leaderboard_display_label))
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let Some(score) = metrics.get("accuracy").and_then(number_value) else {
            continue;
        };
        if !score.is_finite() {
            continue;
        }
        let agent = metadata
            .get("agent_display")
            .and_then(leaderboard_display_label)
            .or_else(|| metadata.get("agent").and_then(leaderboard_display_label))
            .unwrap_or_default();
        let effort = metadata
            .get("reasoning_effort")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_owned();
        let model = strip_provider_prefix(&model);
        let kind = if normalize(&agent).contains("mini swe agent") {
            BenchmarkKind::Model
        } else {
            BenchmarkKind::ModelAgent
        };
        let detail = if !agent.is_empty() && !effort.is_empty() {
            format!("{model} [{agent} · {effort}]")
        } else if !agent.is_empty() {
            format!("{model} [{agent}]")
        } else {
            model.clone()
        };
        let mut b = score_benchmark(
            model.clone(),
            score,
            (!agent.is_empty()).then_some(agent),
            (!effort.is_empty()).then_some(effort),
            kind,
        );
        b.slug = model;
        b.name = detail;
        let total_tokens = metrics
            .get("total_tokens")
            .and_then(number_value)
            .or_else(|| {
                let uncached = metrics
                    .get("uncached_input_tokens")
                    .and_then(number_value)
                    .unwrap_or(0.0);
                let cached = metrics
                    .get("cached_input_tokens")
                    .and_then(number_value)
                    .unwrap_or(0.0);
                let output = metrics
                    .get("output_tokens")
                    .and_then(number_value)
                    .unwrap_or(0.0);
                let total = uncached + cached + output;
                (total > 0.0).then_some(total)
            });
        // 4.x publishes n_trials at the row top level and inside metrics;
        // some rows only carry the metrics copy. A top-level `null` must not
        // defeat that fallback: `and_then` before `or_else` so a JSON null
        // reads as absent instead of winning the slot.
        let n_trials = row
            .get("n_trials")
            .and_then(number_value)
            .or_else(|| metrics.get("n_trials").and_then(number_value));
        if let (Some(total_tokens), Some(n_trials)) = (total_tokens, n_trials)
            && total_tokens.is_finite()
            && total_tokens > 0.0
            && n_trials.is_finite()
            && n_trials > 0.0
        {
            b.tokens_per_task = Some(total_tokens / n_trials);
            b.token_profile = Some("Terminal-Bench total tokens ÷ trials".to_owned());
        }
        out.push(b);
    }
    super::parse::sort_rows_by_score_desc(&mut out);
    Ok(out)
}

pub(crate) fn leaderboard_display_label(value: &Value) -> Option<String> {
    if let Some(s) = value.as_str() {
        return Some(s.to_owned());
    }
    value
        .as_object()
        .and_then(|obj| obj.get("label"))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn strip_provider_prefix(model: &str) -> String {
    model
        .rsplit_once('/')
        .map(|(_, tail)| tail)
        .unwrap_or(model)
        .replace('-', " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_bench_preserves_agent_rows_and_hidden_valid_runs() {
        let v = serde_json::json!({"rows": [
            {"status":"display","metadata":{"model_display":{"label":"GPT-5.6 Sol"},"agent_display":{"label":"[CC]"},"reasoning_effort":"max"},"metrics":{"accuracy":51.82,"total_tokens":6527147637i64,"n_trials":330},"n_trials":330},
            {"status":"hide","metadata":{"model_display":{"label":"GPT-5.6 Sol"},"agent_display":{"label":"mini-SWE-agent"},"reasoning_effort":"max"},"metrics":{"accuracy":34.59}}
        ]});
        let rows = parse_terminal_bench_harbor(&v).unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(
            |row| row.kind == BenchmarkKind::ModelAgent && row.agent.as_deref() == Some("[CC]")
        ));
        assert!(rows.iter().any(|row| row.kind == BenchmarkKind::Model
            && row.agent.as_deref() == Some("mini-SWE-agent")));
        // 4.x publishes n_trials both inside metrics and at the row top level;
        // the tokens-per-task estimate uses it either way.
        let row = rows.first().unwrap();
        assert!((row.tokens_per_task.unwrap() - 6527147637f64 / 330.0).abs() < 1e-6);
    }

    #[test]
    fn n_trials_falls_back_to_the_metrics_copy() {
        // Rows that publish n_trials only inside metrics must still yield a
        // tokens-per-task estimate.
        let v = serde_json::json!({"rows": [
            {"status":"display","metadata":{"model_display":{"label":"GPT-5.6 Sol"},"agent_display":{"label":"[CC]"}},"metrics":{"accuracy":50.0,"total_tokens":1_000_000,"n_trials":100}}
        ]});
        let rows = parse_terminal_bench_harbor(&v).unwrap();
        assert_eq!(rows.len(), 1);
        assert!((rows[0].tokens_per_task.unwrap() - 10_000.0).abs() < 1e-9);
    }

    #[test]
    fn null_top_level_n_trials_still_falls_back_to_metrics() {
        // A top-level JSON `null` must read as absent, not as a present
        // value that defeats the fallback: the metrics copy still yields
        // the tokens-per-task estimate.
        let v = serde_json::json!({"rows": [
            {"status":"display","metadata":{"model_display":{"label":"GPT-5.6 Sol"},"agent_display":{"label":"[CC]"}},"n_trials":null,"metrics":{"accuracy":50.0,"total_tokens":1_000_000,"n_trials":100}}
        ]});
        let rows = parse_terminal_bench_harbor(&v).unwrap();
        assert_eq!(rows.len(), 1);
        assert!((rows[0].tokens_per_task.unwrap() - 10_000.0).abs() < 1e-9);
    }
}
