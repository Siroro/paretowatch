//! Disk cache for per-model route analytics (Provider Performance API).
//! Breakdowns are fetched on demand — when a model is selected somewhere the
//! user can see its providers — and persist here so a restart starts from
//! the previous session's rows instead of refetching every model that was
//! ever looked at. The slow background refresh replaces them in place.
//!
//! Best-effort like the benchmark cache: any read error (missing, corrupt,
//! version drift) is ignored — the app falls back to on-demand fetches — and
//! any write error is swallowed, because stale route numbers cost nothing
//! next to a dead app.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::persist::{cache_file, load_versioned, save_versioned};
use crate::types::ModelPerformance;

const CACHE_VERSION: u32 = 1;

/// Rows the cache keeps: without a cap, every model ever hovered would hold
/// a persisted row (and a six-hour background refresh) forever. Past the
/// cap, saves evict the rows with the oldest `fetched_at` — a row's fetch
/// doubles as its last-use stamp, since rows are only refetched when a view
/// actually uses them.
const MAX_ROWS: usize = 500;

#[derive(Serialize, Deserialize)]
struct CacheFile {
    version: u32,
    /// UTC timestamp of the last successful save, for status display.
    saved_at: String,
    /// Normalized model id → last provider breakdown.
    rows: HashMap<String, ModelPerformance>,
}

pub(crate) fn cache_path() -> PathBuf {
    cache_file("performance.json")
}

/// Load the cached route analytics. Returns the per-model rows plus the save
/// timestamp; `None` on any problem so callers fall back to fresh fetches.
pub(crate) fn load_performance_cache() -> Option<(HashMap<String, ModelPerformance>, String)> {
    load_performance_cache_at(&cache_path())
}

/// Path-taking form. The tests use it so they never read or write the live
/// cache: `cargo test` beside an installed app would otherwise delete its
/// route analytics, which is exactly what happened before this split
/// (2026-12-02).
fn load_performance_cache_at(path: &Path) -> Option<(HashMap<String, ModelPerformance>, String)> {
    let file: CacheFile = load_versioned(path, |f: &CacheFile| {
        f.version == CACHE_VERSION && !f.rows.is_empty()
    })?;
    Some((file.rows, file.saved_at))
}

/// Evict the least-recently-fetched rows past [`MAX_ROWS`] so the map (and
/// the file it is saved to) cannot grow without bound.
fn prune_lru(rows: &mut HashMap<String, ModelPerformance>) {
    if rows.len() <= MAX_ROWS {
        return;
    }
    let mut by_age: Vec<(String, chrono::DateTime<chrono::Utc>)> = rows
        .iter()
        .map(|(key, row)| (key.clone(), row.fetched_at))
        .collect();
    by_age.sort_unstable_by_key(|(_, fetched_at)| *fetched_at);
    let evict = by_age.len() - MAX_ROWS;
    for (key, _) in by_age.into_iter().take(evict) {
        rows.remove(&key);
    }
}

/// Persist the current rows, pruning past [`MAX_ROWS`] first so the cap
/// holds on disk and in memory alike. Atomic (temp file + rename) so a
/// crash mid-write can never leave a truncated cache behind.
pub(crate) fn save_performance_cache(rows: &mut HashMap<String, ModelPerformance>) {
    save_performance_cache_at(&cache_path(), rows);
}

/// Path-taking form; see [`load_performance_cache_at`].
fn save_performance_cache_at(path: &Path, rows: &mut HashMap<String, ModelPerformance>) {
    prune_lru(rows);
    save_versioned(path, |saved_at| CacheFile {
        version: CACHE_VERSION,
        saved_at,
        rows: rows.clone(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fetch::performance::performance_key;
    use crate::types::ProviderPerformance;
    use chrono::{Duration, Utc};

    fn sample_rows() -> HashMap<String, ModelPerformance> {
        let mut rows = HashMap::new();
        rows.insert(
            performance_key("gpt-5.4"),
            ModelPerformance {
                model: "gpt-5.4".into(),
                fetched_at: Utc::now() - Duration::hours(2),
                providers: vec![ProviderPerformance {
                    requests: Some(2757),
                    tps_p50: Some(73.3),
                    ttft_p50_ms: Some(916.0),
                    uptime_pct: Some(99.2),
                    ..empty_provider("openai")
                }],
            },
        );
        rows
    }

    fn empty_provider(name: &str) -> ProviderPerformance {
        ProviderPerformance {
            provider: name.to_owned(),
            requests: None,
            failures: None,
            sellers: None,
            uptime_pct: None,
            avg_latency_ms: None,
            p50_latency_ms: None,
            p95_latency_ms: None,
            ttft_p50_ms: None,
            ttft_p90_ms: None,
            ttft_samples: None,
            tps_p50: None,
            tps_samples: None,
        }
    }

    fn temp_cache_path() -> PathBuf {
        std::env::temp_dir()
            .join("paretowatch-performance-cache-tests")
            .join(format!("performance-{}.json", std::process::id()))
    }

    #[test]
    fn cache_round_trips_and_tolerates_corruption() {
        // Temp-backed on purpose: the live cache path belongs to the running
        // app, and this test deletes the file it touches.
        let path = temp_cache_path();
        let _ = std::fs::remove_file(&path);
        let mut rows = sample_rows();
        save_performance_cache_at(&path, &mut rows);
        let (loaded, saved_at) = load_performance_cache_at(&path).expect("cache loads after save");
        let row = loaded.get(&performance_key("gpt-5.4")).unwrap();
        assert_eq!(row.provider("openai").unwrap().tps_p50, Some(73.3));
        assert_eq!(row.provider("openai").unwrap().uptime_pct, Some(99.2));
        assert!(!saved_at.is_empty());
        // A corrupt file is ignored rather than fatal.
        std::fs::write(&path, b"not json at all").unwrap();
        assert!(load_performance_cache_at(&path).is_none());
        // So is a missing one.
        let _ = std::fs::remove_file(&path);
        assert!(load_performance_cache_at(&path).is_none());
    }

    #[test]
    fn prune_evicts_oldest_fetched_past_the_cap() {
        let build = |count: usize| {
            (0..count)
                .map(|i| {
                    (
                        format!("model-{i}"),
                        ModelPerformance {
                            model: format!("model-{i}"),
                            // Higher index = fetched longer ago (older).
                            fetched_at: Utc::now() - Duration::hours(i as i64 + 1),
                            providers: Vec::new(),
                        },
                    )
                })
                .collect::<HashMap<String, ModelPerformance>>()
        };
        let mut rows = build(MAX_ROWS + 5);
        prune_lru(&mut rows);
        assert_eq!(rows.len(), MAX_ROWS, "cap enforced");
        // The five oldest rows (the highest indexes) are evicted first.
        assert!(!rows.contains_key(&format!("model-{}", MAX_ROWS + 4)));
        assert!(!rows.contains_key(&format!("model-{}", MAX_ROWS)));
        assert!(rows.contains_key(&format!("model-{}", MAX_ROWS - 1)));
        assert!(rows.contains_key("model-0"));
        // At the cap the prune is a no-op.
        prune_lru(&mut rows);
        assert_eq!(rows.len(), MAX_ROWS);
    }
}
