//! Live-source validation: fetch every benchmark board from its real
//! upstream and check the parse still produces sane rows. These tests hit
//! the network, so they are `#[ignore]`d out of normal `cargo test` runs —
//! run them on demand with:
//!
//! ```text
//! cargo test live_ -- --ignored --nocapture --test-threads 4
//! ```
//!
//! Beyond "the fetch succeeded", each check enforces what actually breaks
//! in practice: rows are non-empty, scores are finite and inside the board's
//! plausible scale (percent boards 0–100, Elo boards 500–3000), and the AA
//! boards' values are reconciled against the payload objects their pages
//! embed. (The last board with a silent bundled fallback, SWE-rebench, was
//! retired in 0.32.0 once its task window froze mid-2026.)

use std::time::Duration;

use reqwest::blocking::Client;

use super::aa_index::fetch_aa_index_and_speed;
use super::http::fetch_text;
use super::parse::{collapse_whitespace, strip_html_tags};
use super::prices::fetch_prices;
use crate::types::Benchmark;

/// Same client shape the worker uses, with a little more headroom for slow
/// board pages under a test run.
fn validation_client() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent(concat!("ParetoWatch/", env!("CARGO_PKG_VERSION")))
        .build()
        .expect("HTTP client")
}

/// Assert a board's rows exist and sit in the board's plausible score range,
/// printing the podium so a human can eyeball the numbers themselves.
fn validate_board(label: &str, rows: &[Benchmark], min_rows: usize, lo: f64, hi: f64) {
    assert!(
        rows.len() >= min_rows,
        "{label}: only {} rows, expected at least {min_rows}",
        rows.len()
    );
    let mut podium: Vec<&Benchmark> = rows.iter().collect();
    podium.sort_by(|a, b| {
        b.agentic_coding
            .or(b.overall)
            .unwrap_or(f64::NEG_INFINITY)
            .total_cmp(&a.agentic_coding.or(a.overall).unwrap_or(f64::NEG_INFINITY))
    });
    println!("{label}: {} rows", rows.len());
    for row in podium.iter().take(3) {
        println!(
            "  {:>8.2}  {}",
            row.agentic_coding.or(row.overall).unwrap_or(f64::NAN),
            row.name
        );
    }
    for row in rows {
        for score in [row.overall, row.coding, row.agentic_coding]
            .into_iter()
            .flatten()
        {
            assert!(
                score.is_finite(),
                "{label}: non-finite score on row {:?}",
                row.name
            );
            assert!(
                (lo..=hi).contains(&score),
                "{label}: score {score} outside {lo}..={hi} on row {:?}",
                row.name
            );
        }
    }
}

#[test]
#[ignore = "fetches live upstreams"]
fn live_aa_intelligence_index_and_speed() {
    let client = validation_client();
    let (index, speed) = fetch_aa_index_and_speed(&client);

    let rows = index.expect("AA Intelligence Index fetch failed");
    validate_board("AA Intelligence Index", &rows, 30, 0.0, 100.0);
    // A failed fetch now surfaces as Err, so reaching here proves the live
    // page parsed: overlay re-tags matched rows "live" (UTC dates, matching
    // the provenance tag).
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let live_rows = rows
        .iter()
        .filter(|row| row.name.contains(&format!("live {today}")))
        .count();
    assert!(
        live_rows >= 10,
        "only {live_rows} rows carry today's live tag — the page parse failed \
         and the bundled snapshot was returned unchanged"
    );
    println!("AA Intelligence Index: {live_rows} rows re-tagged live today");

    let speed = speed.expect("AA standardized-speed parse failed");
    assert!(
        !speed.entries.is_empty(),
        "AA speed snapshot carried no entries"
    );
    let with_tps = speed
        .entries
        .iter()
        .filter(|e| e.median_tps.is_some_and(|v| v > 0.0))
        .count();
    println!(
        "AA standardized speed: {} entries, {with_tps} with median tok/s",
        speed.entries.len()
    );
    assert!(
        with_tps >= 10,
        "only {with_tps} AA speed entries carry a median tok/s"
    );
    for entry in &speed.entries {
        for value in [entry.median_tps, entry.median_ttft_s, entry.median_e2e_s]
            .into_iter()
            .flatten()
        {
            assert!(
                value.is_finite() && value >= 0.0,
                "AA speed entry {:?} carries a negative or non-finite telemetry value ({value})",
                entry.name
            );
        }
    }
}

/// AA-3D correctness check: the page server-renders its leaderboard as an
/// HTML table AND embeds the same board as RSC objects. The app reads the
/// payload objects (nearest-preceding-name attribution, integer-only elo),
/// so parse the table independently and demand every family's Elo — and the
/// best-variant effort it was read at — agree with the payload parse.
#[test]
#[ignore = "fetches live upstreams"]
fn live_aa_3d_elo_matches_server_table() {
    use crate::fetch::aa_evals::parse_aa_3d;
    use crate::fetch::aa_names::{alias_display_name, split_aa_display_name};
    use crate::model_id::benchmark_model_key;
    use std::collections::BTreeMap;

    let client = validation_client();
    let html = fetch_text(&client, crate::types::AA_3D_URL, "AA-3D leaderboard page")
        .expect("AA-3D page fetch failed");

    // Ground truth: the server-rendered table (rank | range | model | elo±CI).
    let tr = regex::Regex::new(r"(?s)<tr[^>]*>(.*?)</tr>").expect("tr regex");
    let td = regex::Regex::new(r"(?s)<td[^>]*>(.*?)</td>").expect("td regex");
    let mut table_rows = 0usize;
    // family key -> (best elo, effort of the best variant, display base)
    let mut table_best: BTreeMap<String, (f64, Option<String>, String)> = BTreeMap::new();
    for row_html in tr
        .captures_iter(&html)
        .map(|m| m.extract::<1>().1[0].to_string())
    {
        let cells: Vec<String> = td
            .captures_iter(&row_html)
            .map(|c| collapse_whitespace(&strip_html_tags(c.extract::<1>().1[0])))
            .collect();
        if cells.len() < 4 {
            continue;
        }
        let Some(elo) = cells[3]
            .split(['±', ' '])
            .next()
            .and_then(|v| v.parse::<f64>().ok())
        else {
            continue;
        };
        let (base, effort) = split_aa_display_name(&cells[2]);
        let base = alias_display_name(&base).to_owned();
        let key = benchmark_model_key(&base);
        if key.is_empty() || !(500.0..=3000.0).contains(&elo) {
            continue;
        }
        table_rows += 1;
        let replace = table_best.get(&key).is_none_or(|(old, _, _)| elo > *old);
        if replace {
            table_best.insert(key, (elo, effort, base));
        }
    }
    assert!(
        table_rows >= 20,
        "AA-3D table parse found only {table_rows} scored rows — table markup changed?"
    );

    // The app's payload parse, folded to one row per family (best variant).
    let parsed = parse_aa_3d(&html);
    let mut parsed_best: BTreeMap<String, (f64, Option<String>)> = BTreeMap::new();
    for row in &parsed {
        let key = benchmark_model_key(&row.slug);
        assert!(!key.is_empty(), "AA-3D row {:?} keyed empty", row.slug);
        let score = row.agentic_coding.expect("AA-3D row carries a score");
        let replace = parsed_best.get(&key).is_none_or(|(old, _)| score > *old);
        if replace {
            parsed_best.insert(key, (score, row.reasoning_effort.clone()));
        }
    }

    println!(
        "AA-3D: {table_rows} table rows, {} families; payload parse: {} rows, {} families",
        table_best.len(),
        parsed.len(),
        parsed_best.len()
    );
    for (key, (table_elo, table_effort, base)) in &table_best {
        match parsed_best.get(key) {
            Some((parsed_elo, parsed_effort)) => {
                println!(
                    "  {base:<34} table {table_elo:>5} ({}) · payload {parsed_elo:>5} ({})",
                    table_effort.as_deref().unwrap_or("-"),
                    parsed_effort.as_deref().unwrap_or("-")
                );
                // The table displays rounded integers; since AA's 2026-11
                // cycle the payload carries decimal Elo, so the two parses
                // agree when the payload rounds to the table's display.
                assert!(
                    (parsed_elo - table_elo).abs() <= 0.5,
                    "AA-3D Elo mismatch for {base}: payload says {parsed_elo}, table displays {table_elo}"
                );
            }
            None => panic!(
                "AA-3D family {base} is in the server table at {table_elo} but the payload parse missed it"
            ),
        }
    }
    for (key, (parsed_elo, _)) in &parsed_best {
        assert!(
            table_best.contains_key(key),
            "AA-3D payload parse produced a family the server table does not list (key {key}, elo {parsed_elo}) — likely captured another board's elo"
        );
    }
}

/// Full AA reconciliation: every AA board the app serves, re-derived from
/// channels independent of the app's parsers and compared family by family.
///
/// - Intelligence Index v5 + standardized speed: the models leaderboard's
///   server-rendered table (integer index, tok/s, TTFT per variant) vs the
///   app's live-overlay rows and speed snapshot, both folded with the app's
///   own variant-preference rules.
/// - AA-Briefcase / AutomationBench-AA / AA-3D: object-scoped payload fields
///   (`briefcaseElo` / `automationBenchPartialScore` / `aa3dElo` inside each
///   model object) vs the app's stream-attribution parses — two different
///   extraction methods over the same data must agree on every family.
#[test]
#[ignore = "fetches live upstreams"]
fn live_aa_boards_reconcile_with_published_values() {
    use crate::fetch::aa_evals::{parse_aa_3d, parse_aa_briefcase, parse_automationbench_aa};
    use crate::fetch::aa_names::{classify_aa_name, variant_preference};
    use crate::model_id::benchmark_model_key;
    use crate::types::AaSpeedSnapshot;
    use std::collections::BTreeMap;

    let client = validation_client();
    let tr = regex::Regex::new(r"(?s)<tr[^>]*>(.*?)</tr>").expect("tr regex");
    let td = regex::Regex::new(r"(?s)<td[^>]*>(.*?)</td>").expect("td regex");
    let table = |html: &str| -> Vec<Vec<String>> {
        tr.captures_iter(html)
            .map(|m| m.extract::<1>().1[0].to_string())
            .map(|row_html| {
                td.captures_iter(&row_html)
                    .map(|c| collapse_whitespace(&strip_html_tags(c.extract::<1>().1[0])))
                    .collect::<Vec<_>>()
            })
            .filter(|cells| cells.len() >= 4)
            .collect()
    };

    // ------------------------------------------------------------------
    // A. Intelligence Index v5: leaderboard table vs the app's overlay rows.
    // ------------------------------------------------------------------
    let models_html = fetch_text(
        &client,
        "https://artificialanalysis.ai/leaderboards/models",
        "AA models leaderboard",
    )
    .expect("models leaderboard fetch failed");

    // family key -> (index value, preference rank of the variant read, name)
    let mut table_index: BTreeMap<String, (f64, usize, String)> = BTreeMap::new();
    // (family key, effort, non-reasoning) -> (time-per-task min, first-answer
    // s) — the v5.0.2 table lists ONE row per family (its displayed variant),
    // so speed reconciles per variant, not per fold. The "Speed" header is a
    // column group: cells[3] is time-per-task (minutes), cells[4] is the
    // first-answer-token seconds the app's speed snapshot continues.
    // (SpeedVariant/SpeedValues are defined at the payload extraction below;
    // both maps share the shape.)
    let mut table_speed: BTreeMap<SpeedVariant, SpeedValues> = BTreeMap::new();
    for cells in table(&models_html) {
        let Some((key, name, effort, non_reasoning)) = classify_aa_name(&cells[0]) else {
            continue;
        };
        if key.is_empty() {
            continue;
        }
        // The v5.0.2 server table (2026-11) reshuffled its columns: the
        // model name is cells[0], then Intelligence, Price, Speed, Latency
        // (first-answer token), Features. The old layout carried
        // Intelligence at index 3, which now reads the Speed column and
        // mismatched nearly every family.
        if let Ok(value) = cells[1].trim().parse::<f64>()
            && (0.0..=100.0).contains(&value)
        {
            let rank = variant_preference(effort.as_deref(), non_reasoning);
            if table_index.get(&key).is_none_or(|(_, old, _)| rank > *old) {
                table_index.insert(key.clone(), (value, rank, name.clone()));
            }
        }
        let parse_cell = |raw: &str, lo: f64, hi: f64| -> Option<f64> {
            raw.trim()
                .parse::<f64>()
                .ok()
                .filter(|v| (lo..=hi).contains(v))
        };
        let time_per_task_min = parse_cell(&cells[3], 0.0, 3000.0);
        let first_answer_s = parse_cell(&cells[4], 0.0, 100000.0);
        if time_per_task_min.is_some() || first_answer_s.is_some() {
            table_speed.insert(
                (key, effort, non_reasoning),
                (time_per_task_min, first_answer_s),
            );
        }
    }
    println!("index table: {} scored families", table_index.len());

    let (index_rows, speed_result) = fetch_aa_index_and_speed(&client);
    let index_rows = index_rows.expect("AA index fetch failed");
    let mut mismatches = 0;
    let mut bundled = 0;
    let mut checked = 0;
    let mut scored_rows: Vec<&Benchmark> =
        index_rows.iter().filter(|r| r.overall.is_some()).collect();
    scored_rows.sort_by(|a, b| {
        b.overall
            .unwrap_or(f64::MIN)
            .total_cmp(&a.overall.unwrap_or(f64::MIN))
    });
    for row in &scored_rows {
        let key = benchmark_model_key(&row.slug);
        let app_value = row.overall.unwrap_or_default();
        match table_index.get(&key) {
            Some((table_value, _, name)) => {
                checked += 1;
                let diff = (app_value - table_value).abs();
                println!(
                    "  index {:<34} app {:>6.2} table {:>5.1} ({}){}",
                    row.slug,
                    app_value,
                    table_value,
                    name,
                    if diff > 0.51 { "  <-- MISMATCH" } else { "" }
                );
                if diff > 0.51 {
                    mismatches += 1;
                }
            }
            None => {
                bundled += 1;
                println!(
                    "  index {:<34} app {:>6.2} (bundled read, not on live table)",
                    row.slug, app_value
                );
            }
        }
    }
    let joined_keys: std::collections::BTreeSet<String> = scored_rows
        .iter()
        .map(|r| benchmark_model_key(&r.slug))
        .collect();
    let unjoined = table_index
        .keys()
        .filter(|k| !joined_keys.contains(*k))
        .count();
    println!(
        "index: {checked} families reconciled, {mismatches} mismatches, {bundled} bundled-only reads, {unjoined} table families the app does not score",
    );
    assert_eq!(
        mismatches, 0,
        "AA Intelligence Index disagrees with the published table"
    );
    assert!(
        checked >= 30,
        "index reconciliation covered only {checked} families"
    );

    // ------------------------------------------------------------------
    // B. Standardized speed, per variant. The v5.0.2 table lists ONE row per
    //    family (its displayed variant), so folding both sides by the
    //    calmest-variant rule no longer pairs them (the table may display a
    //    variant the fold never picks). Two channels instead, over the same
    //    fetch: each table row is reconciled against the payload record of
    //    the SAME (family, effort, non-reasoning) triple, and the app's
    //    folded snapshot entry is reconciled against the payload record of
    //    the variant its calmest-rank fold selects.
    // ------------------------------------------------------------------
    let speed: AaSpeedSnapshot = speed_result.expect("AA speed snapshot parse failed");
    let speed_field = |key: &str| {
        regex::Regex::new(&format!(
            r#"\\?"{key}\\?":(null|-?[0-9]+\.?[0-9]*(?:[eE][+-]?[0-9]+)?)"#
        ))
        .expect("field regex")
    };
    let tps_re = speed_field("outputSpeed");
    let tfa_re = speed_field("timeToFirstAnswerToken");
    let parse_field =
        |raw: &str| -> Option<f64> { (raw != "null").then_some(raw.parse::<f64>().ok()).flatten() };
    let speed_names = crate::fetch::parse::rsc_short_names(&models_html);
    let tps_records: Vec<(usize, Option<f64>)> = tps_re
        .captures_iter(&models_html)
        .map(|c| {
            let caps = c.extract::<1>().1;
            (c.get(0).expect("match").start(), parse_field(caps[0]))
        })
        .collect();
    let tfa_records: Vec<(usize, Option<f64>)> = tfa_re
        .captures_iter(&models_html)
        .map(|c| {
            let caps = c.extract::<1>().1;
            (c.get(0).expect("match").start(), parse_field(caps[0]))
        })
        .collect();
    /// (family key, effort, non-reasoning) → payload speed values.
    type SpeedVariant = (String, Option<String>, bool);
    /// (median tok/s, first-answer seconds).
    type SpeedValues = (Option<f64>, Option<f64>);
    let mut payload_speed: BTreeMap<SpeedVariant, SpeedValues> = BTreeMap::new();
    let mut payload_speed_all: BTreeMap<SpeedVariant, Vec<SpeedValues>> = BTreeMap::new();
    for (idx, (start, tps)) in tps_records.iter().enumerate() {
        let end = tps_records
            .get(idx + 1)
            .map(|(next, _)| *next)
            .unwrap_or(models_html.len());
        let tfa = tfa_records
            .iter()
            .find(|(pos, _)| *pos > *start && *pos < end)
            .and_then(|(_, v)| *v);
        let Some(short) = crate::fetch::parse::short_name_before(&speed_names, *start, None) else {
            continue;
        };
        let Some((key, _, effort, non_reasoning)) = classify_aa_name(short) else {
            continue;
        };
        if key.is_empty() {
            continue;
        }
        // First record wins per variant for the fold comparison, matching
        // the app fold's `rank > *old` keep-first semantics: the payload
        // occasionally carries the same (family, effort) twice (Qwen3 Omni
        // 30B A3B ships two bare records), and the fold rates the one it saw
        // first. Every record is kept for the table comparison, because
        // AA's own table may display either duplicate.
        payload_speed
            .entry((key.clone(), effort.clone(), non_reasoning))
            .or_insert((*tps, tfa));
        payload_speed_all
            .entry((key, effort, non_reasoning))
            .or_default()
            .push((*tps, tfa));
    }
    assert!(
        payload_speed.len() >= 40,
        "per-variant payload speed extraction found only {} records",
        payload_speed.len()
    );

    // Channel 1: every table row's first-answer latency vs the payload
    // records of the same variant — passing when ANY duplicate record
    // matches, because AA's own table may display either (Qwen3 Omni 30B
    // A3B). The table displays two decimals. The table's "Speed" column is
    // Time-per-Task in MINUTES — the header is a column group, and no tok/s
    // column exists — so tok/s reconciles only through channel 2.
    let mut table_checked = 0;
    let mut table_mismatched = 0;
    for (variant, (_, tfa)) in &table_speed {
        let Some(records) = payload_speed_all.get(variant) else {
            continue;
        };
        let Some(t) = tfa else {
            continue;
        };
        table_checked += 1;
        if !records
            .iter()
            .any(|(_, p)| p.is_some_and(|p| (t - p).abs() <= 0.6))
        {
            table_mismatched += 1;
            println!(
                "  speed {variant:?} table ttft {t:.2}s payload {:?}  <-- MISMATCH",
                records.iter().filter_map(|(_, p)| *p).collect::<Vec<_>>()
            );
        }
    }

    // Channel 2: the app's folded entry vs the payload record of the variant
    // its calmest-rank fold selects (same parse fields, so near-exact).
    let mut fold_checked = 0;
    let mut fold_mismatched = 0;
    let mut tps_covered = 0;
    for entry in &speed.entries {
        if entry.median_tps.is_some() {
            tps_covered += 1;
        }
        let mut best: Option<(usize, Option<f64>, Option<f64>)> = None;
        for (variant, values) in &payload_speed {
            if variant.0 != entry.key {
                continue;
            }
            let rank = crate::fetch::aa_speed::speed_variant_rank(variant.1.as_deref(), variant.2);
            if best.is_none_or(|(old, _, _)| rank > old) {
                best = Some((rank, values.0, values.1));
            }
        }
        let Some((_, payload_tps, payload_tfa)) = best else {
            continue;
        };
        if let (Some(app), Some(payload)) = (entry.median_tps, payload_tps) {
            fold_checked += 1;
            if (app - payload).abs() > 1e-6 {
                fold_mismatched += 1;
                println!(
                    "  speed {:<30} app tok/s {app:.2} payload {payload:.2}  <-- MISMATCH",
                    entry.name
                );
            }
        }
        if let (Some(app), Some(payload)) = (entry.median_ttft_s, payload_tfa) {
            fold_checked += 1;
            if (app - payload).abs() > 1e-6 {
                fold_mismatched += 1;
                println!(
                    "  speed {:<30} app ttft {app:.2}s payload {payload:.2}s  <-- MISMATCH",
                    entry.name
                );
            }
        }
    }
    println!(
        "speed: {table_checked} table-vs-payload values reconciled ({table_mismatched} mismatches), \
         {fold_checked} app-fold values reconciled ({fold_mismatched} mismatches), \
         {tps_covered} entries with payload tok/s"
    );
    assert_eq!(
        table_mismatched, 0,
        "AA speed table disagrees with the payload records"
    );
    assert_eq!(
        fold_mismatched, 0,
        "AA speed snapshot disagrees with the payload records"
    );
    assert!(
        table_checked >= 25 && fold_checked >= 25,
        "speed reconciliation covered too little: table {table_checked}, fold {fold_checked}"
    );

    // ------------------------------------------------------------------
    // C–E. Object-scoped payload fields vs the app's stream parses for
    //      Briefcase, AutomationBench, and AA-3D.
    // ------------------------------------------------------------------
    let object_start_re = regex::Regex::new(
        r#"\{\\?"id\\?":\\?"[0-9a-f-]{36}\\?",\\?"slug\\?":\\?"[a-z0-9][a-z0-9._-]*\\?",\\?"name\\?":\\?".{1,120}?\\?",\\?"shortName\\?":\\?""#,
    )
    .expect("object regex");
    let short_name_re =
        regex::Regex::new(r#"\\?"shortName\\?":\\?"(.{1,120}?)\\?""#).expect("name regex");
    let field_re = |field: &str| {
        regex::Regex::new(&format!(
            r#"\\?"{field}\\?":(null|-?[0-9]+\.?[0-9]*(?:[eE][+-]?[0-9]+)?)"#
        ))
        .expect("field regex")
    };
    let brief_field = field_re("briefcaseElo");
    let auto_field = field_re("automationBenchPartialScore");
    let three_d_field = field_re("aa3dElo");

    let eval_pages = [
        (
            "https://artificialanalysis.ai/evaluations/aa-briefcase",
            "AA-Briefcase",
        ),
        (
            "https://artificialanalysis.ai/evaluations/automationbench-aa",
            "AutomationBench",
        ),
        ("https://artificialanalysis.ai/evaluations/aa-3d", "AA-3D"),
        (
            "https://artificialanalysis.ai/evaluations/aa-analyst-agent",
            "AA-Analyst",
        ),
        (
            "https://artificialanalysis.ai/evaluations/ifbench",
            "IFBench",
        ),
        (
            "https://artificialanalysis.ai/evaluations/gpqa-diamond",
            "GPQA",
        ),
        (
            "https://artificialanalysis.ai/evaluations/hle-diamond",
            "HLE-Diamond",
        ),
    ];
    // key -> best object-scoped value per board (max, matching the app's fold)
    let mut ks_brief: BTreeMap<String, f64> = BTreeMap::new();
    let mut ks_auto: BTreeMap<String, f64> = BTreeMap::new();
    let mut ks_3d: BTreeMap<String, f64> = BTreeMap::new();
    let mut briefcase_html = String::new();
    let mut auto_html = String::new();
    let mut aa3d_html = String::new();
    for (url, label) in eval_pages {
        let html = match fetch_text(&client, url, label) {
            Ok(html) => html,
            Err(err) => {
                println!("{label}: FETCH FAILED {err:#}");
                continue;
            }
        };
        match label {
            "AA-Briefcase" => briefcase_html = html.clone(),
            "AutomationBench" => auto_html = html.clone(),
            "AA-3D" => aa3d_html = html.clone(),
            _ => {}
        }
        let starts: Vec<usize> = object_start_re
            .find_iter(&html)
            .map(|m| m.start())
            .collect();
        for (idx, &start) in starts.iter().enumerate() {
            let end = starts.get(idx + 1).copied().unwrap_or(html.len());
            let chunk = &html[start..end.min(html.len())];
            let Some(name) = short_name_re
                .captures(chunk)
                .and_then(|c| c.get(1).map(|m| m.as_str().to_owned()))
            else {
                continue;
            };
            let Some((key, _, _, _)) = classify_aa_name(&name) else {
                continue;
            };
            if key.is_empty() {
                continue;
            }
            // AA-Briefcase and AA-3D truths union every eval page's preload:
            // their tolerances absorb cross-page drift. The AutomationBench
            // truth is scoped to the AutomationBench page itself — the other
            // pages' preloads embed whatever build was current when each page
            // last rendered (2026-10-29: the AA-3D page still carried the
            // deprecated Mistral Large 4 Preview at 59.90 while the
            // AutomationBench page headline measured the GA build at 57.83),
            // and this board's 0.5-point tolerance cannot absorb that
            // cross-page build drift.
            let scopes = [
                (&brief_field, &mut ks_brief, true),
                (&auto_field, &mut ks_auto, label == "AutomationBench"),
                (&three_d_field, &mut ks_3d, true),
            ];
            for (re, map, enabled) in scopes {
                if !enabled {
                    continue;
                }
                if let Some(caps) = re.captures(chunk)
                    && caps.extract::<1>().1[0] != "null"
                    && let Ok(v) = caps.extract::<1>().1[0].parse::<f64>()
                {
                    let better = map.get(&key).is_none_or(|old| v > *old);
                    if better {
                        map.insert(key.clone(), v);
                    }
                }
            }
        }
    }

    let reconcile = |board: &str,
                     app_rows: Vec<Benchmark>,
                     truth: &BTreeMap<String, f64>,
                     tolerance: f64|
     -> (usize, usize, usize) {
        let app: BTreeMap<String, f64> = app_rows
            .iter()
            .filter_map(|r| {
                let key = benchmark_model_key(&r.slug);
                let v = r.agentic_coding?;
                (!key.is_empty()).then_some((key, v))
            })
            .collect();
        let mut checked = 0;
        let mut mismatched = 0;
        let mut missed = 0;
        for (key, truth_v) in truth {
            match app.get(key) {
                Some(app_v) => {
                    checked += 1;
                    if (app_v - truth_v).abs() > tolerance {
                        mismatched += 1;
                        println!(
                            "  {board} {:<34} app {app_v:.2} object-scoped {truth_v:.2}  <-- MISMATCH",
                            key
                        );
                    }
                }
                None => {
                    missed += 1;
                    println!(
                        "  {board} {:<34} object-scoped {truth_v:.2} but the app parse missed it",
                        key
                    );
                }
            }
        }
        println!(
            "{board}: {checked} families reconciled, {mismatched} mismatches, {missed} object-scoped families the app parse missed"
        );
        (checked, mismatched, missed)
    };

    // AA's chart-preload objects store AutomationBench partial scores as
    // 0–1 fractions (the page headline and the app's parse use percent).
    let ks_auto_pct: BTreeMap<String, f64> = ks_auto
        .iter()
        .map(|(k, v)| (k.clone(), v * 100.0))
        .collect();
    let (b_checked, b_bad, _b_missed) = reconcile(
        "AA-Briefcase",
        parse_aa_briefcase(&briefcase_html),
        &ks_brief,
        // The chart-preload Elo drifts a few points behind the rendered
        // table AA headlines (observed up to ~12); gross errors still trip.
        15.0,
    );
    let (a_checked, a_bad, _a_missed) = reconcile(
        "AutomationBench",
        parse_automationbench_aa(&auto_html),
        &ks_auto_pct,
        0.5,
    );
    let (d_checked, d_bad, d_missed) = reconcile("AA-3D", parse_aa_3d(&aa3d_html), &ks_3d, 0.5);

    assert_eq!(
        b_bad, 0,
        "AA-Briefcase values disagree with the object-scoped payload fields"
    );
    assert_eq!(
        a_bad, 0,
        "AutomationBench values disagree with the object-scoped payload fields"
    );
    assert_eq!(
        d_bad, 0,
        "AA-3D values disagree with the object-scoped payload fields"
    );
    // Object-scoped "missed" families are channel name variants (e.g. the
    // preload names carry "(with fallback)" the table strips), so only AA-3D
    // — where both channels classify identical names — must miss none.
    assert_eq!(d_missed, 0, "AA-3D parse missed object-scoped families");
    assert!(
        b_checked >= 20 && a_checked >= 15 && d_checked >= 15,
        "reconciliation coverage too thin: briefcase {b_checked}, automation {a_checked}, 3d {d_checked}"
    );
}

/// Comprehensive model-join audit: fetch the live Surplus catalogue and every
/// benchmark board, join them exactly the way the chart does, and inspect
/// every cross-key (fuzzy) join. A join is SUSPICIOUS when the two keys'
/// version-number sequences differ and release tags cannot explain it — the
/// shape of the `Sonnet 5` ↔ `Sonnet 5.5` set-collapse the count-aware
/// matching now rejects. Dated releases, deployment-token drops, and alias
/// joins must all survive.
#[test]
#[ignore = "fetches live upstreams"]
fn live_model_join_audit() {
    use crate::bench::matching::best_benchmark_match;
    use crate::model_id::{benchmark_model_key, keys_differ_only_by_release_tag};
    use crate::types::{BenchmarkSource, Settings};
    use std::collections::HashSet;

    fn version_seq(key: &str) -> Vec<&str> {
        key.split_whitespace()
            .filter(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()))
            .collect()
    }

    /// Parameter-count token shapes the leaderboard and snapshot naming swap
    /// freely: `30b`, `a22b`, `4t`, `16x7b`, `350m`.
    fn is_param_count(token: &str) -> bool {
        !token.is_empty()
            && token.chars().any(|c| c.is_ascii_digit())
            && token
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, 'a' | 'b' | 'k' | 'm' | 't' | 'x'))
    }

    /// Tokens whose multiset count differs between the two canonical keys,
    /// both directions: an undated quote joining a dated row carries the
    /// release tag; a leaderboard row joining a snapshot row carries the
    /// parameter count the snapshot spells out.
    fn surplus_tokens<'k>(a: &'k str, b: &'k str) -> Vec<&'k str> {
        fn counts(s: &str) -> std::collections::HashMap<&str, usize> {
            let mut map = std::collections::HashMap::new();
            for token in s.split_whitespace() {
                *map.entry(token).or_insert(0) += 1;
            }
            map
        }
        let (ca, cb) = (counts(a), counts(b));
        let mut out = Vec::new();
        for (map, other) in [(&ca, &cb), (&cb, &ca)] {
            for (token, n) in map {
                for _ in 0..*n - other.get(token).copied().unwrap_or(0).min(*n) {
                    out.push(*token);
                }
            }
        }
        out
    }

    fn same_weight_pairs() -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (sku, base, _) in crate::artificial_analysis_snapshot::SAME_WEIGHTS_SKU_ALIASES {
            let sku_key = crate::model_id::benchmark_model_key(sku);
            let base_key = crate::model_id::benchmark_model_key(base);
            if !sku_key.is_empty() && !base_key.is_empty() {
                out.push((sku_key.clone(), base_key.clone()));
                out.push((base_key, sku_key));
            }
        }
        out
    }

    /// Word tokens a curated same-weights alias adds over its base (pro,
    /// turbo, thinking, flashx, contributor, …) — explainable because
    /// curation owns the pair, not because the names say so.
    fn same_weight_delta_tokens() -> HashSet<String> {
        let mut out = HashSet::new();
        for (sku, base, _) in crate::artificial_analysis_snapshot::SAME_WEIGHTS_SKU_ALIASES {
            let sku_key = crate::model_id::benchmark_model_key(sku);
            let base_key = crate::model_id::benchmark_model_key(base);
            for token in surplus_tokens(&sku_key, &base_key) {
                out.insert(token.to_owned());
            }
        }
        out
    }

    fn pair_in(pairs: &[(String, String)], a: &str, b: &str) -> bool {
        pairs.iter().any(|(x, y)| {
            (x.as_str() == a && y.as_str() == b) || (x.as_str() == b && y.as_str() == a)
        })
    }

    fn token_explainable(token: &str, deltas: &HashSet<String>) -> bool {
        token.chars().all(|c| c.is_ascii_digit())
            || crate::model_id::is_model_modifier(token)
            || is_param_count(token)
            || deltas.contains(token)
    }

    let client = validation_client();
    let settings = Settings::default();
    let snapshot = fetch_prices(&client, &settings).expect("Surplus price fetch failed");
    println!("catalogue: {} quotes", snapshot.quotes.len());

    let same_weight_pairs = same_weight_pairs();
    let delta_tokens = same_weight_delta_tokens();
    let distinct_build_pairs = crate::bench::matching::distinct_build_key_pairs();

    let mut suspicious_total = 0usize;
    let mut quotes_with_any_match = HashSet::new();
    for source in BenchmarkSource::remote_sources() {
        let rows = match super::fetch_benchmark_source(&client, source) {
            Ok(rows) => rows,
            Err(err) => {
                println!("{}: FETCH FAILED {err:#}", source.label());
                continue;
            }
        };
        let mut fuzzy = 0usize;
        let mut suspicious = 0usize;
        let mut matched_quotes = 0usize;
        let mut matched_rows = HashSet::new();
        for quote in &snapshot.quotes {
            let Some(bench) = best_benchmark_match(quote, &rows) else {
                continue;
            };
            matched_quotes += 1;
            quotes_with_any_match.insert(benchmark_model_key(&quote.display_name));
            matched_rows.insert(benchmark_model_key(&bench.slug));
            // Judge the key pair that actually produced the join, mirroring
            // best_benchmark_match: exact branch (four key combinations) or
            // the fuzzy pair (max of name/slug jaccards).
            let q_model = benchmark_model_key(&quote.model);
            let q_name = benchmark_model_key(&quote.display_name);
            let b_slug = benchmark_model_key(&bench.slug);
            let b_name = benchmark_model_key(&bench.name);
            let exact =
                q_model == b_slug || q_name == b_slug || q_model == b_name || q_name == b_name;
            if exact {
                continue;
            }
            fuzzy += 1;
            let (pair_a, pair_b) = if crate::model_id::token_jaccard(&q_name, &b_name)
                >= crate::model_id::token_jaccard(&q_model, &b_slug)
            {
                (&q_name, &b_name)
            } else {
                (&q_model, &b_slug)
            };
            // Same version numbers alone do NOT make a join explainable: the
            // surplus word tokens must each be a digit tag, a deployment or
            // effort modifier, a parameter count, or a curated alias delta —
            // anything else is a word naming a different build (the
            // `qwen 3 8 flash` ↔ `qwen 3 8 flash next` shape the old rule
            // blessed because both version sequences read [3, 8]). A curated
            // distinct-build pair is never explainable, whatever the names.
            let explainable = !pair_in(&distinct_build_pairs, pair_a, pair_b)
                && (keys_differ_only_by_release_tag(pair_a, pair_b)
                    || pair_in(&same_weight_pairs, pair_a, pair_b)
                    || (version_seq(pair_a) == version_seq(pair_b)
                        && surplus_tokens(pair_a, pair_b)
                            .iter()
                            .all(|t| token_explainable(t, &delta_tokens))));
            if !explainable {
                suspicious += 1;
                suspicious_total += 1;
                println!(
                    "  SUSPICIOUS  {} ({}) -> {} ({})   [{}]",
                    pair_a,
                    quote.display_name,
                    pair_b,
                    bench.slug,
                    source.label()
                );
            }
        }
        let unmatched_rows = rows.len() - matched_rows.len();
        println!(
            "{}: {} rows, {} quotes matched, {fuzzy} cross-key joins, {suspicious} suspicious, {unmatched_rows} rows with no listing",
            source.label(),
            rows.len(),
            matched_quotes
        );
    }
    println!(
        "catalogue models with no benchmark evidence on any board: {}",
        snapshot.quotes.len() - quotes_with_any_match.len()
    );
    assert_eq!(
        suspicious_total, 0,
        "{suspicious_total} board joins pair different model versions"
    );
}
