# Unreleased — 2026-12-02 benchmark sweep (0.36.0)

The benchmark sweep for the 2026-11-13..12-02 window, plus four upstream-
format repairs the sweep's live audits surfaced. The AA Intelligence Index
moved to v5.0.2 (late November — "Terminal-Bench 4.1 replaces Terminal-Bench
4.0, and FrontierCode-AA 2.0 is regraded": a same-scale regrade), and the
headline user fix: **GLM 5.4 now plots on the Pareto chart**.

## GLM 5.4 (and the current-generation coverage floor)

GLM 5.4 — Z.ai's flagship successor to GLM-5.3, listed 2026-11-23 — had **no
benchmark presence anywhere** (no AA page, no board row), so the composite
skip-listed it and the model vanished off the Pareto chart entirely. The
composite now carries a curated coverage floor: unrated snapshot families
**documented as launched within a quarter of the snapshot date** enter the
composite at their priors as prior-only rows — "estimated 50.0 · adjusted
50.0 · no board evidence · 0 sources · prior neutral 50th · no board evidence
yet" — instead of being invisible. Zero coverage confidence keeps the score
exactly at the neutral prior (nothing is invented), the label says
"estimated" everywhere, and the moment AA publishes a read the live overlay
replaces dash and estimate together. Legacy families AA never measured (no
documented recent launch) stay off, so the floor is curated rather than a
catalog dump. GLM 5.4 is the first member; its row carries `None` on the AA
board until AA rates it — the row is deliberately NOT a GLM-5.3 proxy (a new
flagship generation is a different build).

## Fixed (upstream format drift, found by the live validation suite)

- **AA server table reshuffled its columns** (v5.0.2): Intelligence moved
  from the fourth cell to the second and Speed/Latency returned, so the
  live reconcile read Speed numbers as Intelligence values and mismatched
  45 of 48 families (the app's payload parse was always correct — its reads
  match AA's own FAQ numbers). The reconcile reads the new layout now.
- **The speed table lists one row per family** (its displayed variant), and
  its "Speed" column turned out to be Time-per-Task in minutes — a column
  group header, with no tok/s column at all — so folding both sides to the
  calmest variant no longer pairs them and the old tok/s reconcile read
  minutes as tok/s. The reconcile now pairs each table row with the payload
  record of the *same* variant (first-answer seconds), and separately checks
  the app's folded entry against the payload record of the variant its fold
  selects — duplicate payload records (Qwen3 Omni 30B A3B ships two bare
  ones) reconcile against whichever copy AA's table displays.
- **FrontierCode 1.1's data export 404'd** — Cognition renamed
  `frontiercode-leaderboard/data.json` to `frontier-code/data.json` and
  dropped the `v1_1` version wrapper (flat 2.0-style schema). The fetch
  points at the new URL; the parser understands both shapes.
- **Terminal-Bench 4.0 → 4.1**: AA's v5.0.2 index regraded on Terminal-Bench
  4.1 and Harbor now serves the `4-1-0` board (68 rows, GPT-6.2 Astra at the
  top) while `4-0-0` froze at the previous generation. The fetch moved with
  it (the 0.32.0 precedent), the labels say 4.1, and `CACHE_VERSION` is
  bumped so cached 4.0 rows cold-refresh deliberately.

## Data (bundled AA snapshot → v5.0.2, 2026-12-02)

- Leader unchanged: Claude Fable 5.2 (live 64.77 → 65), so the calibration
  keeps its anchors.
- New rows: OpenAI's **GPT-6.2 Astra** (62 at max, the new OpenAI flagship,
  listed 2026-11-18 at $8/$40) and **GPT-6.2 Sol** (57 at max, $2/$10), each
  with a same-price `reasoning.mode: "pro"` SKU joining through the
  same-weights alias table; Google's **Gemini 4 Neon** (62 at xhigh, between
  Fable 5.2 and Astra — no Surplus listing yet, the Argon pattern);
  Alibaba's **Qwen 4 Max** (43, listed 2026-11-16); Amazon's **Ergo** (38,
  the FAQ's #2 open-weights model, listed 2026-12-02); and Thinking
  Machines' **Inkling 2 Small** (31, listed 2026-11-13) and **Inkling 2
  Mini** (20, listed 2026-11-21), aliased onto their prefixed display names
  like the original Inkling (plus **Command A+** → the Cohere row, so the
  live overlay updates the bundled row instead of adding a duplicate).
- Drift re-reads past rounding: Gemini 4 Argon 50→51, Kimi K3.1 Pro 46→47,
  Claude Haiku 5.5 36→37, DeepSeek V4.1 Flash 1017 33→32, Inkling 12→13,
  and the OrcaCyber Qwen3.8-Flash-Next proxy 29→28 with its base.
- First v5 reads: **Gemma 4 26B A4B** (4) and **Nemotron 3.5 Lightning 30B**
  (6); their pre-v5 prior entries are dropped.
- Uncensored catch-up (three listings the 2026-11-12 sweep predates, all
  naming their base checkpoints → ~proxy rows): **GLM 5.3 Uncensored**
  (2026-10-24), **Z.ai: GLM 5.3 Abliterated** (2026-11-14), **Z.ai: GLM 5.3
  Flash Abliterated** (2026-11-18), and **DeepSeek V4.1 Flash 1017
  Uncensored** (2026-10-27, `base_model DeepSeek-V4.1-Flash-1017`).
  Conversely **DeepSeek V4.1 Flash Uncensored** (2026-10-21) *loses* its
  proxy: dealignai's own 1017 listing dates the older SKU to the Sept-10
  base, whose undated row is a v5 dash — nothing to proxy, so it is unrated
  now (Abliterated Large Flash, same undated base, stays unrated).
- GLM 5.4 added as an unrated row (see above); release date 2026-11-23
  drives the coverage floor. Gemini 4 Neon (2026-11-18) documented; GPT-6.1
  Terra's launch date corrected to 2026-10-26 off AA's releases registry.
- Newly unrated listings documented: MiMo-V2.6-Flash-MOPD (Xiaomi's updated
  Flash checkpoint — a distinct build, now fenced off by a
  `DISTINCT_BUILD_NON_JOINS` entry after the live join audit flagged it
  riding the Flash row on five boards), Tencent Hy4 flash, Meituan LongCat
  2.5 (AA rates LongCat 2.0), Inception Mercury 3 (AA rates Mercury 2.5),
  StepFun's Step 5 Preview listing (AA deprecated the preview and rates the
  2026-11-30 GA as "Step 5" — a different build; the GA has no Surplus
  listing), Mistral Pixtral Large 2502, and Voxtral Mini 3B 2507. AA-rated
  families with no Surplus listing still get no rows (Step 5 GA 40, Muse
  Wonder Full 50, ERNIE 5.5 Flash Preview 31, JoyAI-VL 28, Ling-3.2-air 23,
  Quasar 1.2 358B 23, the K2 Horizon family, Solar Pro 4 14, Mi:dm K 3.0
  Pro 11, A.X-K2 9, LFM3-1.7B 6, Gemma 4 E4B 5, Mistral Medium 3.5 5,
  North Mini Code 3, LFM3-VL-2B 2).

---

# Unreleased — 2026-11-12 bug-audit sweep (0.35.1)

A full-codebase bug audit (fetch/parsing, core domain, UI, persistence/infra —
every file read) that landed 20 fixes. No data or calibration changes apart
from the insertion-percentile scale note below.

## Fixed (notifications & alerts)

- **Discount / seller-health alerts re-fired on every transient live-feed
  outage.** A fallback-feed poll publishes no discount or seller-count
  numbers, and the edge-state update treated that "unknown" as "condition
  cleared" — re-arming a standing discount so the next live poll
  re-notified. Unknown polls now leave the edge state untouched; a genuine
  clear-and-return still re-fires.
- **A recreated alert could inherit the deleted rule's cooldown.** Alert ids
  are max-live-id + 1, so the id comes back on the next creation while the
  notification log still holds the old rule's delivery records — swallowing
  the new rule's first toast for up to a cooldown window. Cooldown matching
  now requires the same kind and model as well as the id.
- **First-run listing burst when two startup polls coalesce.** The first-poll
  suppression flag was overwritten per drained message instead of latched, so
  a coalesced second poll re-armed it and replayed "✚ N new models listed"
  (N = the whole catalog on a fresh install). The flag latches now.
- **Every startup fetched everything twice.** The worker's loop body fetches
  prices and all benchmark boards before its first channel read; the app's
  queued startup `Refresh` then cleared the benchmark timer and ran the whole
  pass again. User-triggered refreshes keep their sends.

## Fixed (data integrity)

- **The history log kept appending after a failed write.** A failed (possibly
  partial) `write_all` left the file open, so later appends landed after the
  garbage — and the next launch's replay stopped at the first undecodable
  frame, silently discarding every good event appended past it. A write
  failure now enters degraded mode for real (the file is closed and no
  further appends are attempted), as the doc comment always claimed.
- **A genuine $0 first price never recorded.** The quantized current-state
  sentinel for "never seen" was 0, colliding with real free/sub-quantum
  asks: such a model's history stayed empty (no floor alerts, no series)
  until the price rose above the quantum. All three price legs now use an
  `Option` sentinel. Previously written logs replay unchanged.

## Fixed (UI correctness)

- **New-listings badges showed "◆ no rows on N boards" after the first
  frame** of each data epoch. The board-coverage memoization gate was
  backwards — once every visible row was cached the fill loop was skipped,
  resetting the cloned rows' zero counts; the map hit *is* the memoization,
  so the fill now runs unconditionally. The "Show on Pareto chart" button
  that depends on the count stays put too.
- **The Alerts tab "Current" column kept describing a rule's previous
  definition after an edit** (same id, no cache-key component changes) until
  the next poll. The status cache is cleared on every settings save.
- **New-listings cards quoted the old workload mix** after a workload Apply:
  the cache staleness key omitted the pricing weights. They're part of the
  key now, matching the Pareto cache.
- **A removed pinned-row reappeared for one tick** — `prune_closed` ran
  after `refresh`, so the still-present pin resurrected the row for a frame.
  Prune runs first.
- **The pinned-widget arrow showed ▼ when the blend hadn't moved** (a
  zero-weight leg changed): the arrow now requires an actual blend change.
- **The History change log printed normalized percentages through the $/1M
  formatter** ("$95.2/1M" for 95.2% of the anchor). Normalized series now
  format as percent with a percentage-point delta, matching the hover
  tooltip.

## Fixed (scoring & parsing)

- **Insertion percentiles carried a +100/n bias.** `anchored_aa_percentiles`
  ranked newcomers on a 1-based slot scale while its two sibling rankers
  (`tie_aware_percentiles`, `anchored_est_standings`) use the 0-based
  convention — inflating the prior of every not-yet-board-evaluated launch
  and pre-v5 `~est` family by up to ten percentile points at the cohort
  floor (the old clamp comment was papering over exactly this overshoot).
  Newcomers now read 0 at the very bottom and exactly 100 above the whole
  cohort, on the same scale as cohort members. Real board scores are
  unaffected.
- **The scaffold dropdown's preferred order shuffled between launches**: the
  preferred pass took whichever HashMap entry a `find` returned first, and
  the bidirectional substring match fits several keys per preferred name
  ("SWE-agent" also matches "mini-SWE-agent"). Candidates are ranked now —
  exact key first, then containing (versioned) spellings, then contained —
  so "mini-SWE-agent" reliably heads the list.
- **Terminal-Bench rows with a top-level JSON `null` n_trials lost their
  tokens-per-task estimate**: the null satisfied the "key exists" check and
  defeated the documented metrics fallback. Null reads as absent now.
- **AA speed's alternative TTFT field names were last-wins instead of the
  documented first-wins** — invisible while both spellings publish identical
  values, a silent wrong number the day they diverge. First alternative wins.
- **AA-3D and AutomationBench skipped the shared 2,500-byte attribution
  window** every other AA parser enforces; a score occurrence far past the
  last model record belonged to no one, not to the last-named model.

## Fixed (hygiene)

- **notifications.json was re-serialized and rewritten on every 30-second
  poll** even with zero price moves (up to 2 000 records + 2 000 moves of
  pure disk churn); the write happens only when a batch adds something.
- **`CoInitializeEx` in the toast-identity thread was never balanced with
  `CoUninitialize`** (including on early-error paths). Balanced now.
- FrontierCode 1.1's comment claimed the "0.05 tier" while the weight is
  (correctly, per the 0.33.0 rebalance) 0.10 — comment fixed.

## Known risks (deferred deliberately)

- `scaffold_matches`'s bidirectional substring still admits a plain
  SWE-agent row under a CommonScaffold = mini-SWE-agent request (different
  harness family). Every lexical tightening tried breaks legitimate
  versioned-spelling joins ("mini-SWE-agent [1.8]"); needs a fix validated
  against the live boards through the live-validation suite.
- The Pareto workload popover still stages its edits in live settings, so an
  unrelated save persists an un-applied mix (and clears the ● marker); a
  staged-draft redesign would break the live chart preview. UX decision
  pending.
- Chart→alert prefill copies metric and cost basis but not benchmark source /
  comparison mode / scaffold / liquidity — possibly deliberate decoupling.
- `model_core` mis-keys `year + modifier + digit` shapes ("X 2025 max 5");
  no live name triggers it, and a fix risks the "Qwen3.8 Max 0902"
  date-suffix join.
- Non-AA boards have no plausibility bounds on parsed scores, and
  `.old-`/`.bad-` archive sidecars are never pruned — hardening items, not
  bugs.

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`),
and locked test all pass (240 tests — up from 233, with regression tests for
the discount/seller-health unknown-poll edge, the cooldown id-reuse scoping,
the $0-first-price recording, the insertion-percentile endpoints, the
scaffold-slot determinism, the null `n_trials` fallback, and the TTFT
first-alternative rule).

---

# Unreleased — 2026-11-12 benchmark sweep (0.35.0)

The first data sweep since 2026-10-29, plus three upstream-format fixes the
sweep surfaced. The AA Intelligence Index moved to v5.0.1 (2026-11-03, CritPt
v2 regrade — same scale), and Claude Fable 5.2 took the lead.

## Fixed (upstream format drift, found by the live validation suite)

- **AA Intelligence Index overlay** — the v5.0.1 leaderboard payload dropped
  the `intelligenceIndexIsEstimated` field (AA no longer ships estimate
  rows), which the score regex required, so the live overlay returned no
  entries and the app kept falling back to the bundled snapshot. The parser
  now understands both payload layouts.
- **AA standardized speed** — the leaderboard renamed
  `medianOutputTokensPerSecond` to `outputSpeed`, replaced the TTFT field
  with `timeToFirstToken`/`timeToFirstAnswerToken` (the answer-token field
  is the continuation of the metric the table has always shown), and dropped
  the percentile/quartile distribution columns entirely. Speed telemetry
  reads medians only now; the p05/p25/p75/p95 and end-to-end fields parse as
  absent on the new payload and still work on the old one.
- **AA-3D** — the board moved to decimal Bradley-Terry Elo
  (`"elo":1271.4151}`); the integer-only pattern matched a single row. The
  number-then-`}` object-end shape still excludes the other boards' decimal
  `elo` fields the page embeds.

## Data (bundled AA snapshot → v5.0.1, 2026-11-12)

- New leader: **Claude Fable 5.2** at AA 65 (evaluated across every effort
  2026-11-09, listed the same day) — five points over Gemini 4 Carbon, so
  the composite's top calibration anchor moved with it (58 → 65) and the
  former leader tier spreads at ~97th instead of piling under the ceiling.
- New rows: Claude Fable 5.2 (65), **Gemini 4 Hydrogen** (xhigh 54, ahead of
  its listing — the Argon pattern), Meta's **Muse Ember** (36), Tencent's
  **Hy4 GA** (35; the August preview is a superseded build and stays
  unrated), and the four base-naming **OrcaCyber** abliterations as ~proxy
  rows (GLM 5.3 Flash 28, MiMo V2.6 Flash 27, MiniMax M3.1 Flash 29,
  Qwen3.8 Flash Next 29).
- Re-reads under the CritPt v2 regrade: Carbon 59→60, Opus 5.5 58→59,
  Sonnet 5.5 54→55, Grok 4.7 34→35, Muse Wonder 43→44, DeepSeek V4.1 Flash
  1017 32→33 (its Uncensored ~proxy follows), Ling 3.1 Flash 1019 29→30,
  Muse Spark 1.3 36→37 (hidden page firmed up).
- First v5 reads: **GLM-5.3-Flash 28** (2026-11-09 Endpoint Accuracy v1.1
  coverage — the FlashX ~proxy row carries it again), Gemma 4 31B,
  gpt-oss-120b, and Mistral Small 4 at 4; their pre-v5 prior entries are
  dropped.
- Newly unrated: Particle-1 (derivative of DeepSeek V4.1 Flash, no AA page),
  the non-proxy OrcaCyber SKUs (DeepSeek V4.1 Flash abliteration — its base
  row is itself unrated; Ultra/Zero name no base), Hy4 preview, and GLM 5.3
  FlashX Legal (legal-domain mid+post-training — different weights, so
  neither alias nor proxy).
- Release dates added for Fable 5.2, Muse Ember, Hy4 (2026-11-04/09), and
  Gemini 4 Hydrogen (2026-11-12, listing still pending). Gemini 4 Carbon's
  Surplus listing landed 2026-11-10 behind its existing row.

---

# Unreleased — internal refactor (no behavior change)

A full-codebase untangle pass: every fix is structural, with intended behavior
identical to 0.34.1 apart from the two strict improvements noted at the end.
The problem list and per-fix rationale live in `docs/untangle-decision-log.md`.

## Structure

- **Leaf `model_id` module.** Name normalization, canonical model keys, creator
  canonicalization/inference, and token-similarity math now live in one
  dependency-free module. This dissolved the production cycle
  `types <-> bench::matching` (types needed `normalize` for one lookup) and
  pulled creator identification out of `theme`, which keeps only colors and
  badges. Data-fetch modules no longer import a UI module for identity logic.
- **Constructors and curated tables live with their concept.** `score_benchmark`
  (the Benchmark row constructor every feed shares) moved from the fetch layer
  into `types`, so the bundled snapshot module no longer depends on fetching;
  `DISTINCT_BUILD_NON_JOINS` moved from the snapshot data module into
  `bench::matching` (the matcher owns its guard table); the AA board naming
  conventions (`NAMED_EFFORTS`, `alias_display_name`, `split_aa_display_name`,
  `classify_aa_name`) moved to one `fetch::aa_names` module, deleting the
  duplicated copies in `swebench_pro`/`frontiercode` — the SWE-Bench Scale alias
  table folded into the shared one.
- **Explicit import paths.** All `pub(crate) use ...::*` glob re-exports in
  `bench` and `fetch` are gone; every name is imported from its owning module.
- **The fetch god-module split.** `fetch/mod.rs` (534 lines: worker loop, HTTP,
  parse utils, alert-state persistence, dispatch) is now a 59-line dispatch
  module plus `fetch/http.rs` (capped-body GET/POST) and `fetch/parse.rs`
  (shared text/JSON utils and the escaped-RSC `shortName` attribution the AA
  board parsers share, with a single `ATTRIBUTION_WINDOW`). The poll loop moved
  to `worker.rs` beside the message enums and takes a repaint closure, so the
  orchestration layer no longer depends on egui.
- **One persistence kit (`persist.rs`).** App config/data/cache file paths (8
  copies of the ProjectDirs triplet), one atomic write with an
  archive-aside-on-Windows policy (7 copies with 4 divergent failure policies —
  settings saves previously did remove-then-rename), and the versioned JSON
  cache load/save the three disk caches shared verbatim.
- **`PricingWeights`.** The four pricing dials (input/cache-read/output weights
  plus the assumed cache-read share) travel as one typed value instead of
  positional f64 quartets through ~40 call sites across pricing, filtering,
  alerts, history, and the UI.
- **Choice tables with their enums.** `ModalityFilter`/`UncensoredFilter`/
  `LiquidityFilter`/`ComparisonMode`/`PriceMetric`/`BenchmarkMetric` carry
  `CHOICES` and the pickers render from them, replacing the two-to-three
  hand-listed copies per enum across the Pareto, Models, and Alerts tabs;
  workload presets are one `WORKLOAD_PRESETS` table (the 15/80/5 reset
  fallback included), and the "current mix" label is one `Settings` method.
- **Single copies in the app layer.** The source-by-source consensus grid is
  one shared widget; pinned-price widgets spawn through one `AppState` path
  (the liquidity-filter coupling is now written where it happens);
  `BenchmarkMetric::for_source` replaces the three copies of the LiveBench
  metric rule; `PriceMoveRecord` converts from `PriceChangeEvent` via `From`
  instead of a ten-field hand copy; `ListingChange` carries the model id, so
  delistings dedup by id rather than display name.
- **Cache hygiene.** Frontier-hidden toggles bump a dedicated
  `frontier_version` that only the caches which actually read it include, so
  toggling a legend chip no longer discards the scaffold/AA-speed memo caches;
  a new round-trip test names every persisted UI-state field explicitly, so a
  field added to the struct must be carried through all six sync points.

## Removed

- `aa_v5_coverage_survey` (270 lines of self-described temporary tooling for
  the 2026-10-28 investigation) and `live_composite_tuning_view` (a
  println-only live tuning dump) — both `#[ignore]`d exploratory tests.
- `NotificationKind::Test` — never produced by anything, so the activity
  filter offered a kind that could never match.
- Comments that only restated the code, and three by-construction-true test
  assertions; the quiet-hours midnight-wrap test now drives the real hour
  predicate (previously it asserted `22 > 7` on copied fields and could not
  fail on a wrap bug).

## Strict improvements

- The AA-3D board URL existed in `types` and `aa_evals`, and the live
  validation suite read one while the fetcher used the other — they could
  silently diverge so validation validated the wrong page. One constant now.
- The Terminal-Bench display URL's `leaderboard=4-0-0` slug and the fetcher's
  POST body slug were separate literals; both now share
  `types::TERMINAL_BENCH_4_LEADERBOARD`, and a lockstep test pins
  `remote_sources()` against `consensus_sources()` so a board added to one
  but not the other fails for review.

## Validation

Formatting, locked check, locked Clippy with warnings denied
(`--all-targets`), and locked test all pass (254 tests — net +1 from the
rewrite, minus the two deleted exploratory tools). The live validation suite
is unchanged and untouched. Deliberate label changes: the alert form's
market-quality dropdown now shows the chart's short labels ("3+ healthy")
instead of the longer prose labels; error paths that used to delete a config
file before renaming now archive it aside first.

# ParetoWatch v0.34.1

## Fixed

- **`qwen3.8-flash` displayed the Aug-26 Flash-Next preview's benchmark standing.** The undated Surplus SKU's canonical key (`qwen 3 8 flash`) shares 4 of its 5 tokens with the distinct Aug-26 `qwen3-8-flash-next` preview — exactly the 0.80 fuzzy bar — and AA-Briefcase rates that preview (Elo 1575, #23 of 120), so the SKU inherited its standing everywhere the composite is served: 75.1th percentile in the consensus grid and #15 of 162 on the composite (74.5), above ~147 measured models, while the AA Intelligence board correctly showed a dash (AA's own index leaves flash-next at null, and the snapshot row was removed 2026-10-23 as a different build). The composite entry was a prior in measured clothing: snapshot-absent keys earn no anchored percentile, so the 0.34.0 insertion-ranked `~est` path derived the entry's ENTIRE standing from that single Briefcase row — evidence and prior the same datum, which is why the thin-coverage shrinkage could not damp it — and the method string labeled the result "measured". Fixes: a curated `DISTINCT_BUILD_NON_JOINS` table (the same-weights alias table's inverse) names build pairs that never join, enforced in `best_benchmark_match` and the live overlay's fuzzy loop, putting the undated Qwen3.8 Flash and Omni Flash SKUs back to their documented post-removal state (unrated, neutral prior); and a 0-source composite row now discloses `estimated` instead of claiming `measured`.
- **The live join audit can no longer bless word-token build collisions.** Its explainability rule treated equal version sequences as explainable, so `flash` ↔ `flash next` (both reading `[3, 8]`) never flagged — the gap every wrong join below hid in. Surplus tokens must now each be a digit tag, a deployment/effort modifier, a parameter count (`30b`, `a22b`, `4t`), or a curated same-weights alias delta, and a distinct-build pair is never explainable. The tightened rule immediately flagged 26 more live joins across the boards, all real: uncensored/heretic fine-tunes riding their base checkpoint's rows on up to seven boards (GLM-5.3 Flash Uncensored → GLM-5.3-Flash, DeepSeek V4.1 Flash Uncensored, MiMo-V2.6 Flash Uncensored, Qwen 3.6 Plus Uncensored, GLM 4.7 Flash Heretic), family variants riding the base model's rows (Qwen3 VL 235B A22B and VL 30B A3B → the plain 235B/30B rows on Design Arena; Qwen3 Coder 30B A3B Instruct → qwen3-30b-a3b), tier and experimental siblings (Gemini 3.5 Flash Lite → gemini-3-5-flash; DeepSeek V4 Flash Vision Exp → Vision), and a domain finetune (Z.ai GLM 5.3 FlashX Legal → FlashX). Uncensored-flagged quotes now never fuzzy-join — their only honest benchmark is an exact row of their own, the curated `Abliterated Large V2` ~proxy pattern — and the remaining pairs are curated into the non-join table. Nine catalogue SKUs that were riding wrong rows now honestly report no benchmark evidence (80 → 89).
- **Regression tests.** Distinct-build pairs never join in either orientation while dated-refresh and own-family joins keep working; the non-join table's first pair must stay at-or-above the fuzzy bar so an entry can't silently stop guarding a real collision; uncensored listings fuzzy-join nothing but still exact-join their own curated rows; family variants (VL/Coder/Flash-Lite) never inherit base-model rows.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test all pass (248 tests — up from 244, with the four regression tests above). The live validation suite passes: the model-join audit reports **zero suspicious joins across all 12 boards** under the tightened explainability rule (the same sweep flagged 26 before the guards landed), and the AA reconciliation covers 43 Intelligence families, 93 standardized-speed families, 60 Briefcase, 29 AutomationBench, and 23 AA-3D with zero mismatches.

# ParetoWatch v0.34.0

## Features

- **Model ages: release dates, color coding, and an age filter.** The selected-model card now answers "how old is this?" — an age chip next to the name ("7 wks", "2 mo"), a colored accent bar down the card's left edge, and a `Released <date>` line in the provenance footer, all driven by one freshness ramp: just-launched models glow green, then lime, amber, and orange as the release recedes, settling into neutral gray past a year. Dates come from a new bundled `release_dates` table (the same curated-table pattern as the pre-v5 AA reads): exact launches and listings documented in the snapshot notes, build-tag dates for dated refreshes (`1017` → 2026-10-17 — a dated build is a different checkpoint, so it never inherits the undated family row's date), and well-known public release dates for the legacy catalogue (GPT-4o, Gemini 2.5 Pro, DeepSeek R1, Kimi K2, Gemma 3, Llama 3.3, …). Same-weights SKUs inherit their base variant's date through `SAME_WEIGHTS_SKU_ALIASES`. When no release date is on file the UI says so and falls back to the Surplus catalog's real `added_at` listing timestamp ("Listed on Surplus <date>"), which the `/v1/models` feed now supplies for every model — the catalog's own `created` field is a 2025-01-01 placeholder for all 503 rows and is ignored. Anything not known to within a few days is deliberately left out so a wrong date can never masquerade as a real one. The Pareto Filters popover gains an **Age** row (Any · ≤ 1 mo · ≤ 3 mo · ≤ 6 mo · ≤ 1 yr · Older) applied at the quote level like the other filters and persisted in the UI state; models with no date at all pass only "Any", and the empty-chart hint discloses that.
- **The detail card was redesigned around a stat grid.** The old wrapped rows of "Selected cost … Input … Output" are now: a hero band with the plotted price at 24 pt beside the composite score, a two-row stat grid (INPUT / CACHE READ / OUTPUT, then SPEED / TTFT / UPTIME) whose cells share the card's width in thirds — no more values cramping onto a second line — pills for modality, pricing source, uncensored, and frontier rank ("★ frontier #3", cost-ascending so #1 is the cheapest model on the frontier, hover discloses it), speed/TTFT provenance per cell (AA standardized medians lead, market buckets follow daggered), and the per-task workload cell when the est. $/task basis needs it. Every leg, rate, and pill keeps its disclosure on hover; the clear/alarm/frontier-visibility actions and the copyable slug are unchanged.
- **Price history in the card, expandable, 24h by default.** The card now plots the recorded blended price for the selected model — a small always-on sparkline built from the persistent history log's merged step timeline at the current workload mix, extended to the right edge so the line reads "held to now", with a header line for the window low ("low $0.00009 on 01 Nov · now $0.00021") and hover that discloses the full range. The window defaults to the **last 24 hours** and carries the price in effect at the window edge forward, so a model with no moves inside the window renders as one honest flat step rather than pretending the graph is empty; a **Settings → Price history → Window** row (24h · 3d · 7d · 30d · All) changes the reach, and "All" restores the full recorded span. The Expand button swaps the sparkline for a full log-scale plot over the same window (zoomable, date x-axis, the low marked) without leaving the tab. Recording and alerts are unaffected — the setting only changes what the card shows.
- **Benchmarks and market quality now live inside the card and can never stretch it.** The source-by-source percentile grid and the per-provider market grid scroll within bounded viewports (320/280 px tall, both axes) inside the card frame, so 200-character benchmark row names and ten-column provider tables clip at the card edge with a scrollbar instead of widening the whole card and pushing the frontier table around. The card itself widened (half the pane, capped at 680 px) to give the grids room.

## Fixed

A full read-through audit of the codebase (five parallel reviewers over all ~27k lines, every finding re-verified at the call site) turned up two data-loss paths, one reachable panic, and a long tail of wrong-behavior bugs. All fixed this release:

- **A crash mid-write could permanently destroy the user's config.** `config.json` was the only persistence path written non-atomically — a power loss or crash mid-write left truncated JSON, which the app silently replaced with defaults and then committed back to disk on the next save, erasing every alert rule, weight, and hidden model with no warning. Saves now go through temp+rename, and any config that fails to load is archived as `config.json.bad-<timestamp>` before defaults are substituted, with the reset surfaced in the startup status note.
- **Settings edits applied live but persisted opportunistically.** Tweaking a weight or quiet hour visibly affected chart and alert evaluation immediately, was silently committed by any unrelated save path (adding an alert, hiding a frontier row), and was lost on quit without Save. Settings edits now stage in a draft that only the Save button applies and pushes to the worker, so the UI and worker always evaluate against the same last-applied settings.
- **A reachable panic on network content killed the LiveBench board silently.** A fetched JS bundle containing the byte sequence `["]` drove the release-array scanner's slice start past its end — the fetch thread died before reporting, the board silently stopped updating, and it re-panicked every refresh cycle. The scan now clamps the slice and skips degenerate matches.
- **An empty Design Arena response wiped the board from the cache.** Design Arena was the only fetcher that returned `Ok(vec![])` (missing `data` key or every row battle-filtered, including on a `success: false` payload with HTTP 200), which replaced the good cached board in memory and on disk and silently paused every alert sourced on it. It now fails like the other ten fetchers, keeping the last good board.
- **An AA Intelligence fetch outage downgraded the persisted board.** Index-side failures were masked as `Ok(bundled)`, so a transient outage replaced the live-overlaid board in memory and in `benchmarks.json` with the older bundled snapshot. Index failures now propagate as real errors; the receive side already keeps the last good board.
- **Every currently-true level alert re-fired on every app start.** The edge-trigger state for Threshold/Discount/SellerHealth alerts lived only in worker memory, so the first poll after a restart saw a synthetic rising edge and re-notified every standing condition. The condition map now persists to `alert_state.json` (atomic, written only when it changes, pruned to live alert ids).
- **A degraded price feed manufactured phantom price moves.** The delisting detector already refuses to compare snapshots from different base feeds (the catalog/matrix fallback chain legitimately changes both coverage and prices), but the AnyChange alert path and the price-change recorder did not — a fallback flip toasted a fake price change and wrote it into the permanent history log. Both consumers now apply the same base-source guard (live-market pairs stay comparable, since the marketplace overlay is the same feed regardless of base).
- **The history log could append onto a failed replay, future-dating every event.** When the log read failed but append succeeded, new frames computed their delta against `last_ts = 0` and landed ~56 years in the future, which also broke per-day telemetry dedup forever. The append handle now opens only after a successful replay; a failed read degrades to memory-only with the reason surfaced. Corruption archives are timestamped so a second bad event no longer overwrites the first, and the notification log's rename fallback archives instead of delete-then-rename.
- **The composite dropped models the AA snapshot doesn't know, and double-counted the ones it aliases.** Once any board's anchored cohort reached the minimum population, a live-board model absent from the snapshot got no percentile, no prior, and was dropped from the Composite entirely (while appearing fine on the individual board) — it now earns an insertion-ranked `~est` prior like the other snapshot-external keys. Same-weights SKU aliases were injected before ranking, entering one checkpoint in the cohort twice (inflating `n`, shifting every prior percentile, and disagreeing with the consensus grid); the ranked populations are now alias-free with percentiles assigned to SKUs after the fact, and the grid uses the identical policy, so the grid and the composite genuinely agree.
- **Alert and notification consistency.** Quiet-hours-suppressed firings no longer reset the AfterCooldown repeat clock (only delivered records do); a toast that fails to display no longer suppresses the retry; the alert change epsilon now matches the history log's price quantization, so sub-quantum feed jitter can't toast a move history will never record; and a poll's worth of price moves persists as one log write instead of one per changed model.
- **Fetch parser hardening.** The AA index parser caps name attribution at the same 2 500-byte window its speed sibling uses, so i18n label tables can't donate scores to unrelated models; DeepSWE and FrontierCode infer the score encoding per payload (all-fraction vs all-percent) instead of per row, so a percent-scale 0.8 stays 0.8; SWE-bench Pro parses rows locally, so a row missing its score span drops alone instead of shifting every later name↔score pairing; Terminal-Bench reads `n_trials` from `metrics` when the top-level copy is absent; downloads are capped at 25 MB; a vision-capable catalog entry can no longer be excluded purely because its slug contains "audio"/"image"; and a worker that can't build its HTTP client reports the error instead of dying with the UI stuck on "Starting…".
- **App-shell fixes.** Pinned widgets survive an offline start (the pending pin list is what the UI-state snapshot persists until the first poll); the alert editor no longer binds directly to the Pareto chart's board/scaffold/liquidity dials, so editing an alert doesn't silently re-filter the chart (and the chart's board no longer leaks into the next alert added); widget mutexes recover from poisoning instead of cascading into a crash loop; a tray that fails to create degrades to window-only instead of aborting startup; queued tray double-clicks can no longer toggle the window twice into a no-op; the delisted set survives coalesced price messages; a dead worker no longer latches a model as "performance pending" forever; the per-model performance cache evicts past 500 rows instead of growing unboundedly; and the Start Menu shortcut refreshes its target when the binary moves.
- **Smaller corrections.** Duplicate display names no longer share one plot hover id (both orbs highlighted and the tooltip showed the last point's data); a zero-delta price move no longer renders a green "▼ price down"; very small prices no longer format as "$0.0000"; a hand-edited UI-state file can't reach an `unreachable!()` on the first Pareto frame; the models-table discount sort sinks missing values like every other optional column; the card's "low" marker no longer steals hover with a bare tooltip; composite scores clamp to the percentile scale instead of dipping slightly negative; exact-score ties order deterministically between launches in both the leaderboard collapse and the composite output; the date-skip heuristic in name matching disarms on intervening word tokens ("X 2025 chat 5" keeps its "5"); the release-date alias walk is depth-capped; and all cache timestamps stamp UTC consistently.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test all pass (244 tests — up from 201, with 43 new regression tests covering the audit fixes: the atomic-write and corruption-archive round trips, the degenerate release-array scan, the empty-board fetch failure, the persisted alert-state round trip, base-source-switch suppression for price moves and AnyChange alerts, append-after-failed-replay and double-corruption archives, batched notification persistence, alias-population dedup with composite/grid agreement, insertion-ranked est priors for snapshot-absent models, per-payload score-scale inference for both encodings, row-local SWE-bench parsing, vision-capable blocklist exemption, pin-restore persistence, hover-id resolution under duplicate display names, and the zero-delta arrow / axis-label fallback / discount-sort contracts).

# ParetoWatch v0.33.0

## Updates

- **Snapshot re-read: Mistral Large 4 went GA, and AA re-measured it.** Mistral shipped the GA build the morning of 2026-10-29 (the Preview, 2026-10-06, is now deprecated) and retired its 100%-off launch window — the Surplus matrix repriced from $0.0000 to $1.36/$4.18 per 1M in/out with a $0.14 cache read, so the row finally carries real asks. AA re-pointed the canonical model page from the Preview at the GA, and the Intelligence Index read moved **25 → 26** (high reasoning, the only effort AA measures for it; the Surplus listing is a single "Mistral: Mistral Large 4" SKU, and the separate `mistral-large-4-medium` build has no Intelligence measurement). The GA's agentic re-measures land on the boards the app fetches live with no code change: AutomationBench-AA now headlines 57.83 where the Preview read 59.90. The scale, the index revision (v5.0), and the leader (Gemini 4 Carbon, 59) are unchanged, so `AA_CALIBRATION_POINTS` keeps its anchors. The rest of the sweep came back clean: the live index table added no new families and a preload sweep across AA's evaluation pages found no unrated family gaining a v5 read.
- **Fixed: the live AutomationBench reconciliation no longer crosses pages.** The GA launch broke the check: its truth set unioned `automationBenchPartialScore` fields off every AA evaluation page's preload objects, but those preloads embed whatever build was current when each page last rendered — on launch day the AA-3D page still carried the deprecated Preview at 59.90 while the AutomationBench page itself headlined the GA at 57.83, and the check's tight 0.5-point tolerance compared the app's correct 57.83 against the stale number and failed. The truth set is now scoped to the AutomationBench page (still an independent extraction channel over the same payload: object-chunked attribution vs the app's nearest-preceding-name stream); the AA-Briefcase and AA-3D truths keep their cross-page unions, whose tolerances absorb preload drift.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test all pass. The live validation suite (20 checks) passes: every board's fetch/parse against its real upstream, the AA boards' values reconciled against independently parsed server tables and payload objects (Intelligence Index 38 families, standardized speed 97, AA-Briefcase 60, AutomationBench 29, AA-3D 23 — zero mismatches), and the model-join audit across all 13 boards × the 270-quote Surplus catalogue with zero suspicious joins.

# ParetoWatch v0.32.0

## Features

- **Three stale boards retired: Terminal-Bench 3.0, SWE-rebench, and Revelo Code Index.** Each one's population stopped at a previous generation while the field moved on, and a frozen board does real damage in a weighted mean: it keeps handing top percentiles to models the live boards have since re-measured downward. `swe-rebench.com` still shows a task window ending 2026-07-01 (its last news entry added GLM-5.2, DeepSeek V4, and Qwen3.6; ranks 18–117 are N/A), so GLM-5.2's #4-of-13 standing was a June-era measurement carrying the composite's largest single board weight and landing it above its own Flash successor. Revelo Code Index carries no current-generation model at all — no Opus 5.5, Sonnet 5.5, GPT-6.1, Kimi K3.1, or GLM-5.3 — and Terminal-Bench 3.0 was superseded by 4.0, which AA's own v5 index switched to. All three fetchers, their stale-snapshot fallbacks, board entries, and UI labels are gone. No weight was handed over: the composite is a weighted mean, so their influence redistributes across the survivors on its own, and pushing Terminal-Bench 4.0 to 0.20+ measurably weakens the Huber outlier guard. Terminal-Bench 4.0 at 0.15 is fully current (Opus 5.5 64.9, Sonnet 5.5 61.8, GLM 5.3 41.8, Grok 4.7 37.6). Every remaining board was audited for generation coverage and carries current models. `CACHE_VERSION` is bumped to 2 so caches naming the removed boards cold-refresh deliberately.
- **The composite rejiggled for AA v5.** v5.0 deranked programming relative to v4.3 (the open-weights frontier fell 9–14 points), and the composite's AA-derived knobs inherited that bias: strong coders sat below their own board standings while models the old scale over-rated sat above theirs. Three changes, all in the same direction:
  - **The AA prior weight drops 0.10 → 0.07.** DeepSeek V4.1 Flash 1017 (81st-percentile board evidence, 56th-percentile prior) and the GLM-5.x pair were being held down; Haiku 5.5 (prior 72nd vs measured 61st) and GPT-5.6 Luna were being held up.
  - **Missing-board skepticism drops 0.25 → 0.18.** With v5 unrating half the snapshot, "absent from a board" stopped correlating with "AA says sub-par"; ten pending boards were dragging a top-percentile coder a tenth of the way to its prior. The narrow-board regression test pins the floor — below 0.17 a two-board board-topper overtakes broad top-tier coverage again.
  - **0.04 of board weight moved toward the agentic-coding standards:** DeepSWE 0.15 → 0.17, funded by the AA-published boards (AA-Briefcase and AutomationBench-AA 0.05 → 0.04, AA-3D 0.05 → 0.03), with FrontierCode 2.0 easing 0.15 → 0.13 (still the FrontierCode family's top). The rebalance targeted SWE-rebench too (+0.02); that board was retired the same day for staleness, so its weight redistributed across the survivors instead.
- **Fixed: the v5 unrating overranked the models it unmeasured.** Unrating half the snapshot (0.31.0) did not just drop stale scores — it dropped each family's *composite prior* to the neutral cohort median, while their frozen board rows kept voting at old-generation standings. The reshuffle ended half-done: AA's re-measured families fell 9–14 points and the unmeasured half rose. On the live boards Grok 4.5 sat at #20 (above Haiku 5.5 and the DeepSeek 1017 refresh the same rebaseline had re-measured downward), GLM-5.2 rode one slot below its measured successor GLM-5.3, and Gemma 4 31B's single LiveBench row at the 26th percentile was pulled up to the 45th by pending-board pseudo-evidence toward a median standing it never had (GLM-5.1 and Kimi K2.6: adjusted 46.6/44.2 from measured 29.4/12.3). Unrated rows now keep their last pre-v5 read in a `PRE_V5_READS` side table, re-anchored onto the v5 scale by a piecewise-linear transform fitted on the 39 families AA measured on both indices (v5's harder tasks cut the sub-frontier hardest: small models fell to ~0.5×, the open-weights mid frontier to ~0.65–0.75×, current flagships held; median residual 1.5 points), and feed the composite as a disclosed `~est` prior — insertion-ranked into the anchored cohort so real v5 scores are never perturbed, picked up by the pending-board skepticism, disclosed as `prior AA ~est NNth` in the method string and `pre-v5 39.1 re-anchored ~25.1 as the composite prior` in the row name. The AA board itself still shows the dash — an old-scale number must never be presented as a current measurement — and the live overlay replaces dash and estimate together the moment AA publishes. Live effect (after the stale-board retirements land on top): Grok 4.5 67.7 → 31.8 (#20 → #51, well under Grok 4.7's 64.9), GLM-5.2 56.3 → 23.8 (#33 → #61, now correctly below both GLM-5.3 and GLM-5.3-Flash), Gemma 4 31B 45.5 → 4.7, GLM-5.1/Kimi K2.6 into the low teens, GPT-5.5/Sonnet 5/GPT-5.6 Luna −10 to −19; the undated DeepSeek V4.1 Flash sits 26 points *below* its measured 1017 refresh; the measured leaders' order is untouched (Gemini 4 Carbon 96.4 → Opus 5.5 93.9 → GPT-6 Astra 86.9 → GPT-6.1 Sol 82.9 → Sonnet 5.5 82.6).
- **Fixed: `Sonnet 5` displayed Sonnet 5.5's benchmark scores.** The benchmark→listing join deduplicated name tokens into sets, so `Sonnet 5.5` (tokens `sonnet 5 5`) collided with `Sonnet 5` — a perfect 1.0 similarity between two different models, and the release-tag fallback blessed it at 0.95. Every `x` vs `x.x` pair was affected (Opus 5 ↔ 5.5, Grok 4.5 ↔ 4.55, …): the shorter-named listing inherited its sibling's scores on every board. Token similarity and the release-tag check are now count-aware (multiset), so a doubled version number is a real difference; dated-release joins, deployment-token drops, and exact-id joins (provider-branded listings) all still work. A live join audit across all 15 boards × the 270-quote Surplus catalogue now demands zero version-mismatched joins.

## Notes

- **Same-day snapshot bump: Gemini 4 Carbon took the AA lead.** Launched 2026-10-28, hours after the v5.0 rebaseline shipped, it entered the snapshot at 59 (high, the only effort it exposes) — one point over Claude Opus 5.5 and the first index leader change since 2026-09-22. The scale is unchanged, so the composite's calibration anchors hold; the composite carries it on sparse evidence (AA-Briefcase #1 at 1,609 Elo, AutomationBench-AA #1 at 77.8%) until the Harbor/Cognition boards measure it, and the AA-leader-first live check now pins Carbon.
- Composite scores shift by construction under the rejiggle; the widest single move at the top is GPT-6.1 Sol edging above Claude Sonnet 5.5 on coding-board strength.
- Old UI sessions pinned to a removed board (Terminal-Bench 3.0, SWE-rebench, Revelo Code Index) reset to the default board selection; benchmark caches cold-refresh once on first launch via the `CACHE_VERSION` bump.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test all pass. The live validation suite (22 checks) covers every board's fetch/parse against its real upstream, the AA boards' values reconciled against independently parsed server tables and payload objects (Intelligence Index 38 families, standardized speed 97, AA-Briefcase 60, AutomationBench 29, AA-3D 23 — zero mismatches), and the model-join audit above. The composite tuning view (`cargo test live_composite_tuning_view -- --ignored --nocapture`) prints the full ranking plus each model's per-board evidence for future rebalances.

# ParetoWatch v0.31.0

## Features

- **AA-3D joins the board list.** Artificial Analysis's new evaluation — models work as agents in AA's offline Stirrup sandbox, turning a written brief into a single three.js web page (55 tasks across seven domains: landmarks, machines, natural phenomena, living bodies, games/piloting, space, stories/fantasy), with Elo derived from blind pairwise votes by AA's recruited panel (12K+ votes, GPT-6 Luna anchored at 1000) — is now read from `/evaluations/aa-3d` as a new **AA-3D (Elo)** board. The parser takes the board's integer Elo objects from the page's RSC payload (`shortName` → `elo`), a shape that cannot capture the decimal `elo` fields the page also embeds for other boards (AA-Briefcase breakdowns, per-domain win rates). AA-3D is a consensus-grid member, Pareto chart source, and composite input at the 0.05 anchor tier — agentic code construction under AA's own standardized harness, so it is model-level (fully weighted for capability questions, demoted to a third for deployment questions) — alongside AA-Briefcase and AutomationBench-AA. AA's short board names for Nemotron 3 Ultra, Muse Glimmer, Beam 1.0, and Ling 3.1 Flash 1019 now alias onto the Surplus listing names so those rows join exactly (the 0.80 fuzzy bar misses them).
- **The AA Intelligence Index snapshot rebased to v5.0.** AA's first major rebaseline since v4.3 (announced 2026-10-28): FrontierCode 2.0 and Terminal-Bench-Science joined the index, HLE-Diamond replaced Humanity's Last Exam, AA-Omniscience and CritPt moved to v1.1/v2, GDPval-AA/SciCode/AA-LCR were removed, and 60% of the index now runs on private test sets or held-out answers. Every snapshot row was swept against its own AA model page: 40 families carry a real v5 read (GPT-6 Astra 52.8→57, GPT-6.1 Sol 52→55, Claude Sonnet 5.5 56→54, Claude Fable 5.1 53.4→49, Gemini 4 Argon 53→50, Kimi K3.1 Pro 55→46, GLM-5.3 44.9→32, DeepSeek V4.1 Flash 1017 45→32, Claude Haiku 5.5 43→36, Grok 4.7 46→34, Qwen3.8 Max 45.4→34, MiMo-V2.6-Pro 46→30, GPT-6 Luna 38→28, …), including two the leaderboard hides but whose pages publish values (Muse Spark 1.3 = 36, the 0902 Qwen3.8 Max page = 34).
  - **Families v5 has not re-measured are now unrated, not carried over.** A prior index's number is a different scale, not a neutral omission: the undated DeepSeek V4.1 Flash (39.0 on v4.3.2) plotted *above* its own better 1017 refresh (32.0 on v5.0) purely because one had been re-measured and the other had not. `SNAPSHOT_ROWS` is now `Option<f64>`: unrated rows keep their identity, aliases and provenance but emit no score, so they fall back to the composite's neutral prior and can never outrank a measured model. Their board evidence is preserved — the composite's AA anchor cohort is now "families AA covers" (18+ rows) rather than "families with a current-scale score", so unrating an AA number never deletes a model's harness evidence. AA's own leaderboard behaves the same way (unmeasured models show a dash), and the live overlay fills a row back in the moment AA publishes a v5 value.
  - **New model:** GPT-6.1 Terra enters at 51 (max effort), between GPT-6.1 Sol (55) and Gemini 4 Argon (50) — the cheapest top-10 model on the index at $0.96 per index task.
  - **The composite's AA calibration curve was recalibrated for the v5 scale** in the same change: the same reference classes re-anchor roughly ten points lower (leader tier 58 → ~99th percentile, Gemini-3.x-Flash class 31 → 90th, Luna/DeepSeek-refresh 28 → 80th, frontier mid-pack 23 → 68th). The open-weights frontier fell by 9-14 points while Claude Opus 5.5 stayed the leader at 58 — AA's open-vs-proprietary gap widened from 3 to 12 points.

## Notes

- The snapshot's per-bump regression tests that pinned concrete Intelligence scores were removed: every bump re-reads values, so the pins were guaranteed churn. The structural checks that remain (well-formed rows, unique normalized keys, never-shrinking table, alias/inheritance disclosures, board-name aliasing) are the ones that actually catch breakage.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test all pass. The AA-3D parser and the v5 Intelligence overlay were additionally smoke-checked against the live pages (23 AA-3D Elo rows attributed to 23 models with GPT-6 Luna fixed at 1000; 76 v5-scored models extracted, none of the dashed/hidden ones carried a stale score).

# ParetoWatch v0.30.0

## Features

- **FrontierCode 2.0 joins the board list.** Cognition shipped a new 132-task FrontierCode suite (their mergeability benchmark — maintainer-built PR tasks graded on correctness, test quality, scope discipline, and style, with every model running inside its vendor harness), and the leaderboard page now headlines it. ParetoWatch reads the suite's own data export (`/data/frontier-code-2.0/data.json`) as a new **FrontierCode 2.0** board beside the existing 1.1 one — the same Terminal-Bench 3/4 pattern, so both versions stay plottable while 2.0 is the current standard. Same parser rules as before: best `new_score` across reasoning efforts on the `main` subset, harness naming the agent row, lab colors naming harness-native creators (SWE-1.7 → Cognition). Both boards are consensus-grid members, Pareto sources, alert targets, and composite inputs.
- **The capability composite rebalanced toward code.** The weighted "average" that fuses the boards now puts ~82% of its board evidence on the agentic-coding boards, up from ~78%:
  - **Up:** SWE-rebench 0.20→0.25 (the elite uniform-harness agentic standard), Terminal-Bench 4.0 0.15→0.20 (the current Terminal-Bench), FrontierCode 2.0 enters at 0.15 (the current mergeability standard).
  - **Down:** LiveBench 0.10→0.05, AA-Briefcase 0.10→0.05, SRE Bench 0.10→0.05 (general-intelligence, knowledge-work, and reverse-engineering constructs now anchor the edges), and FrontierCode 1.1 0.15→0.10 (superseded by 2.0, kept as corroborating history).
  - Unchanged: Terminal-Bench 3.0, DeepSWE, SWE-Bench Pro at 0.15; Revelo Code Index and AutomationBench-AA at 0.05; the AA prior stays small at 0.10. The flavor machinery is untouched — harness-specific boards still demote to a third for capability questions, model-level boards for deployment questions.

## Notes

- FrontierCode 2.0's export publishes no per-task token volumes (every run's `tokens` is null), so its rows carry no cost-per-task estimate — the $/task basis simply has no FrontierCode-2.0 leg, like every board without token telemetry.
- Composite scores shift by construction: models strong on the demoted general boards rank slightly lower, models strong on the coding boards slightly higher, and a model's per-source evidence tier can thin (two-board models in the DeepSWE+LiveBench shape now disclose "sparse evidence" instead of "moderate").

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test (194 tests) all pass. The 2.0 parser was additionally smoke-checked against the live export (26 models, one `main` subset of 132 tasks, per-effort `new_score` rows).

# ParetoWatch v0.29.0

## Features

- **A "Catalog list" pricing mode joins the chart — every model billed at its published list rates.** The Filters popover's pricing row is now a three-way choice, with the old "Hide catalog-only prices" checkbox folded in as its "Live market" option:
  - **All sources** (default) — unchanged: live-market asks, with catalogue list prices filling in for models that have no live ask.
  - **Live market** — the old toggle: models without a live-market ask leave the chart so list-price orbs cannot hold a frontier spot against live asks.
  - **Catalog list** (new) — every model on the chart is priced at its published list rates, the official prices a provider or the catalogue publishes, ignoring marketplace discounts entirely. The list legs are preserved through the live-market overlay (the feed's own direct list prices when it carries them — fresher than the catalogue — else the catalogue's rates), and the cache leg prefers the catalogue's list cache price. Free catalogue listings that publish a 0.00 token pair are excluded: they have no cost to place on a price axis and would otherwise own the cheapest frontier spot for free. The result is a stable apples-to-apples frontier: models whose market asks fluctuate seller-to-seller are compared at the prices they officially cost, and catalog-only models compete on equal footing with live ones.
  - Every view discloses the mode: the status line gains a "catalog list pricing" filter entry, the detail card and frontier table switch their source label to "catalog list price"/"Catalog list", chart tooltips badge the basis, and the displayed per-leg prices are always exactly what the plotted cost bills. The historical "lowest price" line is suppressed in this mode — the history log records observed market prices, which would read as inflated "% above low" against a list price.
- **The choice persists.** `ui_state.json` carries the pricing source across restarts; files written by older versions migrate their hide toggle into the equivalent "Live market" setting.

## Notes

- Alert evaluation is untouched: rules keep billing live asks with the published fallbacks regardless of the chart's pricing source, so switching the chart's view can never re-arm or re-float an alert.
- The workload-mix cache-read fallback (10% of the input price by default) also applies in catalog mode when neither the catalogue nor the market publishes a cache rate — the same published-first rule as everywhere else.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test (193 tests) all pass.

# ParetoWatch v0.28.0

## Features

- **Speed numbers you can trust: AA's standardized benchmarks are now the primary speed figures.** The Surplus market feed's tok/s and TTFT turned out to be coarse histogram-bucket midpoints — all 136 measured markets share just 21 distinct throughput values (19 different models "measure" exactly 73.3 tok/s), and 178 markets collapse into 15 distinct TTFT values — so small differences between models are literally invisible in that data. Artificial Analysis measures the same constructs properly, and their leaderboard payload — the exact page the app already downloads every six hours for the Intelligence Index — carries per-model medians with full precision: median tokens/second with p05/p25/p75/p95, median time-to-first-token with percentiles, and end-to-end response time, all under their uniform controlled protocol (161 records folding to 99 model families on the current board, every value distinct). Zero new HTTP requests:
  - **Models tab**: the tok/s and TTFT columns now show AA's standardized medians wherever the model matches, with the distribution (p05–p95) and the effort variant in the hover. Models AA doesn't track fall back to the live-market bucket, marked with † and a hover saying plainly that it's a coarse pooled midpoint. Sorting and the Speed filter test the resolved figure — AA first, market bucket second — so filtering at ≥100 tok/s now means "AA measured ≥100".
  - **Pareto detail card**: the speed line shows both sources — AA's standardized read first, the market buckets after it under a † marker ("market buckets · 24h"), so the standardized and marketplace-reality numbers sit side by side instead of being confused for each other.
  - **Cost calculator**: an "AA speed" line (median tok/s · TTFT · end-to-end, p05–p95 band in the hover) above the per-provider route grid, so the standardized reference and the Surplus-route reality are one glance apart.
  - The table rides the benchmark cadence (one leaderboard download yields both the Intelligence Index and the speed reads), persists in its own disk cache (`aa-speed.json`) so restarts start warm, and the footer discloses coverage ("AA speed benchmarks: N models").
- **Variant folding for speed deliberately differs from the Intelligence Index.** AA lists many models per effort variant, and throughput barely moves between variants — but time-to-first-token at max effort includes queue/fallback time that scales with effort (Claude Opus 5.5 measures 9 s TTFT at low effort and 706 s at max on the same board). Speed therefore folds to the calmest variant — bare entry first, then low→max efforts — while intelligence keeps preferring max effort; the chosen variant is disclosed in every hover.

## Notes

- The quote→family join reuses the benchmark matcher (exact canonical key, then the 0.80 fuzzy bar with creator compatibility and the release-tag fallback), so a model matches the same AA family its benchmark scores do.
- AA's speed is measured under their harness (standardized prompts, controlled generations), not on Surplus routes — it answers "how fast is this model", while the market buckets and the per-provider route grid answer "what does traffic on this marketplace actually see". The three are now visually distinguished everywhere they appear.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test (190 tests) all pass. The parser was additionally smoke-tested against the live leaderboard payload (99 families, all values distinct, effort folding verified).

# ParetoWatch v0.27.0

## Features

- **Speed analytics are in.** The market feed turns out to carry route telemetry for every live market (market-wide median tokens/second, median time-to-first-token, uptime, and the streaming sample counts behind them, all over a rolling 24h), so the existing 30-second poll now picks them up for free — no extra requests:
  - **Models tab**: two new sortable columns — **tok/s** and **TTFT** — beside the request/volume telemetry, with hovers disclosing the sample counts and uptime. tok/s sorts fastest-first by default (higher is better there) and unmeasured rows sink in *both* directions; TTFT sorts snappiest-first like the price columns.
  - **Filter by speed**: a Speed row joins the Filters popover — Any / Measured / 25+ / 50+ / 100+ / 150+ tok/s, cutting the slow tail or finding exactly the models Surplus has speed data for (~136 of 458 markets currently measure throughput). Persisted with the rest of the session view.
- **Per-provider breakdowns, fetched on demand.** Surplus's Provider Performance API (`/api/analytics/performance/{model_id}`, no bulk endpoint, no auth) splits that market-wide median by provider route: tok/s, TTFT p50, p95 total latency, uptime, requests, per provider. Rather than sweeping hundreds of per-model URLs, ParetoWatch fetches a model's breakdown when you actually look at it — selecting it on the Pareto chart, loading it in the cost calculator, or expanding its New-listings card — and shows a spinner while the pull lands. Rows carry their own fetch time:
  - A cached pull older than 15 minutes refetches on selection; everything cached is re-pulled by a background sweep every 6 hours (the benchmark cadence); a failed pull backs off 10 minutes instead of hammering a dead endpoint.
  - The rows persist in a new disk cache (`performance.json` beside the benchmark cache), so a restart starts from last session's analytics — the startup status line says so alongside the benchmark-cache note, and the footer carries a running "Route analytics: N models · fetched on demand · newest X ago".
- **Where the per-provider numbers show up:**
  - **Cost calculator**: a "Route performance · 24h" grid under the provider picker — every observed route, busiest first, with the billed provider's row bolded and dotted, so "cheapest ask" and "fastest route" can be weighed in one place.
  - **Pareto detail card** (and the shared Market-quality grid, so the New-listings cards get it too): a market-wide "Speed: N tok/s · TTFT Xs · N% uptime" summary line, plus tok/s · TTFT p50 · uptime columns appended to the per-provider ask grid whenever the model's breakdown is cached.
  - **Models tab provider hover**: each provider in the hover now carries its route's tok/s and TTFT when the breakdown is cached.

## Notes

- The market-wide speed numbers are medians of observed traffic, not advertised limits — a market with no streaming telemetry in 24h (or a catalog-only row) honestly shows "—". Surplus publishes no mean tok/s or mean TTFT; the medians and percentiles here are the same statistics their model pages and API expose.
- Provider names in the performance payload share the namespace with the market feed's provider rows, so the join is a direct name match; rows join under the same normalization rule as the market overlay.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test (185 tests) all pass.

# ParetoWatch v0.26.1

## Fixes

- Dropped the colour-dot preview that sat in front of the "Providers ▾" button. Unlabelled dots could not actually map a colour to a provider (the popover does that), so the strip is now just the button — quieter, nothing functional lost.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test (175 tests) all pass.

# ParetoWatch v0.26.0

## Features

- **The main screen got a full go-over: three dense control rows collapsed into one compact toolbar.** The Pareto tab's toolbar had accreted a row of axis selectors plus four inline workload drag fields, a second row of comparison/market-quality combos, and a third row of modality/safety/search/zoom controls — six-plus wrapped lines of chrome above the chart. It is now:
  - **One toolbar row** holding only the things that reshape the chart on every use: the Price axis selector, the Benchmark selector (LiveBench's Quality metric appears beside it when relevant), the search box with its inline clear button, two popover buttons, and Reset zoom.
  - **Price metric and cost basis merged into one selector** — "Blended · $/1M", "Blended · est. $/task", "Input · $/1M", "Output · $/1M" — since the per-task basis only exists for the blended metric, the old side-by-side combo pair mostly offered impossible combinations. Each raw board's fixed metric (Result@1, pass@1, Elo…) moved from an inline label to a hover on the Benchmark selector.
  - **A "Filters · N ▾" popover** (with a live count of active filters) carrying the comparison basis, market-quality bar, modality, safety, the common-scaffold picker, and the log-axis / hide-catalog-only toggles. Options render as segmented button rows rather than nested combo boxes, so picking several filters never dismisses the panel; it closes only on an outside click or Escape.
  - **A "Workload mix ▾" popover** (replacing the four inline weight fields) with the fresh-input / cache-read / output / assumed-cache-% drag values, the Settings tab's Agentic / No-cache / Balanced presets, a live "Current mix: N% / N% / N%" readout, and Apply (with the ✓ confirmation and an ● on the toolbar button while edits are unsaved).
  - **The status line under the chart now lists every non-default filter** ("Filters: Best available agent · trusted · catalog-only hidden"), so a thin chart always says why it is thin.
- **The creator legend shrank from up to three wrapped chip rows to one strip.** A colour-dot preview of the visible providers plus a "Providers ▾" button opens the popover with the full clickable chip grid (click to hide/show a provider's models) and new Show all / Hide all shortcuts — Hide all enabling focus-one-provider workflows. The strip button reads "Providers · 2/24 hidden ▾" while any are hidden. (The legend was previously labelled "Groups"; it is now "Providers" everywhere, including the hidden-count status line and the all-hidden empty-state message.)
- **Models tab matches**: the five secondary selectors (Creator, Source, Modality, Safety, Cache pricing) fold into the same "Filters · N ▾" popover beside the search box, with the creator picker as a scrollable single-choice list with per-provider counts.
- Smaller polish: the selected-model detail card gained a ✗ clear-selection button in its header; the chart-interaction hint line is now quiet small grey text instead of a full-size row; the top-bar status text no longer shouts at body size; and the plot claims a slightly larger share of the window now that the chrome above it is one row (0.55→0.58 of the viewport height).

## Notes

- The popover panels are a deliberate middle ground between menus and dialogs (egui `Popup` with close-on-outside-click): drag values, checkboxes, search fields, and chip grids stay interactive in place instead of dismissing on first click the way menu items do.
- Nothing about the persisted UI state changed: `hidden_groups` keeps its field name and on-disk key, so restored sessions (hidden providers, filters, selection) carry over untouched.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test (175 tests) all pass.

# ParetoWatch v0.25.0

## Features

- **New listings gets its own pane in Activity.** A third sub-tab — "New listings (N)" — collects every model the persistent history log first saw inside a selectable window (24h / 7 days / 30 days / all time, persisted with the rest of the session view). "New" survives restarts by construction: the same event log that feeds "new model listed" alerts records each model's first-ever sighting, so a relaunch never re-flags the catalogue and the button's count is the true number of first sightings in the window. When the history log itself is younger than the window, the pane says so ("History log begins … — models listed before that were never recorded as new") instead of implying the whole catalogue just appeared.
- Each listing is a card with the full first-impression dossier:
  - **Pricing as listed** — workload-blended $/1M beside the raw input / cache / output legs, live-market vs catalog, current discount, free-offer badge, 24h request and volume telemetry, vision/uncensored flags, and the first-seen timestamp with a live age band (NEW badge under 48h).
  - **Benchmark coverage** — "benchmarked on N of 13 boards" per card, counted with the exact same matching rules as the consensus grid so the badge and the grid can never disagree; unbenchmarked models say so explicitly instead of silently missing from the Pareto chart.
  - **Expandable detail ("▸ Benchmarks & history")** — the blended price step-chart since listing with the all-time low and the recorded price-change count; daily volume and requests-per-day mini charts once two telemetry days exist; the full source-by-source consensus grid (percentile, rank, score, matched row across all 13 leaderboards); and every provider ask in the model's market with workload pricing (the Pareto detail card's market-quality section, now shared).
  - **One-click cross-links per listing** — show it on the Pareto chart, open it in the History tab, pin a floating price widget, or arm a price-threshold / any-change / all-time-low alert straight from the card.
- Performance: listing rows rebuild only when data actually changes (price/board version or comparison controls); board-coverage counts are computed lazily for the rows on screen and memoized per data version; and the all-time view caps at the newest 300 cards (disclosed on screen when trimming).

## Fixes

- `cached_consensus` now takes the quote directly, so its single-slot cache is shared cleanly by the Pareto detail card and the listing cards; the market-quality provider grid was extracted from the Pareto detail card for reuse.

## Validation

Formatting, locked check, locked Clippy with warnings denied (`--all-targets`), and locked test (175 tests) all pass.

# ParetoWatch v0.24.0

## Features

- **New benchmark board: SRE Bench (Vals).** vals.ai's agentic software-reverse-engineering benchmark joins the consensus grid, the composite, the Pareto board list, and the alert source picker: models must figure out what a real-world, contamination-free binary does without its source code, so the board is a security-adjacent sibling of the agentic coding boards. Vals runs every model under its own standardized protocol (uniform harness, like SWE-rebench), so it is fully weighted in both composite flavors; its mid-tier 0.10 weight reflects that reverse engineering is adjacent to, not the same construct as, agentic coding. The fetcher reads Vals' hashed `benchmark_view_sre_bench.*.json` data file, re-extracting its URL from the page HTML on every fetch because the hash changes with each update; rows carry the reasoning effort (and agent harness, when published) per model.

## Validation

Formatting, locked check, locked test (171 tests + 1 live vals.ai fetch test), and Clippy with warnings denied all pass. The live fetch returns all 35 leaderboard rows.

# ParetoWatch v0.23.0

## Features

- **The whole working view now survives restarts.** A new `ui_state.json` (beside `config.json`) persists every durable UI preference and restores it on launch: the active tab and Activity pane, the Pareto chart's price metric, cost basis, benchmark source and metric, comparison mode and scaffold, liquidity/modality/uncensored filters, the hide-catalog-only toggle, log-price axis, legend chips toggled off, the selected model, the Models tab's creator/source/modality/uncensored/cache filters and sort column+direction, the cost calculator's model and provider — and **the pinned price widgets**, which re-spawn automatically once the first price snapshot arrives (models that left the catalogue are skipped silently). Writes happen only when something actually changed, so a force-killed session loses at most its final moments.
- Deliberately NOT persisted: search boxes, the half-composed alert form, and per-frame caches — a stale search filter would hide models on reopen with no visible reason. `config.json` keeps its role as the deliberate-settings file (poll interval, weights, alerts, quiet hours); `ui_state.json` is the session view. Missing, corrupt, or version-drifted state files fall back to defaults.

## Validation

Formatting, locked check, locked test (169 tests), and Clippy with warnings denied all pass.

# ParetoWatch v0.22.0

## Features

- **Benchmark boards now survive restarts.** Every fetched board is persisted to a disk cache (atomic temp-file write, `%LOCALAPPDATA%/ParetoWatch/cache/benchmarks.json` on Windows) each time a source updates, and startup seeds the previous session's boards on top of the bundled AA snapshot — a restart used to lose every live board until the next six-hour refresh, and now the chart, composites, and alerts start from real data immediately (status line discloses "Loaded cached benchmark boards (saved …) — refreshing…"). The cache is best-effort by design: corrupt, missing, or version-drifted files are ignored and fresh fetches take over; the AA source's own bundled snapshot remains the always-available floor.
- **Hide any model from the Pareto frontier.** Select a model and use the new "⊖ Hide from frontier" button in its detail card (next to the 🔔 alarm menu): the orb stays on the chart, faded, but the frontier line reroutes around it. Frontier entry/exit alerts ignore hidden models too — they cannot enter or leave a line they are not part of — while cheapest-above-score alerts deliberately keep considering them (price shopping is independent of the line). The toolbar shows "N models hidden from the frontier (faded)" with a "Show all on frontier" restore button, and per-model restore is the same detail-card button ("⊕ Show on frontier"). The hidden set persists in settings like every other preference, and toggling it rebuilds the chart, composite, and alert-status caches immediately.

## Fixes

- `semantic_alert_status` now takes the settings bundle instead of four loose weight arguments (arity lint).

## Validation

Formatting, locked check, locked test (168 tests), and Clippy with warnings denied all pass.

# ParetoWatch v0.21.0

## Features

- **The main AA Intelligence Index is now automated — no API key.** The leaderboard page (`artificialanalysis.ai/leaderboards/models`) embeds every CURRENT model with its `intelligenceIndex` (plus an `intelligenceIndexIsEstimated` flag) in its server-rendered RSC payload, so one plain HTML request refreshes the whole frontier every six hours. The bundled snapshot becomes the offline BASE of a hybrid:
  - live non-estimated values replace the bundled score for the family — exact canonical key first, then the 0.80 fuzzy bar (the leaderboard drops parameter suffixes AA's own snapshot carries, e.g. "Nemotron 3.5 Lightning" vs "... 30B") — and the row name re-tags from "snapshot 2026-10-23" to "live <today>";
  - variant policy mirrors the snapshot's: prefer the best reasoning effort the page lists (max > xhigh > high > medium > low), fall back to the bare entry, and only then to an explicit non-reasoning run;
  - same-weights SKU aliases (`GPT-6.1 Sol Pro`, the Contributor SKUs, ...) follow their base variant's live value, keeping their inheritance disclosure;
  - current models the payload rates that the snapshot never curated get fresh "live" rows — Muse Wonder Full (AA 55.8) enters the composite at #2 on real measurements, with no Surplus listing to plot until one exists;
  - everything the payload cannot see — legacy families (GPT-5.2, Opus 4.x, Grok 4.6, GLM-5.2 ...), ~proxy rows, AA "~est" values — keeps the bundled read, and a fetch failure degrades to exactly today's behavior (the plain bundled snapshot). This source can no longer fail.
- The source joined the periodic benchmark refresh (`remote_sources`), so the app's startup seed of bundled rows is replaced by overlaid rows within the first refresh cycle. Labels updated: "Artificial Analysis (live + snapshot)", metric hint "Intelligence Index (live + snapshot fallback)". Manual snapshot bumps remain for what automation cannot do: legacy-row re-reads, new-family curation (proxy/alias/unrated policy), and the calibration anchors — the snapshot header documents the new division of labor.

## Validation

Formatting, locked check, locked test (166 tests), Clippy with warnings denied, and the live-data smoke test all pass. The smoke run shows the overlay live: AA rows carry fresh decimal reads (Opus 5.5 57.62 vs the bundled 58 integer), Muse Wonder Full joined, and the composite leader (Claude Opus 5.5, 99.5) is unchanged.

# ParetoWatch v0.20.0

## Features

- **Three new live benchmark boards** join the composite, all public pages needing no API key (fetched on the same six-hour cycle as the rest, in parallel with the price loop). The composite now fuses eleven boards plus the AA prior.
- **AA-Briefcase** (`artificialanalysis.ai/evaluations/aa-briefcase`, weight 0.10) — Artificial Analysis's knowledge-work benchmark: Elo ratings from blind pairwise comparisons on long, multi-week professional tasks with a **private task set**, so the number is contamination-resistant by construction. The page renders a plain server-side table (currently ~114 models; Claude Sonnet 5.5 leads at Elo 1816), and effort variants of the same model collapse to the best one. This is one of the flagship components of the Intelligence Index the app already trusts as its bundled prior — and it makes the snapshot header's old claim that AA-Briefcase results "live on boards the app fetches live" finally true.
- **AutomationBench-AA** (`artificialanalysis.ai/evaluations/automationbench-aa`, weight 0.05) — AA's long-horizon office-automation board; the headline is the *partial score* (how much of each task's objective tree completed with no violations). The page embeds its data as escaped JSON in the RSC payload; scores are attributed to the nearest preceding model `shortName`, and the parse is anchored to reality: Gemini 4 Argon reads exactly the 77.5 AA's changelog headlines for it. Both AA boards run every model under AA's own standardized protocol, so they count as model-level (full capability weight) — but they share a publisher with the AA prior, hence the deliberately modest weights (0.10/0.05, LiveBench/Code-Index tier).
- **SWE-Bench Pro V2 HARD** (`labs.scale.com/leaderboard/swe_bench_pro_public_v2`, weight 0.15) — Scale's long-horizon SWE benchmark: 1,865 tasks across 41 professional repositories, third-party run under a locked protocol, copyleft-sourced public split (contamination-resistant by design), and unsaturated where SWE-bench Verified topped out (~97% and retired by community consensus). No hidden XHR needed: the leaderboard's default HARD tab is server-rendered with `data-model-name` markers, so the fetcher is a plain HTML read. Rows score model+harness pairings (`Opus 5 (Claude Code) xhigh` → 98.0, `Gemini 4 Argon (mini-swe-agent) high` → 92.2), so the board joins the harness-specific family like FrontierCode — full deployment weight, demoted for capability — with the harness carried in the row's `agent` field.
- Fetcher-local display aliases: the AA boards and Scale name two models differently from Surplus — `Inkling` → `Thinking Machines: Inkling` (the creator prefix is not one benchmark matching strips) and Scale's `Muse Wonder 1.0` → `Muse Wonder`. The worker's benchmark refresh loop, the Models/consensus grid, the Pareto source selector, alerts, and the settings source list all pick the new boards up automatically via `remote_sources`/`display_sources`.
- The live smoke test now fetches all eleven sources; the composite leader is unchanged (Claude Opus 5.5 at 99.4 — the Briefcase Elo leader, Sonnet 5.5, stays #2 on the broader consensus), while Muse Wonder climbs to #4 on strong new-board evidence.

## Validation

Formatting, locked check, locked test (162 tests), Clippy with warnings denied, and the live-data smoke test (AA snapshot 170, AA-Briefcase 114, AutomationBench-AA 30, SWE-Bench Pro 16, LiveBench 49, FrontierCode 46, Terminal-Bench 4 35 rows) all pass.

# ParetoWatch v0.19.2

## Updates

- **AA Intelligence Index snapshot fully re-read** from v4.3.2 (read 2026-10-23, second same-day bump) to v4.3.2: the first full-table re-read since the September v4.3 rebaseline, after Artificial Analysis shipped a leaderboard update. Every one of the snapshot's rows was fetched from its live AA model page and compared against the stored value. The index revision, scale, and leader are unchanged — Claude Opus 5.5 still leads at 58 — so `AA_CALIBRATION_POINTS` keeps its anchors. The leaderboard itself now defaults to a Status filter showing only Current models (133 ranked); older models are hidden from the table but their pages still live, and the sweep verified them against the pages directly — GPT-6 Sol re-read unchanged at 48 (AA marks it "no publicly available API"; its new unevaluated "Daybreak Blue" variant has no Surplus listing and gets no row).
- **Thirty-four families moved to their live displays** after drifting past rounding since their reads — mostly a single point: GPT-6 Luna 37 → 38 (its Pro SKU inherits), MiniMax-M3 29.6 → 29, GPT-5.5 Instant 26.8 → 26, Qwen 3.7 Plus and Hy3 25.8 → 25, GPT-5.4 Mini 24.6 → 24, Kimi K2.5 and GLM 5V Turbo 23.5 → 23, Gemini 3.5 Flash Lite 22.7 → 22, Grok 4 22.5 → 22, Qwen3.6 27B 21.9 → 21, Qwen3.5 397B A17B 19.1 → 18, Qwen3.6 35B A3B 18.8 → 18, Muse Glimmer 30B 18.1 → 17, Gemini 2.5 Pro 16.7 → 16, Nemotron 3.5 Lightning 30B and Nemotron 3 Super 120B 13.6 → 13, Qwen 3.7 Max 29.9 → 29, GPT-5.5 38.6 → 38, DeepSeek V4.1 Flash 39.5 → 39, Qwen3.5 Flash 12.5 → 12 (the Omni Flash proxy source), Qwen 3.5 9B 13.7 → 11, Qwen3 Coder Next 10.1 → 9, Mistral Small 4 and Mercury 2 11.5 → 11, Llama 4 Scout 6.5 → 6, and Ministral 3 8B 5.5 → 5.
- **Four families moved for structural reasons.** AA folded the DeepSeek V4 Flash and V4 Pro canonical pages onto their dated refresh builds (the same fold DeepSeek R1 0528 got): the undated rows now read the 0731/0813 measurements (V4 Flash 24.6 → 34, V4 Pro 30.9 → 36) and the dated rows re-read 34/36 on the same page. Grok 4.1 Fast's reasoning evaluation is gone from AA — only the non-reasoning run remains — so the row falls back to 11 per the snapshot's no-reasoning-run policy. Qwen3 VL 235B A22B and Nemotron Nano 12B v2 likewise lost their reasoning pages and read the instruct/non-reasoning runs (10 and 6).
- **New snapshot rows**: **DeepSeek V4.1 Flash Uncensored** (45, `~proxy`: dealignai's uncensored finetune of the 1017 build, listed 2026-10-21 — the listing names its base checkpoint, so it proxies the 1017 row exactly the way Abliterated Large V2 proxies GLM-5.3, and the app's uncensored flag marks it 🔓 independently of the proxy), **MiMo-V2.6-Flash** (38, eight under the Pro sibling — AA finally published the Flash page the unrated list had been waiting for), and **Thinking Machines: Inkling** (25 at xhigh, the only effort AA measured; the Surplus listing has been live since July as an auto-proposed SKU with real asks. Inkling Small — 26 — is a separate SKU Surplus does not list, so it gets no row). The other 2026-10-21/22 Surplus listings are image-generation models the intelligence index does not rate.
- **Rows removed**: AA deleted the undated `qwen3-8-flash` page (404; only the distinct Aug-26 `qwen3-8-flash-next` preview remains rated), so the **Qwen3.8 Flash** row and the **Qwen3.8 Omni Flash** row that proxied it lost their rows rather than keeping stale reads — the GLM-4.5 precedent — and both undated Surplus SKUs fall back to the composite's neutral prior.
- **GLM-4.7-Thinking** joined `SAME_WEIGHTS_SKU_ALIASES`: AA folded its page into the base GLM-4.7 page, so the SKU now inherits the base's board evidence exactly like DeepSeek R1 0528. Four other pages were retitled onto dated/renamed builds with unchanged values (verified, not moved): Gemini 3 Flash Preview → the GA reasoning page (26), MiMo-V2.5 → its dated 0424 page, Grok Build 0.1 → 0616, and Grok 4.20 Beta → the 0309 v2 build.

## Validation

Formatting, locked check, locked test, Clippy with warnings denied, and the live-data smoke test all pass.

# ParetoWatch v0.19.1

## Fixes

- **The same model could show two different Composite scores when Surplus sells its weights as two SKUs.** Reported 2026-10-23 with Muse Spark 1.3: "Meta: Muse Spark 1.3 Contributor" showed Composite 85.4 while "Meta: Muse Spark 1.3" — literally the same checkpoint — showed 70.9. The composite joins boards by exact canonical key, and no leaderboard ever lists the Contributor variant, so its key carried only the AA prior (insertion-ranked 48 into the elite cohort → the 85.4 the v0.18.0 smoke run already printed); when the v0.19.0 LiveBench 2.0 migration added a `Muse Spark 1.3` row, the base key alone absorbed that board evidence and pulled down to 70.9. The fuzzy quote join the consensus grid uses never had this problem — only the composite's keyed join did. The GPT `pro` execution modes already solved this exact shape through `INHERITED_EXECUTION_MODES`; that table is now **`SAME_WEIGHTS_SKU_ALIASES`** (SKU, base variant, what the SKU is) and the composite's per-source alias pass copies the base variant's rows onto the SKU key in every board, so same-weights SKUs rate identically while native SKU rows still win when a board does list one.
- Audited the whole snapshot for other same-weights pairs with the same latent split and registered four more: **GLM-5.3-FlashX** (GLM-5.3-Flash served at up to 200 tok/s — previously only `~proxied` for AA with no board inheritance, since stripping `flashx` would collapse onto GLM-5.3, the wrong base), **DeepSeek R1 0528** (the refresh AA folded into the base DeepSeek R1 page, so both Surplus SKUs serve the same weights), **Mistral Small 3.2 24B Instruct** (the open-weights listing name of Mistral Small 3.2), and **Qwen3 Coder 480B Turbo** (the 480B checkpoint served faster, the same relationship the prime/ultraspeed wrappers have). Same-weights pairs that differ by *build* are deliberately not aliased — Qwen3.8 Max (0902) vs the deprecated undated 0803 row, and the dated DeepSeek refreshes, keep separate measurements. No AA scores moved; the row-name disclosure now reads "inherited from <base> — <what the SKU is>; same weights, not separately benchmarked".
- New regression test drives every alias pair through the composite with base-only board evidence and asserts identical scores for both the composite rows and the joined quotes.

## Updates

- AA Intelligence Index snapshot bumped from v4.3.2 (read 2026-10-20) to v4.3.2 (read 2026-10-23). The index revision, scale, and leader are unchanged — Claude Opus 5.5 still leads at 58 — so `AA_CALIBRATION_POINTS` keeps its anchors and only the release's rows moved.
- New snapshot rows for AA's 2026-10-22 release: **inclusionAI: Ling 3.1 Flash 1019** (44 — the 1019 dated refresh of the Flash family, three over the undated build's 41, which re-reads unchanged. The release tag stays in the key so the undated row keeps its own measurement, and the row lands ahead of its Surplus listing — the catalog still carries only the undated `ling-3.1-flash` SKU — the same way Gemini 4 Argon and Mistral Large 4 did) and **Meta: Muse Spark 1.2 Contributor** (39.8, the 1.2 weights; Surplus lists `muse-spark-1.2-contributor`, and the SKU — the sibling of the 1.3 Contributor bug above, surfaced by the same audit's catalog sweep — now carries the 1.2 measurement and inherits board evidence through `SAME_WEIGHTS_SKU_ALIASES` instead of joining the 1.2 rows through the 0.80 fuzzy bar).
- **NVIDIA Nemotron 3.5 Super VL** re-read 25 → 26: the page firmed past rounding since the 2026-10-17 entry read, matching AA's 2026-10-15 changelog number (still past the Nemotron 3 Ultra 550B's 23.4). Spot-checks of the other recently moved families found no further drift (GPT-6 Sol 48, Muse Spark 1.3 48, undated Ling 3.1 Flash 41), and AA's 2026-10-13..15 evaluations of models with no Surplus listing (Muse Wonder Full, Solar Pro 4, Bolt 74B-A9B) need no rows.

## Validation

Formatting, locked check, locked test (152 tests), and Clippy with warnings denied all pass.

# ParetoWatch v0.19.0

## Fixes

- **LiveBench had been dead since the `LiveBench/new-livebench` GitHub repository was deleted** in the project's October 2026 consolidation — the fetcher 404'd on `constants.js`, so the board silently contributed nothing. LiveBench now serves everything from livebench.ai itself, and the fetcher was migrated to the **LiveBench 2.0 boards**: it reads the SPA homepage for its app-bundle path, scans the bundle for the newest `YYYYMMDD` release label (the same read-a-JS-file approach the old `constants.js` flow used), and pulls `data/<label>/table.csv` + `categories.json` from the site. The 2.0 category set replaces v1's "Agentic Coding" with **"Long Agentic"** (long-horizon agentic work), which now feeds the agentic metric with an overall-mean fallback so a release without that column still maps; the legacy v1 question-set boards are gone from the site's navigation and are no longer fetched. The restored board already rates Beam 1.0, MiniMax M3.1 Flash, Muse Spark Open, and DeepSeek V4.1 Flash 1017 (49 rows in release 20261014).
- Cache-read pricing follow-up to v0.18.2: the market feed's provider rows never publish a per-provider cache ask (verified 2026-10: 0 of ~1.3k rows), so the quote's cache leg now falls back to the **market-wide best cache ask** — the rate marketplace receipts actually bill — before the catalogue list price or the assumed share is ever consulted. The overlay logic was extracted to `apply_market_overlay` unchanged in behavior apart from that fallback.

## Updates

- AA Intelligence Index snapshot bumped from v4.3.2 (read 2026-10-17) to v4.3.2 (read 2026-10-20). The index revision, scale, and leader are unchanged — Claude Opus 5.5 still leads at 58 — so only the new-model rows were read fresh and `AA_CALIBRATION_POINTS` keeps its anchors.
- New snapshot rows for the Surplus listings of 2026-10-18..10-20: **MiniMax M3.1 Flash** (43, the single max-default measurement — thirteen over MiniMax-M3 and MiniMax's strongest row on the index), **Qwen3.8 Max (0902)** (45.4, reading the canonical page AA re-pointed at the 0902 snapshot; the old undated 0803 build is deprecated at 40.15 and Surplus delisted the undated SKU, but the undated row stays so undated leaderboard slugs keep joining), **inclusionAI: Ling 3.1 Flash** (41; `inclusionAI` is not a stripped creator prefix, so the row carries the display prefix to exact-join, same as Cohere/Inception), **Reflection: Beam 1.0 501B A23B** (30, the open-weights 501B A23B reasoning model), **Muse Spark Open** (39, read at xhigh — the only effort AA measured for Meta's open-weights coding SKU), and **GLM 5.3 FlashX** (41.9, `~proxy`: GLM-5.3-Flash served at up to 200 tok/s — the listing names the base checkpoint, but `flashx` cannot be a stripped deployment token because that would collapse the key onto GLM-5.3 (44.9), the wrong base).
- **Qwen3.8 Max Prime** (higher-throughput same-checkpoint SKU) inherits the base row through the stripped `prime` token exactly like GLM 5.3 Prime — no row of its own. **DeepSeek V4.1 Flash 1017** was re-read 40 → 45: AA firmed its max-effort measurement three days after entry, the same past-rounding drift Muse Spark 1.3 needed. The remaining 2026-10-18 listings are unrated and documented in the snapshot header: Qwen3.7 Flash (AA rates the 3.7 Plus/Max tiers but has no Flash page), LiquidAI's LFM2.5-24B-A2B (AA's LFM2.5 pages cover only the 1.2B–8B small models), Moondream 3 Preview / 3.1 (vision-language; no AA pages), Pareto 26.9, and Elorian's Glimpse.

## Validation

Formatting, locked check, locked test (150 tests), Clippy with warnings denied, and the live-data smoke test all pass. The smoke run pins the composite leader — Claude Opus 5.5 — with all eight sources fetched (AA snapshot 167 rows, LiveBench 49 via the new 2.0 endpoint, FrontierCode 46, Terminal-Bench 4 35) and the new rows joining the live boards.

# ParetoWatch v0.18.2

## Fixes

- **Cache reads were billed at the full input price whenever no cache ask was published.** Roughly half the catalogue publishes no cache rate (200 of 451 `/v1/models` rows; 199 of 413 market rows carry no cache ask from any provider), and for every one of those models the blended price — chart, Models tab, pinned window, history charts, workload discounts, and every alert evaluation — priced the cache leg at 100% of fresh input. Billing evidence says that is far off: inverting a month of AA usage-dashboard "direct cost" rows against the feed's list prices puts real cache reads at 5–27% of input (Grok 4.6 inverts to 24.8% against its published 25%; GPT-6.1 Sol to 4.5% against 5%; Abliterated Large V2 to $0.2977/M against its published $0.30 — exactly 10% of its $3 input). Cache-read pricing now resolves **published numbers first**: the selected provider's own ask, then the market-wide best cache ask, then the model's catalogue list price — `catalog_cache_read` is newly preserved through the market overlay instead of being overwritten by an empty provider ask — and only when nothing at all is published does it assume a share of the input price.
- New setting: **"Assumed cache-read price (unpublished)"** — the share of the fresh-input price billed for cache reads when a model publishes no cache rate anywhere. It sits in Settings beside the workload weights and inline in the Pareto chart's weights row, defaults to 10% (the classic Anthropic/DeepSeek/GLM convention and the center of the observed range), and accepts 0–100 — 100 reproduces the old bill-at-input behavior. Existing configs load with the 10% default. The Models-tab calculator now labels its cache rate by source — provider ask, market-wide best, published catalogue rate, or assumed share — and shows the assumed tick inline, and the blended column's tooltip documents the whole fallback chain.

## Validation

Formatting, locked check, locked test (143 tests), and Clippy with warnings denied all pass.

# ParetoWatch v0.18.1

## Updates

- AA Intelligence Index snapshot bumped from v4.3.2 (read 2026-10-15) to v4.3.2 (read 2026-10-17). The index revision, scale, and leader are unchanged — Claude Opus 5.5 still leads at 58 — so only the new-model rows were read fresh and `AA_CALIBRATION_POINTS` keeps its anchors.
- New snapshot rows for the Surplus listings of 2026-10-15..10-17: **DeepSeek V4.1 Flash 1017** (40 — the 1017 dated refresh of the V4.1 Flash family, five weeks after the 0910 build the undated row reads; a point over the family's 39.5 v4.3 read and just under Gemini 3.8 Flash, keeping the family the value pick at its $0.15/$0.60 launch pricing. Like the V4 Flash 0731 build, the release tag stays in the key, so the undated family row keeps its own measurement) and **NVIDIA Nemotron 3.5 Super VL** (25 — the 3.5 generation's Super tier with native vision input, listed the evening of 2026-10-15 hours after that day's read; past the Nemotron 3 Ultra 550B's 23.4 as NVIDIA's strongest row on the index. `vl` names the model rather than a deployment wrapper so it survives key normalization, and the `nvidia` creator prefix strips so the "NVIDIA: " Surplus display name joins exactly).
- **Mistral Large 4** priced its matrix at $0.0000 across the board — a 100%-off launch window for AA's "Le Chonk" — so the existing Preview-read row (38, added in v0.18.0 ahead of purchasable asks) finally carries live asks at literal zero. No code changed for it: the market parser already treats $0 token asks as real free offers (`free_offer_listed`) rather than dropping them, so the model simply anchors the cheap end of the frontier.

## Validation

Formatting, locked check, locked test (140 tests), Clippy with warnings denied, and the live-data smoke test all pass. The smoke run pins the composite leader — Claude Opus 5.5 at 99.3, unchanged — with all eight sources fetched (AA snapshot 161 rows, LiveBench 71, FrontierCode 46, Terminal-Bench 4 35) and both new rows joining below the printed top ten.

# ParetoWatch v0.18.0

## Updates

- AA Intelligence Index snapshot bumped from v4.3.2 (read 2026-09-30) to v4.3.2 (read 2026-10-15). The index revision, scale, and leader are unchanged — Claude Opus 5.5 still leads at 58 — so only the new-model rows were read fresh and `AA_CALIBRATION_POINTS` keeps its anchors.
- New snapshot rows for the Surplus listings of 2026-10-07..10-15: **Claude Haiku 5.5** (43, read at max effort — the same page configuration its Sonnet/Opus 5.5 siblings use; 26 points over the 4.5 sibling, between GPT-5.6 Sol and GPT-5.6 Terra, and above GPT-6 Luna), **Muse Wonder** (52 at max, #9 of 216 — Meta's API-available half of the Wonder launch, between Gemini 4 Argon and GPT-6.1 Sol; the stronger Muse Wonder Full, 56 tying Sonnet 5.5, has no public API and no Surplus listing, so it gets no row), **Mistral Large 4** (38, read off the Preview release dated 2026-10-06 — the only version AA rates — twenty-eight over Mistral Large 3 and the strongest non-US/China model on the index; the Surplus price matrix is still unpriced, so the row lands ahead of purchasable asks), and **Abliterated Large V2** (44.9, `~proxy`: Abliteration AI's GLM-5.3 with the refusal directions ablated out of the weights plus a post-ablation finetune — the listing names its base checkpoint, so unlike derivative builds such as Ember-1 it proxies the GLM-5.3 row instead of sitting unrated; AA rates no page).
- The half-price **Claude Haiku 5.5 (batch)** SKU inherits the base row exactly: benchmark matching now strips the `batch` deployment token alongside the speed/prime wrappers, because batch serves the same weights over the Batch API — an execution mode, not a distinct model. **Muse Spark 1.3** was re-measured at 48 at max for the Wonder launch (the stored 45.2 v4.3 read had drifted well past rounding), so its row and the Contributor `~proxy` moved with it. Gemini 4 Argon's general Surplus listing landed 2026-10-14 behind its existing row, and the new "Meta: Muse Spark 1.3" SKU joins the Spark row through the stripped `meta` creator prefix.
- New: **uncensored-model designation and filtering**. Surplus publishes no policy metadata, so listings are flagged when their id/name/creator text identifies an uncensored deployment — abliterated/abliteration (covers Abliterated Large V2 and its creator), "uncensored", Heretic-style finetunes, the Dolphin finetune family, and Venice AI's uncensored rebrands. The flag renders as an amber 🔓 badge in the Models table and an "uncensored" badge in the Pareto inspector and orb tooltips, and both views gain a **Safety** filter (All models / Uncensored / Safety-tuned): a combo beside Modality in the Models tab, and beside the Show filter on the Pareto chart where it resets zoom and drops the selection like the other chart filters. Abliterated Large V2 is the first flagged listing; its benchmark stays a disclosed `~proxy` of GLM-5.3, so the filter selects uncensored deployments without presenting that proxy as a measurement.

## Validation

Formatting, locked check, locked test (139 tests), Clippy with warnings denied, and the live-data smoke test all pass. The smoke run pins the composite leader — Claude Opus 5.5 at 99.3, unchanged — with all eight sources fetched (AA snapshot 159 rows, LiveBench 71, FrontierCode 46, Terminal-Bench 4 35) and the refreshed rows joining the live boards at the top of the chart: Gemini 4 Argon #3 (92.4), Muse Wonder #4 (92.3), and the re-read Muse Spark 1.3 tier at 85.9/85.4.

# ParetoWatch v0.17.10

## Fixes

- **24h market volume displayed 1,000,000× too large** everywhere it appeared. The Surplus feed reports every money amount in micro-USD — per-1M prices are divided by `SURPLUS_MARKET_MICRO_USD_PER_USD` at parse — but `volume_24h` had been read raw since market telemetry landed in v0.4.0, so Opus 5.5 showed "962M volume / 24h" when $962 was actually traded (20K requests ≈ $0.05 each, in line with an Opus-class model; DeepSeek V4.1 Flash's "205.2M" was $205 over 900K requests). Volume is now converted to dollars at the parse site, and both displays — the Models tab's Vol /24h column and the Pareto inspector — format it with a new compact-dollar helper that prefixes `$` and keeps two decimals on the sub-$10 tail ($962, $6.2M, $0.20), so volume can no longer read as a token count or a price.
- History recorded the misread too: once-per-day telemetry events stored `volume_cents` as micro-USD. The log format bumps to v2 (true cents); opening a v1 log rescales every telemetry event ÷1,000,000 and rewrites the file in place — encoded to a temp file and renamed over the original, so a crash mid-migration leaves the old log intact. If the rewrite cannot complete, the v1 file is archived as `.old` exactly like an unknown-format log, never mixed with new-scale appends.

## Validation

Formatting, locked check, locked test (135 tests), Clippy with warnings denied, and the live-data smoke test all pass. The smoke run pins the composite leader — Claude Opus 5.5 at 99.3, unchanged — with all eight sources fetched (AA snapshot 155 rows, LiveBench 66, FrontierCode 42, Terminal-Bench 4 27).

# ParetoWatch v0.17.9

## Updates

- New Models tab columns: **Req /24h** and **Vol /24h**. The live-market telemetry the Pareto chart's inspector already shows — requests routed through the market and dollars traded, both over the last 24h — is now a sortable column pair in the Models table (between Provider and Disc), so the table can rank by market activity rather than price alone. Values use the compact K/M formatting; catalog rows carry no market telemetry and show a dimmed dash with a hover saying why, and missing values sink below every reported one in the default ascending sort — the same convention the cache column documents — with every key still tie-breaking on display name so the order stays stable across polls.

## Validation

Formatting, locked check, locked test (133 tests), Clippy with warnings denied, and the live-data smoke test all pass. The smoke run pins the composite leader — Claude Opus 5.5 at 99.3, unchanged — with all eight sources fetched (AA snapshot 155 rows, LiveBench 66, FrontierCode 42, Terminal-Bench 4 27).

# ParetoWatch v0.17.8

## Updates

- AA Intelligence Index snapshot stays on v4.3.2 (read 2026-09-30, second same-day bump). The leader (Claude Opus 5.5, 58) and the scale are unchanged — Argon ties GPT-6 Astra's live display rather than challenging the leader — so only the new-model row was read fresh and `AA_CALIBRATION_POINTS` keeps its anchors.
- New snapshot row: **Gemini 4 Argon** (53 — Google DeepMind's first proprietary model above the Flash class in over seven months, read at high reasoning, the highest effort it exposes). It ties GPT-6 Astra's live integer display (the stored Astra row keeps its 52.8 v4.3 decimal read), sits one point over GPT-6.1 Sol (52), 12 over Gemini 3.8 Flash (41) and 23 over the last pre-Flash flagship Gemini 3.1 Pro Preview (30), putting Google back among the top three labs by intelligence. The model is rolling out to selected users only behind a 50% launch pricing discount ($2/$10 per 1M tokens; $1.99 per Intelligence Index task at the discount, rising to $3.98 after), so the row lands ahead of a general Surplus listing; `argon` is a codename rather than a stripped deployment token, so the key joins nothing else. Its agentic headline results — #1 on AutomationBench-AA at 77.5, Terminal-Bench 4 at 57, AA-Briefcase 1494 Elo, and the lowest AA-Omniscience hallucination rate (15%) of any model scoring 45+ — live on boards the app already fetches rather than in this snapshot.

## Validation

Formatting, locked check, locked test (132 tests), Clippy with warnings denied, and the live-data smoke test all pass. The smoke run pins the composite leader — Claude Opus 5.5 at 99.3, unchanged — with Gemini 4 Argon entering at #2 (96.8, between Opus 5.5 and Fable 5.1) off its fresh AA row plus the live rows boards already publish for it (Terminal-Bench 4 measures it at 57), and all eight sources fetched (42 live FrontierCode rows, 27 Terminal-Bench 4 rows).

# ParetoWatch v0.17.7

## Updates

- AA Intelligence Index snapshot bumped from v4.3.2 (read 2026-09-29) to v4.3.2 (read 2026-09-30). The index revision, scale, and leader are unchanged — Claude Opus 5.5 still leads at 58 — so only the two days' new-model rows were read fresh and `AA_CALIBRATION_POINTS` keeps its anchors.
- New snapshot rows for the Surplus listings of 2026-09-29..09-30: **GPT-6.1 Sol** (52 — OpenAI's Sol-tier upgrade over GPT-6 Sol, still positioned below the flagship GPT-6 Astra; read at the max effort the Surplus SKU exposes via `reasoning_effort`, it entered at #10 of 222, between the Fable 5.1/Astra tier and GPT-6 Sol's 48) and **GPT-6.1 Sol Pro** (52, inherited: the same weights served with `reasoning.mode: "pro"`, resolved through `INHERITED_EXECUTION_MODES` like the GPT-6 pro SKUs). **Inception: Mercury 2.5** (12) — the diffusion-LLM refresh of Mercury 2 — keeps the `Inception: ` prefix in its row name so it exact-joins the Surplus display name, the same treatment the Cohere row uses, because `inception` is not a creator prefix benchmark matching strips.
- **ByteDance Seed: Seed-2.0-Code** (listed 2026-09-29) has no AA presence — the model page 404s and the sitemap lists no Seed URL — so it falls back to the composite's neutral prior alongside Seed 2.1 Turbo instead of proxying an invented score.

## Validation

Formatting, locked check, locked test (131 tests), Clippy with warnings denied, and the live-data smoke test all pass. The smoke run pins the composite leader — Claude Opus 5.5 at 99.3 — with GPT-6.1 Sol entering the top 10 at 86.2 (between Sonnet 5.5 and MiMo V2.6 Pro) off its fresh AA row plus the xhigh rows the live boards already publish for it, and fetched 42 live FrontierCode rows. The base+Pro pair renders in the composite exactly like the established GPT-5.6 Sol pair (verified against the pre-change smoke run, which shows the same doubled display line for GPT-5.6 Sol).

# ParetoWatch v0.17.6

## Updates

- AA Intelligence Index snapshot bumped from v4.3.2 (read 2026-09-22) to v4.3.2 (read 2026-09-29). The index revision and scale are unchanged — Claude Opus 5.5 still leads at 58 and the existing rows still round to their live displays (Fable 5.1 53.4 → 53, GPT-6 Astra 52.8 → 53) — so only the week's new-model rows were read fresh and `AA_CALIBRATION_POINTS` keeps its anchors.
- New snapshot rows for the Surplus listings of 2026-09-23..09-29, headlined by **Claude Sonnet 5.5** (56, released 2026-09-28 — AA's new #3 of 216 at adaptive reasoning/max effort with default fallback, read at the same page configuration as Opus 5.5; it slots between the leader and the Fable 5.1/Astra tier and LiveBench and FrontierCode already carry live rows for it). **Cohere: Command A+** (13) is the snapshot's first Cohere row — the row name keeps the `Cohere: ` prefix so it exact-joins the Surplus display name (the id `command-a-plus` normalizes differently because `+` collapses away). **Qwen3.8 Omni Flash** ~proxies its text sibling (39.9): AA publishes no omni page, and its sitemap now lists only `qwen3-8-flash-next`, a distinct Aug-26 preview.
- **GLM 5.3 Prime** (listed 2026-09-24) is a same-checkpoint high-speed serving variant of GLM-5.3 — per the listing it inherits the full capabilities at 1.5–2× throughput — so it gets no row of its own: benchmark matching now strips the `prime` deployment token alongside fast/highspeed/ultraspeed and the SKU joins the GLM-5.3 row exactly, the same inheritance MiMo-V2.6-Pro-UltraSpeed uses (verified against every board and the whole Surplus catalogue: nothing else contains the token). **Fireworks Ember-1** has no AA presence, so it falls back to the composite's neutral prior; it deliberately does not proxy Kimi K3 despite being built on it — it is a derivative build, not the same checkpoint.
- New Pareto chart toggle: **Hide catalog-only prices**. A "Hide catalog-only prices" checkbox next to "Log price axis" removes every model whose price is only a Surplus catalog/comparison list price (no live-market ask), so list-price orbs can no longer plot against — or hold frontier spots against — live market asks while still using "Market quality: Any pricing". The Models tab's Source filter (All / Live market / Catalog) already covered its table; the chart had no equivalent under "Any pricing". Toggling resets zoom and drops the selection, like the other chart filters, and the empty state names the toggle when it is the reason nothing shows.

## Validation

Formatting, locked check, locked test (130 tests), Clippy with warnings denied, and the live-data smoke test all pass. The smoke run pins the composite leader — Claude Opus 5.5 at 99.3 — with Claude Sonnet 5.5 entering the top tier at 89.4 (#5, between Fable 5 and GPT-6 Astra's 89.3) off its fresh LiveBench and FrontierCode rows, and fetched 41 live FrontierCode rows (Sonnet 5.5 best 52.1 at xhigh on the main subset).

# ParetoWatch v0.17.5

## Updates

- AA Intelligence Index snapshot bumped from v4.3 (read 2026-09-19) to v4.3.2 (read 2026-09-22) for the week's flagship refresh. v4.3.2 is a patch revision on the same scale — the v4.3-read rows round to their live v4.3.2 displays (Fable 5.1 53.4 → 53, Opus 5 50.7 → 51, GPT-5.6 Sol 47.1 → 47) — so only the new-model rows were read fresh; AA's model pages now display integers.
- New snapshot rows for the Surplus listings of 2026-09-20..09-22: Claude Opus 5.5 (58 — Anthropic's new flagship, which entered as AA's new leader at #1 of 212, adaptive reasoning at max effort with default fallback), the GPT-6 tier fill-out below Astra — GPT-6 Sol (48, the cost-efficient high-end tier) and GPT-6 Luna (37, the fast tier), both read at the max effort the Surplus SKUs expose via `reasoning_effort`, plus their Pro SKUs as inherited execution modes (`reasoning.mode: "pro"`, same weights — GPT-6 Sol Pro 48, GPT-6 Luna Pro 37) — Grok 4.7 (46, xhigh: AA measured no max-effort run), and Xiaomi's 1T flagship MiMo-V2.6-Pro (46). MiMo-V2.6-Flash and TypeSafe's JEV 1.13 decisions model have no AA presence, so they fall back to the composite's neutral prior; MiMo-V2.6-Pro-UltraSpeed is a same-checkpoint speed wrapper and inherits the Pro row via benchmark matching, which now also strips the `ultraspeed` deployment token alongside fast/highspeed.
- The composite's `AA_CALIBRATION_POINTS` top anchor moved from 50 to 58 with the new AA leader. Under the old anchor the entire old leader tier (Fable 5.1 at 53.4, GPT-6 Astra at 52.8) extrapolated past the 100th-percentile ceiling and would have tied Opus 5.5 there in the pure-AA fallback — the same HashMap-order tie the v0.17.3 fix removed. With the anchor at 58, Opus 5.5 sits exactly at the 99th percentile while Fable 5.1 (96.8) and Astra spread strictly below it. TypeSafe also gets a creator colour so the JEV listing groups readably on the chart.

## Validation

Formatting, locked check, locked test (128 tests), Clippy with warnings denied, and the live-data smoke test all pass. The smoke run pins the new composite leader — Claude Opus 5.5 at 99.3 (already measured on LiveBench 71.7 and FrontierCode 54.6) ahead of Fable 5.1 at 96.8, with MiMo V2.6 Pro entering the top 10 off its live board rows — and fetched 40 live FrontierCode rows.

# ParetoWatch v0.17.4

## Updates

- AA Intelligence Index snapshot rebaselined from v4.1.2 (read 2026-08-26) to v4.3 (read 2026-09-19). AA shipped two index revisions in three days — v4.2 (Sept 4: more complex and realistic tasks, more private test sets) and v4.3 (Sept 7: Terminal-Bench moved to 4.0, 𝜏³-Banking replaced by AutomationBench-AA) — which compressed the whole scale (the leader tier moved from AA 66 to AA 53), so every one of the snapshot's rows was re-read from the current model pages rather than left mixing scales. Ranking order is broadly preserved: Claude Fable 5.1 still leads at 53.4 with GPT-6 Astra (see below) at 52.8 and Claude Opus 5 at 50.7.
- New snapshot rows for the Surplus listings of 2026-09-03..09-11: GPT-6 Astra (52.8 — OpenAI's new flagship, which AA's own writeup ties with Fable 5.1 at the top of the index at lower cost), DeepSeek V4.1 Flash (39.5, the Sept 10 refresh; AA's base DeepSeek V4 Flash page now tracks the 0731 refresh and the 0420 pages carry the older rows, matching how the snapshot already split them), and Meta: Muse Spark 1.3 Contributor (45.2, ~proxy of the purchasable xhigh variant AA rates, like its base row). The Sakana Fugu Max / Fugu Ultra v2 listings (Sept 11) have no AA presence yet, so they correctly fall back to the composite's neutral prior instead of getting invented scores.
- AA removed the GLM-4.5 and Llama 3.2 3B model pages between v4.1.2 and v4.3, so those families lost their snapshot rows rather than keeping stale v4.1-scale numbers; the DeepSeek R1 page was folded onto the 0528 refresh, so both Surplus R1 SKUs now read the same measurement. The composite's `AA_CALIBRATION_POINTS` were recalibrated in the same change (same reference models, new scale: top anchor 50 → 99th percentile, down to 2 → 3rd), keeping AA percentiles comparable with the other boards; all scoring fixtures that encoded the old scale were moved with it.

# ParetoWatch v0.17.3

## Additions

- FrontierCode (Cognition) joins the board lineup as the eighth remote source. Cognition publishes the leaderboard as a static JSON export (`/data/frontiercode-leaderboard/data.json`), so the fetcher reads that directly instead of scraping the page: for every model it takes the headline number the site shows — the best `new_score` across reasoning efforts on the 100-task `main` subset of FrontierCode 1.1, as a percentage — plus the vendor harness (claude-code, codex, chisel, grok-build, mini-swe-agent, cursor-cli), the winning effort when it is a named tier (low/medium/high/xhigh/max; `none` and raw parameters like `0.99` are run configs, not efforts), and the published tokens-per-task telemetry, which the cost calculator reprices with live Surplus quotes like every other board. Creators come from the export's own lab palette (so harness-native rows like SWE-1.7 → Cognition, Composer 2.5 → Cursor, Inkling → Thinking Machines are labelled correctly), with the name heuristic as fallback. The board is harness-specific for composite purposes — full 0.15 weight in the deployment flavor, demoted to a third in the capability flavor — and the live smoke test confirms the composite leader is unchanged with it in the mix.
- Copyable model slug in the Pareto detail card (under the model heading, next to the live-market badges) and in the Models tab's cost calculator (under the model selection). One click on the 📋 button copies the Surplus model id and flips to ✔ for two seconds. The clipboard/check glyphs are deliberately emoji code points: only the egui-bundled Noto Emoji / emoji-icon-font faces cover them, and plain symbols like U+29C9 render as tofu in every bundled font.

## Fixes

- The pure-AA fallback (boards not loaded yet: the first moments after launch, or every board fetch failing) could rank Opus 5 above Claude Fable 5.1. The calibration curve clamped every score at or above its top anchor (AA 63 → 99th percentile) to a flat 99.0, so Fable 5.1 (AA 66) tied Opus 5 there and the composite's HashMap iteration order decided the leader per launch. Above-anchor scores now keep climbing along the top segment's slope, clamped at the 100th percentile, so the tie is broken by the AA scale itself. With boards loaded, nothing changes: Fable 5.1 still tops the composite at 99.5 against Opus 5's 97.0 (re-verified live).
- `record_persists_and_reloads_identically` used raw `Utc::now()` for a +1h offset, so running the test suite in the hour before UTC midnight failed the once-per-day telemetry count. It now uses the existing noon-UTC `day_offset` anchor like its sibling tests.

## Validation

Formatting, locked check, locked test (127 tests), Clippy with warnings denied, and the live-data smoke test all pass; the smoke run fetched 34 live FrontierCode rows and the composite leader is unchanged.

# ParetoWatch v0.17.2

## Fixes

- Composite ranking corrected for the AA leader when it has thin board coverage. Claude Fable 5.1 (AA Intelligence 66) was showing 90.6 under Opus 5's 97.1 even after the v0.17.1 fix, because LiveBench had already published a Fable 5.1 row: a single thin board put it on the partial-coverage path, whose confidence ramp shrank the score toward population-neutral. Thin coverage now reverts toward the model's PRIOR standing — weak evidence moves a model partway from what the AA scale already established toward the measurement — plus a small ordinal uncertainty discount so near-tied models still order the broader-evidenced one first. Verified against the live leaderboards: Fable 5.1 tops the composite at 99.5, Opus 5 at 97.1.
- A new live-data smoke test (`cargo test -- --ignored`) runs the real board fetchers through the composite and pins the leader, so ranking rulings can be checked against production data before shipping.

## Validation

Formatting, locked check, locked test (120 tests), Clippy with warnings denied, and locked build all pass. All prior ranking regressions are preserved: the mid-AA newcomer enters mid-pack below measured leaders, the hot two-board model stays below broad top coverage, and the GLM-5.3/Sol thin-evidence ordering keeps its ordering via the uncertainty discount.
