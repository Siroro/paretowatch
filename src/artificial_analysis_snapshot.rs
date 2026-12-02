//! Bundled Artificial Analysis Intelligence Index snapshot.
//!
//! This data lives apart from `main.rs` so the table can be bumped without
//! touching any fetch/parse code. Since 0.21.0 it is the OFFLINE BASE of a
//! hybrid: `fetch::aa_index` reads the public leaderboard page (no API key)
//! and overlays live values for every current model onto these rows, while
//! everything the live payload cannot see — legacy families, ~proxy rows,
//! AA "~est" values — keeps the bundled read below. The composite still
//! treats the source as a broad capability prior either way; row names
//! disclose which read they carry ("live <date>" vs "snapshot <date>").
//!
//! # Keeping the snapshot up to date
//!
//! The live overlay automates value freshness for current models, so manual
//! bumps now maintain what automation cannot: legacy-row re-reads, new-family
//! curation (proxy/alias/unrated policy), and the calibration anchors.
//!
//! 1. Open the Artificial Analysis Intelligence Index for [`ARTIFICIAL_ANALYSIS_SNAPSHOT_VERSION`]
//!    and read each relevant model page.
//! 2. Store ONE representative score per model family:
//!    - Prefer the best reasoning/thinking variant that Surplus actually lists;
//!      fall back to instruct/non-reasoning numbers only when no reasoning run
//!      exists.
//!    - Deployment wrappers (E2EE/web/private/fast/highspeed) intentionally
//!      inherit the base score because benchmark matching strips those tokens,
//!      so never add separate rows for them.
//!    - When AA only rates a sibling variant, proxy it and mark the row with
//!      `~proxy`; pure AA estimates get `~est`.
//!    - SKUs that are the same weights as an already-rated model (execution
//!      modes such as `reasoning.mode: "pro"`, licensing tiers, speed
//!      variants the key normalizer cannot strip, duplicate listing names)
//!      get one row per purchasable SKU with the base score, and MUST be
//!      listed in [`SAME_WEIGHTS_SKU_ALIASES`] so the UI discloses the
//!      inheritance and the composite rates the SKU identically to its base
//!      variant.
//! 3. Bump [`ARTIFICIAL_ANALYSIS_SNAPSHOT_VERSION`] and
//!    [`ARTIFICIAL_ANALYSIS_SNAPSHOT_DATE`] together with the values.
//! 4. Run `cargo test`: the tests below reject duplicate normalized keys,
//!    out-of-range scores, and accidental row loss during bumps.
//!
//! The 2026-09-19 rebaseline moved the snapshot from index v4.1.2 to v4.3.
//! v4.2 (2026-09-04) made tasks harder and more realistic with more private
//! test sets, and v4.3 (2026-09-07) upgraded Terminal-Bench to 4.0 and replaced
//! 𝜏³-Banking with AutomationBench-AA, so the whole scale compressed: the
//! leader went from AA 66 to AA 53. Every value below was re-read from the
//! v4.3 model pages; the composite's `AA_CALIBRATION_POINTS` was recalibrated
//! in the same change.
//!
//! The 2026-09-22 bump moved the snapshot to v4.3.2, a patch revision on the
//! same scale as v4.3: the v4.3-read rows round to their live v4.3.2 displays
//! (Fable 5.1 53.4 → 53, Opus 5 50.7 → 51, GPT-5.6 Sol 47.1 → 47), so only the
//! new-model rows were read fresh rather than the whole table. AA now shows
//! integer scores on the model pages, so the new rows are integers. Claude
//! Opus 5.5 entered as the new AA leader at 58, and the composite's top
//! `AA_CALIBRATION_POINTS` anchor moved with it so the leader tier keeps
//! spreading below the 99th percentile instead of piling onto the ceiling.
//!
//! The 2026-09-29 bump stayed on v4.3.2: the leader (Claude Opus 5.5, 58) and
//! the scale are unchanged and the older rows still round to their live
//! displays (Fable 5.1 53.4 → 53, GPT-6 Astra 52.8 → 53), so only the week's
//! new-model rows were read fresh. Claude Sonnet 5.5 — Anthropic's new
//! Sonnet-class model, released 2026-09-28 — entered at 56 (#3 of 216 on its
//! page, adaptive reasoning at max effort with default fallback, read like
//! Opus 5.5), slotting between the leader and the Fable 5.1/Astra tier.
//! Cohere's Command A+ is the snapshot's first Cohere row (AA 13). AA
//! publishes no Qwen3.8 Omni page (its sitemap now lists only
//! `qwen3-8-flash-next`, a distinct Aug-26 preview), so the Surplus Omni Flash
//! SKU ~proxies the text sibling's existing row. GLM 5.3 Prime is a
//! same-checkpoint high-speed serving variant of GLM-5.3 (per the Surplus
//! listing, "inheriting its full capabilities"), so it has no row of its own:
//! benchmark matching strips the new `prime` deployment token (alongside
//! fast/highspeed/ultraspeed) and the SKU joins the GLM-5.3 row exactly, the
//! same inheritance MiMo-V2.6-Pro-UltraSpeed uses.
//!
//! The 2026-09-30 bump stayed on v4.3.2 again: the leader (Claude Opus 5.5,
//! 58) and the scale are unchanged, so only the two days' new-model rows were
//! read fresh. GPT-6.1 Sol — OpenAI's Sol-tier upgrade over GPT-6 Sol, still
//! positioned below the flagship GPT-6 Astra — entered at 52 (#10 of 222, read
//! at the max effort the Surplus SKU exposes via `reasoning_effort`), landing
//! between the Fable 5.1/Astra tier and GPT-6 Sol's 48. GPT-6.1 Sol Pro is
//! the same weights served with `reasoning.mode: "pro"`, so it inherits the
//! row through [`INHERITED_EXECUTION_MODES`] like the GPT-6 pro SKUs.
//! Inception's Mercury 2.5 (12) is the diffusion-LLM refresh of Mercury 2; its
//! row carries the `Inception: ` prefix so it exact-joins the Surplus display
//! name — `inception`, like `cohere`, is not a creator prefix that benchmark
//! matching strips. ByteDance's Seed-2.0-Code has no AA page (404, and the
//! sitemap lists no Seed URL) and joins the unrated list below.
//!
//! A second 2026-09-30 bump the same day added Gemini 4 Argon, Google
//! DeepMind's first proprietary model above the Flash class in over seven
//! months (the last was Gemini 3.1 Pro Preview). Read at high reasoning — the
//! highest effort Argon exposes — it entered at 53, tying GPT-6 Astra's live
//! display (the stored Astra row keeps its 52.8 v4.3 decimal read), one point
//! over GPT-6.1 Sol, 12 over Gemini 3.8 Flash and 23 over Gemini 3.1 Pro
//! Preview, which puts Google back among the top three labs by intelligence.
//! The leader (Claude Opus 5.5, 58) and the scale are unchanged, so the index
//! stays v4.3.2 and the calibration keeps its anchors. Argon is rolling out
//! to selected users only, behind a 50% launch pricing discount on $4/$20
//! pricing, so the row lands ahead of a general Surplus listing; its agentic
//! results (AutomationBench-AA 77.5, Terminal-Bench 4 at 57, AA-Briefcase
//! 1494 Elo) live on boards the app fetches live, not in this snapshot.
//!
//! The 2026-10-15 bump stayed on v4.3.2: the leader (Claude Opus 5.5, 58)
//! and the scale are unchanged, so only the new-model rows were read fresh —
//! plus Muse Spark 1.3, whose max-effort page the Wonder launch re-measured
//! at 48 (the stored 45.2 v4.3 read had drifted well past rounding), so both
//! of its rows moved with it. Claude Haiku 5.5 — listed 2026-10-07 with a
//! half-price batch SKU — entered at 43 read at max effort, the same page
//! configuration its Sonnet/Opus 5.5 siblings use: 26 points over the 4.5
//! sibling (15.4), between GPT-5.6 Sol (47.1) and GPT-5.6 Terra (42.3), and
//! above GPT-6 Luna (37). The batch SKU serves the same weights over the
//! Batch API, so benchmark matching now strips the `batch` deployment token
//! and the SKU joins the base row exactly, the same inheritance the speed
//! wrappers use. Abliteration AI's Abliterated Large V2 (listed 2026-10-13)
//! is GLM-5.3 with the refusal directions ablated out of the weights plus a
//! post-ablation finetune; AA rates no page, but unlike derivative builds
//! such as Ember-1 the base checkpoint is explicit, so the row ~proxies
//! GLM-5.3's 44.9 — the snapshot's first uncensored-model row, and the app
//! flags uncensored listings separately so they can be filtered without
//! trusting a proxy as a measurement. Meta's Muse Wonder (listed 2026-10-14)
//! is the API-available half of the Wonder launch and entered at 52 (#9 of
//! 216, max effort), between Gemini 4 Argon (53) and GPT-6.1 Sol (52); its
//! stronger Muse Wonder Full sibling (56, tying Sonnet 5.5) has no public
//! API and no Surplus listing, so it gets no row. Mistral Large 4 — the
//! trillion-parameter launch AA's tweet nicknamed "Le Chonk", listed
//! 2026-10-15 with the Surplus price matrix still unpriced — is read off its
//! Preview release (2026-10-06, the only version AA rates) at 38: twenty-eight
//! over Mistral Large 3, and the strongest model on the index from outside
//! the US and China. Gemini 4 Argon's general Surplus listing landed
//! 2026-10-14 behind its existing row, and the new "Meta: Muse Spark 1.3"
//! SKU joins the Spark row through the stripped `meta` creator prefix.
//!
//! The 2026-10-17 bump stayed on v4.3.2: the leader (Claude Opus 5.5, 58)
//! and the scale are unchanged, so only the new-model rows were read fresh.
//! DeepSeek V4.1 Flash 1017 — the 1017 dated refresh of the V4.1 Flash
//! family, five weeks after the 0910 build the undated row reads — entered
//! at 40, a point over the family's 39.5 v4.3 read and just under Gemini
//! 3.8 Flash (41.2), keeping the family the value pick at its $0.15/$0.60
//! launch pricing. NVIDIA's Nemotron 3.5 Super VL — the 3.5 generation's
//! Super tier with native vision input, listed the evening of 2026-10-15,
//! hours after that day's read — entered at 25, past the Nemotron 3 Ultra
//! 550B (23.4) as NVIDIA's strongest row on the index; `vl` names the model
//! rather than a deployment wrapper, so it stays in the key, and the
//! `nvidia` creator prefix strips so the "NVIDIA: " Surplus display name
//! joins the row exactly. Mistral Large 4's listing priced its matrix at
//! $0.0000 across the board — a 100%-off launch window for "Le Chonk" — so
//! the existing Preview-read row (38) finally carries purchasable asks at
//! literal zero; the market parser's free-offer handling already keeps $0
//! asks real, so no code changed for it.
//!
//! The 2026-10-20 bump stayed on v4.3.2: the leader (Claude Opus 5.5,
//! live 57.6 → integer display 58) and the scale are unchanged, so only the
//! new-model rows were read fresh — plus DeepSeek V4.1 Flash 1017, whose
//! max-effort page firmed up at 45 (the 40 read three days earlier had
//! drifted past rounding, the same re-read Muse Spark 1.3 needed), and the
//! Qwen3.8 Max family, which AA reorganized: the canonical page now measures
//! the 0902 snapshot (45.42, chart default) while the old undated 0803 build
//! is deprecated and retained only as a non-default 40.15 entry. Surplus
//! delisted the undated Max SKU the same week, so the dated listing gets a
//! row of its own reading the same 45.4 the undated row carries — the
//! undated row stays because undated leaderboard slugs (LiveBench 2.0 still
//! publishes `qwen3.8-max`) keep joining it. Qwen3.8 Max Prime is a
//! higher-throughput same-checkpoint SKU and inherits through the stripped
//! `prime` token exactly like GLM 5.3 Prime. MiniMax M3.1 Flash entered at
//! 43 (single max-default measurement): thirteen over MiniMax-M3's 29.6 and
//! MiniMax's strongest row on the index. inclusionAI's Ling 3.1 Flash
//! entered at 41; `inclusionAI` is not a stripped creator prefix (same as
//! Cohere/Inception), so the row carries the display prefix to exact-join.
//! Reflection's Beam 1.0 (501B A23B, Apache 2.0) entered at 30. Meta's Muse
//! Spark Open — the open-weights coding SKU — entered at 39, read at xhigh,
//! the only effort AA measured; nine under the purchasable Spark 1.3 (48).
//! Z.ai's GLM 5.3 FlashX is GLM-5.3-Flash served at up to 200 tok/s, but
//! unlike `prime` it cannot be a stripped deployment token: stripping
//! `flashx` would collapse the key onto GLM-5.3 (44.9), the wrong base, so
//! it gets a ~proxy row onto GLM-5.3-Flash instead.
//!
//! The 2026-10-23 fix (same day, no index bump — no scores moved) renamed
//! `INHERITED_EXECUTION_MODES` to [`SAME_WEIGHTS_SKU_ALIASES`] and widened it
//! past `pro` execution modes after a reported regression: "Meta: Muse Spark
//! 1.3 Contributor" and "Meta: Muse Spark 1.3" are the same weights sold as
//! two SKUs, but the composite keyed the Contributor SKU alone — the AA prior
//! was its only evidence (85.4, 0 sources), while the base key joined the
//! LiveBench 2.0 boards the v0.19.0 migration restored and landed at 70.9, so
//! the same checkpoint showed two different Composite scores. Every
//! same-weights pair whose canonical key differs from its base now lives in
//! the alias table so the composite's per-source alias pass copies the base
//! variant's rows onto the SKU key in every board: the Contributor SKU, plus
//! four more pairs audited the same day — GLM-5.3-FlashX (same checkpoint at
//! up to 200 tok/s; previously only ~proxied for AA with no board
//! inheritance), DeepSeek R1 0528 (the refresh AA folded into the base DeepSeek
//! R1 page, so both Surplus SKUs serve the same weights), Mistral Small 3.2
//! 24B Instruct (the open-weights listing name of Mistral Small 3.2), and
//! Qwen3 Coder 480B Turbo (the 480B checkpoint served faster, the same
//! relationship the prime/ultraspeed wrappers have). Same-weights pairs that
//! differ by BUILD are deliberately NOT aliased: Qwen3.8 Max (0902) vs the
//! undated 0803 row, and the dated DeepSeek refreshes, keep separate rows
//! because a different snapshot is different weights even when the AA score
//! happens to match.
//!
//! The 2026-10-23 bump stayed on v4.3.2: the leader (Claude Opus 5.5, 58) and
//! the scale are unchanged, so `AA_CALIBRATION_POINTS` keeps its anchors and
//! only the new release's rows moved. AA's 2026-10-22 release evaluated Ling
//! 3.1 Flash 1019 — the 1019 dated refresh of inclusionAI's Flash family — at
//! 44, three over the undated build's 41 (re-read unchanged); like the other
//! dated refreshes the tag stays in the key, and the row lands ahead of its
//! Surplus listing the way Gemini 4 Argon and Mistral Large 4 did. The same
//! bump's Surplus catalog sweep surfaced `muse-spark-1.2-contributor`, which
//! had no row and joined the Muse Spark 1.2 rows only through the 0.80 fuzzy
//! bar; it now carries the 1.2 measurement and a SAME_WEIGHTS_SKU_ALIASES
//! entry. Nemotron 3.5 Super VL was re-read 25 → 26 (past rounding, matching
//! AA's 2026-10-15 changelog number), and spot-checks of GPT-6 Sol (48), Muse
//! Spark 1.3 (48), and the undated Ling row found no further drift. AA's
//! 2026-10-13..15 evaluations of models with no Surplus listing (Muse Wonder
//! Full, Solar Pro 4, Bolt 74B-A9B) need no rows.
//!
//! A second 2026-10-23 bump the same day did the first full-table re-read
//! since the v4.3 rebaseline: every row was fetched from its live model page
//! and compared against the stored value. The index stayed v4.3.2 and the
//! leader (Claude Opus 5.5, 58) is unchanged, so `AA_CALIBRATION_POINTS`
//! keeps its anchors. The leaderboard itself gained a Status filter defaulting
//! to Current (133 ranked): older models are hidden from the table but their
//! pages still live — GPT-6 Sol re-read unchanged at 48 (AA marks it "no
//! publicly available API"; its new "Daybreak Blue" variant is unevaluated
//! and has no Surplus listing, so no row). Thirty-four families had drifted
//! past rounding since their reads (mostly a single point: GPT-6 Luna
//! 37 → 38, MiniMax-M3 29.6 → 29, Qwen 3.7 Plus and Hy3 25.8 → 25, Qwen3.5
//! 397B A17B 19.1 → 18, Nemotron 3.5 Lightning 13.6 → 13, …) and moved to
//! their live integer displays. Three families moved for structural reasons:
//! AA folded the DeepSeek V4 Flash and V4 Pro canonical pages onto their
//! dated refresh builds (the undated pages now measure 0731/0813, the same
//! fold R1 0528 got, so both rows per family read one page — V4 Flash
//! 24.6 → 34, V4 Pro 30.9 → 36, and the dated rows re-read 34/36); Grok 4.1
//! Fast's reasoning evaluation is gone from AA (only the non-reasoning run
//! remains), so the row falls back to 11 per the no-reasoning-run policy;
//! and Qwen3 VL 235B A22B lost its reasoning page, reading the instruct-only
//! 10, while the Nemotron Nano 12B v2 row does the same at 6. Three rows
//! joined: DeepSeek V4.1 Flash Uncensored (listed 2026-10-21, dealignai's
//! uncensored finetune of the 1017 build — the listing names the base
//! checkpoint, so it ~proxies the 1017 row the way Abliterated Large V2
//! proxies GLM-5.3, and the app's uncensored flag applies), MiMo-V2.6-Flash
//! (AA finally published the Flash page: 38, eight under the Pro — it leaves
//! the unrated list), and Thinking Machines: Inkling (a Surplus listing
//! since 2026-07-24 — an auto-proposed SKU with live asks — that AA now
//! rates 25 at xhigh, the only effort measured; Inkling Small (26) is a
//! separate SKU Surplus does not list, so it gets no row). AA REMOVED the
//! undated `qwen3-8-flash` page (404; only the distinct Aug-26
//! `qwen3-8-flash-next` preview remains rated), so the Qwen3.8 Flash row and
//! the Qwen3.8 Omni Flash row that ~proxied it lost their rows rather than
//! keeping stale reads — the GLM-4.5 precedent — and the undated Surplus
//! SKUs fall back to the neutral prior. GLM-4.7-Thinking's page was folded
//! into the base GLM-4.7 page, so the SKU now inherits through
//! [`SAME_WEIGHTS_SKU_ALIASES`] exactly like DeepSeek R1 0528. Four pages
//! were retitled onto dated/renamed builds with unchanged values, verified
//! rather than moved: Gemini 3 Flash Preview → the GA reasoning page (26),
//! MiMo-V2.5 → its dated 0424 page, Grok Build 0.1 → 0616, and Grok 4.20
//! Beta → the 0309 v2 build.
//!
//! The 2026-10-24 Kimi K3.1 Pro launch bump stayed on v4.3.2: the leader
//! (Claude Opus 5.5, 58) and the scale are unchanged, so `AA_CALIBRATION_POINTS`
//! keeps its anchors. Moonshot's post-trained successor to Kimi K3 (2.8T total
//! / 104B active MoE, 1M context, text+image+video in) entered at 55, #4 on
//! the index — 11 over the K3 (max) row and trailing only Opus 5.5 (58),
//! Sonnet 5.5 (56), and Muse Wonder Full (56, no API). It is the leading
//! open-weights measurement the moment the weights land (promised by
//! 2026-11-04), narrowing the open-vs-proprietary gap from 12 points to 3.
//! The gains are agentic-led: #3 on GDPval-AA (1,846 Elo, +312 over K3),
//! Terminal-Bench 4.0 at 67% — the highest of any model, up from K3's 13 —
//! AutomationBench-AA 58% → 73%, HLE 47% → 52%, while AA-Omniscience went
//! 20 → 30 with hallucinations 53% → 44%. The launch was OpenRouter-first:
//! `moonshotai/kimi-k3.1-pro` listed at the first-party $2/$10/$0.20 per 1M
//! in/out/cache-hit rates, 33% under K3 on all three, holding K3's $1.98 Cost
//! per Task (55K output tokens per task, 14% more than K3's 48K). The row
//! therefore lands ahead of its Surplus listing (the Gemini 4 Argon pattern);
//! K3.1 Pro Highspeed (2-3x faster) is the same checkpoint and inherits
//! through the stripped `highspeed` token.
//!
//! The 2026-10-28 bump moved the snapshot to v5.0, AA's first major
//! rebaseline since v4.3: FrontierCode 2.0 and Terminal-Bench-Science joined
//! the index, HLE-Diamond replaced Humanity's Last Exam, AA-Omniscience and
//! CritPt were upgraded to v1.1/v2, GDPval-AA/SciCode/AA-LCR were removed,
//! and 60% of the index now runs on private test sets or held-out answers.
//! The scale re-compressed below the leader: Claude Opus 5.5 stayed at 58,
//! but the open-weights frontier fell hard (Kimi K3.1 Pro 55 → 46, GLM-5.3
//! 44.9 → 32, DeepSeek V4.1 Flash 1017 45 → 32, Qwen3.8 Max 0902 45.4 → 34),
//! widening AA's open-vs-proprietary gap from 3 to 12 points.
//! `AA_CALIBRATION_POINTS` was recalibrated in the same change. v5 publishes
//! scores for only ~75 models so far, so every row was swept against its own
//! AA model page: 40 families carry a real v5 read (including two the
//! leaderboard hides but whose pages publish a value — Muse Spark 1.3 at 36
//! and the 0902 canonical Qwen3.8 Max page at 34) and every other row is
//! now `None`. **Unrated rows carry no score**, because leaving the previous
//! index's number in place is not a neutral omission — it is a different
//! measurement scale presented as the current one, and it distorts exactly
//! the comparisons the chart exists for: the undated DeepSeek V4.1 Flash
//! (39.0 on the v4.3.2 scale) outranked its own better 1017 refresh (32.0 on
//! v5.0) purely because one had been re-measured and the other had not.
//! `None` rows keep their identity, aliases and provenance but emit no
//! score: they fall back to the composite's neutral prior and, if another
//! board evaluates them, keep that evidence (the anchor cohort is membership
//! by family, not by current-scale score). AA's own leaderboard does the
//! same — unmeasured models show a dash, never an old number — and the live
//! overlay fills a row back in the moment AA publishes a v5 value.
//! GPT-6.1 Terra — OpenAI's new cost-efficient tier, the cheapest top-10
//! model at $0.96 per index task — entered at 51 (max), between GPT-6.1 Sol
//! (55) and Gemini 4 Argon (50), ahead of its Surplus listing (the Gemini 4
//! Argon pattern). Grok 4.7 re-read at xhigh (34): v5 also measures a high
//! run (35), but xhigh stays the row's effort per the no-max policy. Muse
//! Wonder Full (50), Step 5 Preview (29), and K2 Horizon (18) joined the
//! rated set with no Surplus listing, so they still get no rows.
//!
//! A same-day second 2026-10-28 bump added Gemini 4 Carbon: launched hours
//! after the morning rebaseline, it took the index lead at 59 (high — the
//! only effort it exposes; payload 59.43, page display 59), one point over
//! Claude Opus 5.5's 58, the first leader change since Opus 5.5 entered on
//! 2026-09-22. The scale is unchanged, so `AA_CALIBRATION_POINTS` keeps its
//! anchors: the top-segment slope reads 59.4 at ~99.5th percentile. It has
//! no Surplus listing yet ($4.00/1M input per AA's FAQ), so the row lands
//! ahead of it — the Gemini 4 Argon pattern.
//!
//! A third same-day 2026-10-28 change closed the loop the unrating opened.
//! Dropping pre-v5 scores to `None` also dropped each unmeasured family's
//! COMPOSITE prior to the neutral 50th percentile, and the reshuffle ended
//! half-done: AA's re-measured families fell 9-14 points while the
//! unmeasured half kept its stale board rows AND gained a cohort-median
//! prior, so the composite overranked them — Grok 4.5 rode frozen board
//! rows to #20 (above Haiku 5.5 and the DeepSeek 1017 refresh the same
//! rebaseline had just re-measured downward), and Gemma 4 31B's one
//! LiveBench row at the 26th percentile was pulled up to the 45th by
//! pending-board pseudo-evidence toward a 50th that was never its standing.
//! `None` rows therefore keep their identity, their dash, and their
//! aliases, but their last pre-v5 read now lives in [`PRE_V5_READS`] and
//! feeds the composite as a re-anchored `~est` PRIOR
//! ([`reanchor_pre_v5_score`]) — never as a plotted score. The split is
//! the point: an old-scale number must not be displayed as a current
//! measurement (the board keeps the dash), but "not re-measured yet" is
//! also not "measured at the cohort median" (the prior carries the
//! re-anchored estimate, and the live overlay replaces it the moment AA
//! publishes a v5 value).
//!
//! The 2026-10-29 bump stayed on v5.0: the leader (Gemini 4 Carbon, 59) and
//! the scale are unchanged, so `AA_CALIBRATION_POINTS` keeps its anchors,
//! and only the Mistral Large 4 row moved. Mistral shipped the GA build
//! the morning after the Preview's 100%-off launch window ended — the
//! Surplus matrix repriced to $1.36/$4.18 — and AA re-pointed the
//! canonical page from the deprecated Preview (2026-10-06) at the GA
//! (2026-10-29): the Intelligence read moved 25 → 26 at high reasoning,
//! the only effort AA measures for it (the Surplus listing is a single
//! "Mistral: Mistral Large 4" SKU, so the base row joins it; the separate
//! mistral-large-4-medium build has no Intelligence measurement). The GA
//! also re-measured the agentic boards the app fetches live —
//! AutomationBench-AA now headlines 57.83 where the Preview read 59.90 —
//! which surfaced a live-validation blind spot fixed the same day: the
//! AutomationBench reconciliation's truth set unioned the board fields off
//! every AA eval page's preload, but those preloads embed whatever build
//! was current when each page last rendered, so it compared the GA's 57.83
//! against the AA-3D page's stale Preview 59.90. The truth set is scoped
//! to the AutomationBench page itself now. A preload sweep across the AA
//! pages found no other family gaining a v5 read, and the live index
//! table added no new families.
//!
//! The 2026-11-12 bump moved the snapshot to v5.0.1 (2026-11-03): "grading
//! robustness improvements from the CritPt authors", with every model
//! regraded on CritPt v2 — a re-measure on the SAME scale, not a rebaseline.
//! The drift shows it: seven families moved a single point (Gemini 4 Carbon
//! 59 → 60 across the 2026-11-01..02 medium/low evaluations, Claude Opus 5.5
//! 58 → 59, Sonnet 5.5 54 → 55, Grok 4.7 34 → 35, Muse Wonder 43 → 44,
//! DeepSeek V4.1 Flash 1017 32 → 33, Ling 3.1 Flash 1019 29 → 30), the
//! hidden Muse Spark 1.3 page firmed up 36.4 → 36.6 (row 36 → 37), and four
//! families GAINED their first v5 read — GLM-5.3-Flash 28 and Muse Spark
//! Open coverage with the 2026-11-09 Endpoint Accuracy v1.1 expansion
//! (Flash carries it; Spark Open was already read at 25), Gemma 4 31B,
//! gpt-oss-120b, and Mistral Small 4 at 4 with the regrade. Their
//! [`PRE_V5_READS`] entries are dropped accordingly. The leader changed for
//! the second time in two weeks: Claude Fable 5.2 (evaluated across every
//! effort 2026-11-09, max 64.56 → 65) took the lead from Gemini 4 Carbon by
//! five points, so `AA_CALIBRATION_POINTS`'s top anchor moved with it (58 →
//! 65). Gemini 4 Carbon's own Surplus listing landed 2026-11-10 behind its
//! existing row. New families: Claude Fable 5.2 (65, listed the same day it
//! was evaluated), Gemini 4 Hydrogen (xhigh 54, evaluated 2026-11-12, no
//! listing yet — the Argon pattern), Meta's Muse Ember (36, listed
//! 2026-11-09), Tencent's Hy4 GA (35, evaluated and listed 2026-11-04; the
//! August preview listing is a superseded build and stays unrated), and the
//! OrcaCyber abliterations that name their base checkpoints (the
//! Abliterated-Large-V2 exception, four ~proxy rows). The same sweep fixed
//! three upstream payload changes the live overlay had broken on:
//! `intelligenceIndexIsEstimated` was removed from the models payload (AA
//! no longer ships estimate rows), the standardized-speed percentile/
//! quartile fields and the table's tok/s column are gone (medians only now,
//! `outputSpeed` + `timeToFirstAnswerToken`), and the AA-3D board moved to
//! decimal Bradley-Terry Elo.
//!
//! The 2026-12-02 bump moved the snapshot to v5.0.2, AA's late-November
//! regrade ("Terminal-Bench 4.1 replaces Terminal-Bench 4.0, and
//! FrontierCode-AA 2.0 is regraded") — a same-scale patch like v5.0.1, so
//! the leader is unchanged (Claude Fable 5.2, live 64.77 → 65) and
//! `AA_CALIBRATION_POINTS` keeps its anchors. The app moved with the
//! upstream reshuffles: the Terminal-Bench fetch now reads the 4-1-0 Harbor
//! board (4-0-0 froze at the previous generation), the legacy FrontierCode
//! 1.1 export was renamed by Cognition (`frontiercode-leaderboard` 404s;
//! the same board lives flat at `frontier-code/data.json`), and the live
//! leaderboard's server table reshuffled its columns (Intelligence moved to
//! the second position, Speed/Latency returned) — the live-validation
//! reconcile reads the new layout. Five families drifted past rounding and
//! moved to their live displays: Gemini 4 Argon 50 → 51, Kimi K3.1 Pro
//! 46 → 47, Claude Haiku 5.5 36 → 37, DeepSeek V4.1 Flash 1017 33 → 32 (its
//! uncensored proxy below follows), and Inkling 12 → 13; the
//! OrcaCyber Qwen3.8-Flash-Next proxy follows its base 29 → 28. Two
//! families gained their first v5 read and drop their pre-v5 priors: Gemma
//! 4 26B A4B (4) and Nemotron 3.5 Lightning 30B (6).
//!
//! New families, read off the v5.0.2 payload at the best effort each
//! exposes: OpenAI's GPT-6.2 generation — Astra (62 at max, the new OpenAI
//! flagship, landing between Fable 5.2's 65 and Carbon's 60) and Sol (57 at
//! max), both evaluated 2026-11-17 and listed on Surplus 2026-11-18 with
//! same-price `reasoning.mode: "pro"` SKUs that join through
//! [`SAME_WEIGHTS_SKU_ALIASES`] (the superseded GPT-6.1 Sol/Astra releases
//! are deprecated upstream; their rows keep their bundled v5.0.1-era
//! reads); Google's Gemini 4 Neon (62 at xhigh, the best effort it exposes,
//! between Fable 5.2 and Astra — no Surplus listing yet, the Argon
//! pattern); Alibaba's Qwen 4 Max (43, single measurement, listed
//! 2026-11-16); Amazon's Ergo (38, the FAQ's #2 open-weights model behind
//! Kimi K3.1 Pro, listed 2026-12-02); and Thinking Machines' Inkling 2
//! generation — Small (31, listed 2026-11-13) and Mini (20, listed
//! 2026-11-21) — board-named without the creator prefix, so
//! `alias_display_name` maps them onto the prefixed display names like the
//! original Inkling.
//!
//! GLM 5.4 — Z.ai's flagship successor to GLM-5.3 (listed 2026-11-23,
//! native image+video input, 1M context) — has no AA page and joins no
//! board as of this sweep, so its row is unrated. It is also the first
//! user of the composite's current-generation coverage: unrated snapshot
//! families documented as launched within a quarter of the snapshot date
//! (see `CURRENT_GENERATION_DAYS`) now enter the composite at their priors
//! with zero coverage confidence — GLM 5.4 plots "estimated, prior neutral
//! 50th" instead of vanishing off the chart, and the moment AA publishes a
//! read the live overlay replaces both the dash and the estimate.
//!
//! Uncensored catch-up, three listings the 2026-11-12 sweep predates:
//! GLM 5.3 Uncensored (2026-10-24) and Z.ai's own GLM 5.3 Abliterated /
//! GLM 5.3 Flash Abliterated (2026-11-14/18) name their base checkpoints,
//! so they ~proxy the base rows the Abliterated-Large-V2 way; DeepSeek V4.1
//! Flash 1017 Uncensored (2026-10-27) names `base_model
//! deepseek-ai/DeepSeek-V4.1-Flash-1017` and ~proxies the 1017 read. The
//! older DeepSeek V4.1 Flash Uncensored (2026-10-21) loses its proxy
//! instead: that listing says "uncensored DeepSeek V4.1 Flash 1017", but
//! dealignai's own 1017-uncensored listing disambiguates the two SKUs and
//! dates the older one to the Sept-10 base — whose undated row is a v5
//! dash, so there is nothing to proxy and the row is unrated now.
//! Abliterated Large Flash (2026-10-23, "based on DeepSeek V4.1 Flash")
//! names the same undated base and stays unrated for the same reason.
//!
//! Deliberately unrated additions (2026-11-13..12-02 listings): MiMo-V2.6-
//! Flash-MOPD (Xiaomi's updated Flash checkpoint — a distinct build, fenced
//! off by a `DISTINCT_BUILD_NON_JOINS` entry after the live join audit
//! flagged it riding the Flash row on five boards), Tencent Hy4 flash (a
//! family variant; AA rates only the GA), Meituan's LongCat 2.5 (AA rates
//! the LongCat 2.0 generation), Inception's Mercury 3 (AA rates Mercury
//! 2.5), StepFun's Step 5 Preview listing (AA deprecated the preview and
//! rated the 2026-11-30 GA as "Step 5" at 40 — a different build, and the
//! GA has no Surplus listing), Mistral Pixtral Large 2502 and Voxtral Mini
//! 3B 2507 (no AA intelligence pages). AA rated new families with no
//! Surplus listing that therefore get no rows: Step 5 (40), Muse Wonder
//! Full (50), ERNIE 5.5 Flash Preview (31), JoyAI-VL (28), Ling-3.2-air
//! (23), Quasar 1.2 358B (23), the K2 Horizon family (18 flagship / 14
//! 32B / 14 MoVA / 11 7B / 8 3.7B / 3 0.9B), Solar Pro 4 (14), Mi:dm K 3.0
//! Pro (11), A.X-K2 (9), LFM3-1.7B (6), Gemma 4 E4B (5), Mistral Medium
//! 3.5 (5), North Mini Code (3), and LFM3-VL-2B (2); LingSante-3.1-flash
//! is registered but unscored.
//!
//! Deliberately unrated (no AA presence as of 2026-10-23): Aion 2.0/3.0/3.0
//! Mini, Hermes 3 405B (AA rates only the Hermes 4 generation), Palmyra
//! Vision 7B, Qwen 2.5 7B, GPT-OSS Safeguard
//! 20B/120B, Grok 4.20 Multi-Agent Beta, Venice rebrands, uncensored finetunes
//! such as GLM 4.7 Flash Heretic (Abliterated Large V2, DeepSeek V4.1 Flash
//! Uncensored, and the four base-naming OrcaCyber abliterations above are
//! the lone exceptions — their listings name the base checkpoint, so they
//! proxy instead of sitting unrated), Seed 2.1
//! Turbo and Seed-2.0-Code, the 2026-09-11 Sakana
//! listings (Fugu Max, Fugu Ultra v2), TypeSafe's JEV 1.13 decisions model,
//! and Fireworks Ember-1 (a Kimi-K3-derived reasoning model; AA has no page,
//! and it deliberately does NOT proxy Kimi K3 — it is a derivative build, not
//! the same checkpoint). The 2026-10-18 listings join them: Qwen3.7 Flash (AA
//! rates the 3.7 Plus/Max tiers but has no Flash page, and no same-checkpoint
//! sibling to proxy), LiquidAI's LFM2.5-24B-A2B (AA's LFM2.5 pages cover only
//! the 1.2B–8B small models; the 24B-A2B is not the LFM2 24B A2B checkpoint),
//! Moondream 3 Preview and Moondream 3.1 (vision-language; no AA pages),
//! Pareto 26.9 (no AA page), and Elorian's Glimpse (no AA page). The undated
//! Qwen3.8 Flash and Qwen3.8 Omni Flash SKUs joined them on 2026-10-23 when
//! AA removed the undated `qwen3-8-flash` page: only the distinct Aug-26
//! `qwen3-8-flash-next` preview remains rated, and a different build is not
//! a proxy source. The 2026-10-29..11-09 listings join them: Particle AI's
//! Particle-1 (2026-10-29; a token-efficient coding model post-trained on
//! DeepSeek V4.1 Flash — a derivative build under the Ember-1 rule, and no
//! AA page), the non-proxy OrcaCyber SKUs of 2026-11-02 (the DeepSeek V4.1
//! Flash abliteration's undated base row is itself a v5 dash so there is
//! nothing to proxy, and Ultra 1.0 / Zero 1.0 / Zero 1.5 name no base
//! checkpoint at all), Tencent's Hy4 preview (superseded by the GA the Hy4
//! row reads), and Z.ai's GLM 5.3 FlashX Legal (2026-11-02; legal-domain
//! MID-training and post-training on top of GLM-5.3-FlashX — different
//! weights, so neither an alias nor a proxy). AA rated new families with no
//! Surplus listing that therefore get no rows: Inkling 2 Small (31),
//! Agnes 2.5 Pro Theta (24), Nanbeige4.3-33B (20), JT-4.1 Flash 236B
//! (19), Apodex 1.1 (14), K-EXAONE 2.0 (8), Granite 4.2 8B/3B (5), North
//! Mini Code (3), Nemotron 3 Nano 4B (2).
//! MiMo-V2.6-Pro-UltraSpeed is a same-checkpoint speed wrapper, not an
//! unrated model: it inherits the MiMo-V2.6-Pro row because benchmark
//! matching strips the `ultraspeed` deployment token. AA had additionally
//! REMOVED the GLM-4.5 and Llama 3.2 3B pages between v4.1.2 and v4.3, so
//! those families lost their rows then rather than keeping stale v4.1-scale
//! numbers. Unrated models fall back to the composite's small neutral prior
//! for the missing evidence instead of renormalizing it away, so absent rows
//! cost coverage confidence but never invent capability.

use crate::model_id::benchmark_model_key;
use crate::types::score_benchmark;
use crate::types::{Benchmark, BenchmarkKind};

pub(crate) const ARTIFICIAL_ANALYSIS_SNAPSHOT_DATE: &str = "2026-12-02";
pub(crate) const ARTIFICIAL_ANALYSIS_SNAPSHOT_VERSION: &str = "v5.0.2";

/// How far back a documented launch counts as the current generation for the
/// composite's coverage floor: unrated snapshot families launched within this
/// window of the snapshot date keep a chart presence at their priors (the
/// GLM 5.4 rule — "no benchmark yet" must not mean "off the chart"), while
/// legacy families AA never measured stay off. One quarter, the same horizon
/// AA's own status filter uses to hide superseded releases.
pub(crate) const CURRENT_GENERATION_DAYS: i64 = 92;

/// `(model name, AA Intelligence score)` pairs, one representative row per
/// family. Names should mirror Surplus display names so exact-key joins hit
/// before fuzzy matching has to.
pub(crate) const SNAPSHOT_ROWS: &[(&str, Option<f64>)] = &[
    // Added 2026-12-02 for the v5.0.2 sweep (see the header notes). OpenAI's
    // GPT-6.2 generation, both evaluated 2026-11-17 and listed 2026-11-18:
    // Astra (max 62.19 → 62) is the new OpenAI flagship between Fable 5.2
    // (65) and Gemini 4 Carbon (60), with Sol (max 57.26 → 57) one tier
    // under it — over the superseded GPT-6.1 Sol's bundled 55. The Pro SKUs
    // serve the same weights at the base prices ($2/$10 and $8/$40) with
    // `reasoning.mode: "pro"` and inherit through SAME_WEIGHTS_SKU_ALIASES.
    ("GPT-6.2 Astra", Some(62.0)),
    ("GPT-6.2 Astra Pro", Some(62.0)), // same weights as GPT-6.2 Astra; see SAME_WEIGHTS_SKU_ALIASES
    ("GPT-6.2 Sol", Some(57.0)),
    ("GPT-6.2 Sol Pro", Some(57.0)), // same weights as GPT-6.2 Sol; see SAME_WEIGHTS_SKU_ALIASES
    // Added 2026-12-02: Google's Gemini 4 Neon, evaluated across four
    // efforts on 2026-11-18 (low 44 / medium 55 / high 60 / xhigh 61.55 →
    // 62 — the best effort it exposes, no max). Between Fable 5.2 (65) and
    // GPT-6.2 Astra. No Surplus listing yet, so the row lands ahead of it
    // (the Gemini 4 Argon pattern); `neon` is a codename, not a deployment
    // token, so the key joins nothing else.
    ("Gemini 4 Neon", Some(62.0)),
    // Added 2026-12-02: Alibaba's Qwen 4 Max — the Qwen 4 generation's first
    // index entry (payload 42.79 → 43, single measurement, no effort
    // variants), listed 2026-11-16 at $1.42/$4.27 with native video input.
    // The board's short name "Qwen4 Max" keys to the same canonical key as
    // the Surplus spelling (the qwen split plus the stripped `max` tier
    // token), so the live overlay exact-joins this row.
    ("Qwen 4 Max", Some(43.0)),
    // Added 2026-12-02: Amazon's Ergo (payload 38.02 → 38, single
    // measurement) — the leaderboard FAQ's #2 open-weights model behind Kimi
    // K3.1 Pro — listed on Surplus 2026-12-02 at $1/$3.
    ("Amazon Ergo", Some(38.0)),
    // Added 2026-12-02: Thinking Machines' Inkling 2 generation, both
    // listed. Small (payload 30.68 → 31, listed 2026-11-13 at $0.30/$1.00)
    // and Mini (payload 20.13 → 20, listed 2026-11-21 at $0.07/$0.27); the
    // boards name them without the creator prefix, so `alias_display_name`
    // maps both onto these prefixed display names (the original Inkling's
    // alias pattern).
    ("Thinking Machines: Inkling 2 Small", Some(31.0)),
    ("Thinking Machines: Inkling 2 Mini", Some(20.0)),
    // Added 2026-12-02: GLM 5.4, Z.ai's flagship successor to GLM-5.3
    // (listed 2026-11-23, native image+video input, 1M context). AA rates
    // no page and no board measures it yet, so the row is unrated — and the
    // composite's current-generation coverage keeps it ON the chart at an
    // estimated neutral prior instead of dropping it (see the header notes).
    // It is NOT a proxy for GLM-5.3: a new flagship generation is a
    // different build, the same rule that keeps derivative builds honest.
    ("GLM 5.4", None),
    // Added 2026-12-02 (the uncensored catch-up; see the header notes). All
    // four name their base checkpoints in the listing text, so they ~proxy
    // those bases' current reads and the app's uncensored flag marks them
    // 🔓 independently of the proxy.
    ("GLM 5.3 Uncensored", Some(32.0)), // ~proxy: GLM-5.3; refusal directions removed per the listing
    ("Z.ai: GLM 5.3 Abliterated", Some(32.0)), // ~proxy: GLM-5.3; Z.ai's own refusal-removed FP8 build
    ("Z.ai: GLM 5.3 Flash Abliterated", Some(28.0)), // ~proxy: GLM-5.3-Flash
    ("DeepSeek V4.1 Flash 1017 Uncensored", Some(32.0)), // ~proxy: the 1017 build (listing names base_model DeepSeek-V4.1-Flash-1017; re-read with its base 2026-12-02)
    // Added 2026-11-12 for the 2026-11-03..11-12 window (see the header
    // notes): the index moved to v5.0.1 (2026-11-03, CritPt v2 regrade) and
    // Claude Fable 5.2 took the lead. Anthropic's most capable model
    // (flagship successor to Fable 5.1, gains in coding/reasoning/vision)
    // was evaluated across every effort on 2026-11-09 — max (default
    // fallback) 64.56 → display 65, five points over Gemini 4 Carbon — and
    // listed on Surplus the same day, so the row and its listing land
    // together. It also tops AA-3D at 1,271 Elo (live board).
    ("Claude Fable 5.2", Some(65.0)),
    // Added 2026-11-12: Google's new Gemini 4 tier between Argon and Carbon,
    // evaluated across all four efforts on 2026-11-12 (low 27 / medium 41 /
    // high 51 / xhigh 54). Read at xhigh — the best effort it exposes (no
    // max). No Surplus listing yet, so the row lands ahead of it (the Gemini
    // 4 Argon pattern); `hydrogen` is a codename, not a deployment token, so
    // the key joins nothing else.
    ("Gemini 4 Hydrogen", Some(54.0)),
    // Added 2026-11-12: Meta's smallest most-efficient agentic model
    // (tool calls, coding subtasks, routing), evaluated 2026-11-09 (max 36,
    // xhigh 34) and listed the same day; AA's article headlines it as the
    // cheapest 36 on the index — matching Haiku 5.5 (max) at a third of the
    // cost per task.
    ("Muse Ember", Some(36.0)),
    // Added 2026-11-12: Tencent's Hy4 GA — the official release over the
    // August preview, "comprehensive improvements... particularly strong
    // gains in agentic capabilities" — evaluated 2026-11-04 at 34.56 → 35
    // (single measurement, no effort variants) and listed the same day. The
    // board's short name is "Tencent Hy4" and `tencent` is not a stripped
    // creator prefix, so the row carries it (the listing "Tencent: Hy4"
    // exact-joins). The preview listing is a different, superseded build and
    // stays unrated.
    ("Tencent Hy4", Some(35.0)),
    // Added 2026-11-12: the OrcaCyber cybersecurity line listed 2026-11-02.
    // Its abliterated fast tiers name their base checkpoints, so they
    // ~proxy the base row's v5 read exactly the way Abliterated Large V2
    // ~proxies GLM-5.3 — the app's uncensored flag marks the listings
    // independently of the proxy. The DeepSeek V4.1 Flash abliteration
    // cannot proxy (the undated base row is itself a v5 dash), and the
    // Ultra/Zero tiers name no base — see the unrated notes.
    (
        "OrcaCyber: GLM 5.3 Flash Abliterated / Uncensored",
        Some(28.0),
    ), // ~proxy: GLM-5.3-Flash's v5 read; AA rates no page
    (
        "OrcaCyber: MiMo V2.6 Flash Abliterated / Uncensored",
        Some(27.0),
    ), // ~proxy: MiMo-V2.6-Flash; AA rates no page
    (
        "OrcaCyber: MiniMax M3.1 Flash Abliterated / Uncensored",
        Some(29.0),
    ), // ~proxy: MiniMax M3.1 Flash; AA rates no page
    (
        "OrcaCyber: Qwen3.8 Flash Next Abliterated / Uncensored",
        Some(28.0),
    ), // ~proxy: AA's newly rated Qwen3.8-Flash-Next; AA rates no page (re-read with its base 2026-12-02: live 28.47)
    // Added 2026-10-28 (same-day second bump, hours after the v5.0
    // rebaseline): Google's Gemini 4 Carbon launched and took the index lead
    // at 59, read at high reasoning — the only effort it exposes (the Argon
    // situation; payload 59.43, page display 59) — one point over Claude
    // Opus 5.5's 58 and the first leader change since 2026-09-22. `carbon`
    // is a codename, not a deployment token, so the key joins nothing else.
    // No Surplus listing yet, so the row lands ahead of it (the Gemini 4
    // Argon pattern). Its agentic results live mostly on AA's own boards —
    // AA-Briefcase 1,609 Elo (#1) and AutomationBench-AA 77.8% (#1), which
    // the app fetches live; AA's payload also carries Terminal-Bench 4.0 at
    // 65.2% and FrontierCode 2.0 at 40.6%, but the Harbor and Cognition
    // leaderboards the app reads have not measured it yet, so the composite
    // carries it on sparse evidence until they do. Re-read 2026-11-12
    // (v5.0.1 CritPt v2 regrade): 59 → 60 (payload 60.03; the 2026-11-01..02
    // evaluations also rated its medium/low variants at 58/54). Its Surplus
    // listing landed 2026-11-10 behind the existing row.
    ("Gemini 4 Carbon", Some(60.0)),
    // Added 2026-10-28 for the v5.0 rebaseline (see the header notes).
    // GPT-6.1 Terra is OpenAI's new cost-efficient tier under GPT-6.1 Sol —
    // the cheapest top-10 model on the index at $0.96 per task — read at the
    // max effort the GPT-6 Surplus SKUs expose via `reasoning_effort`. It
    // enters at 51, between Sol (55) and Gemini 4 Argon (50), ahead of its
    // Surplus listing (the Gemini 4 Argon pattern); `terra` is a tier name,
    // not a deployment token, so the key joins nothing else. Kimi K3.1 Pro
    // re-read 55 → 46: the v5 scale pushed the open-weights frontier down
    // (now 12 points under the leader, up from 3), and its agentic gains
    // (Terminal-Bench 4.0 67%, AA-Briefcase 1,846 Elo) live on live boards.
    // K3.1 Pro re-read again 46 → 47 with the v5.0.2 regrade (payload
    // 46.55, live 2026-12-02); the FAQ's open-weights podium cites 47.
    ("GPT-6.1 Terra", Some(51.0)),
    ("Kimi K3.1 Pro", Some(47.0)), // re-read 2026-12-02 (v5.0.2): payload 46.55; was 55.0 at the 2026-10-24 entry, 46.0 under v5.0
    // Added in the second 2026-10-23 bump (the full-table re-read; see the
    // header notes). DeepSeek V4.1 Flash Uncensored was read as dealignai's
    // uncensored finetune of the 1017 build per its own listing copy — but
    // dealignai's LATER 1017-uncensored listing (2026-10-27) explicitly
    // disambiguates the two SKUs and dates this one to the Sept-10 base,
    // whose undated row is a v5 dash: nothing to proxy, so the row is
    // unrated now (the 1017 build has its own uncensored row above).
    // MiMo-V2.6-Flash finally got its AA page (the unrated note had
    // been waiting for it); re-read under v5.0 alongside its Pro sibling.
    // Inkling is Thinking Machines' model, listed on Surplus since
    // 2026-07-24 as an auto-proposed SKU ("from openrouter, venice. Awaiting
    // review.") that nonetheless carries live asks; AA rates it 25 at xhigh,
    // the only effort measured, so the row reads that. Inkling Small (26 →
    // 13 under v5.0) is a separate SKU with no Surplus listing and gets no
    // row.
    ("DeepSeek V4.1 Flash Uncensored", None), // unrated: dealignai's Sept-10-base abliteration per the 1017 listing's own disambiguation; the undated base row is a v5 dash (was ~proxy 33.0)
    ("MiMo-V2.6-Flash", Some(27.0)),
    ("Thinking Machines: Inkling", Some(13.0)), // xhigh; re-read 2026-12-02 (v5.0.2): payload 12.53 → 13; `thinking machines` is not a stripped creator prefix
    // Added 2026-10-23 for AA's 2026-10-22 release; re-read under v5.0
    // (2026-10-28). Ling 3.1 Flash 1019 is the 1019 dated refresh of
    // inclusionAI's Flash family; like the other dated refreshes the release
    // tag stays in the key so the undated row keeps its own measurement, and
    // the v5 board's short name aliases onto this row in
    // `alias_display_name`. Muse Spark 1.2 Contributor is the
    // contributor-licensed SKU of the 1.2 weights (Surplus lists
    // `muse-spark-1.2-contributor`); AA rates no page of its own, so the row
    // carries the 1.2 measurement and SAME_WEIGHTS_SKU_ALIASES passes board
    // evidence through — until now the SKU joined the 1.2 rows only through
    // the 0.80 fuzzy bar, one rename away from the 1.3 Contributor split.
    // Both rows keep their v4.3.2 reads: v5.0 has no Muse Spark measurement.
    ("inclusionAI: Ling 3.1 Flash 1019", Some(30.0)), // re-read 2026-11-12 (v5.0.1): payload 29.57 → 30
    ("Meta: Muse Spark 1.2 Contributor", None),       // same weights; see SAME_WEIGHTS_SKU_ALIASES
    // Added 2026-10-20 for the Surplus listings of 2026-10-18..10-20;
    // re-read 2026-10-28 under v5.0 except where noted. MiniMax M3.1 Flash
    // re-read 43 → 29 (single measurement). Qwen3.8 Max (0902) reads the
    // canonical page AA re-pointed at the 0902 snapshot; re-read 45.4 → 34.
    // The old undated 0803 build is deprecated and Surplus delisted the
    // undated SKU, but the undated row below stays so undated leaderboard
    // slugs keep joining. Qwen3.8 Max Prime (higher-throughput
    // same-checkpoint SKU) inherits through the stripped `prime` token, not a
    // row. Ling 3.1 Flash carries the `inclusionAI: ` display prefix because
    // that creator is not stripped (same as Cohere/Inception); its v5 board
    // short name aliases onto the row in `alias_display_name`. Beam 1.0 is
    // Reflection's open-weights 501B A23B reasoning model; re-read 30 → 18.
    // Muse Spark Open is read at xhigh, the only effort AA measured for the
    // open-weights coding SKU; re-read 39 → 25. GLM 5.3 FlashX ~proxies
    // GLM-5.3-Flash: it is the same checkpoint served at up to 200 tok/s,
    // but `flashx` cannot be a stripped deployment token because that would
    // collapse the key onto GLM-5.3, the wrong base — and GLM-5.3-Flash has
    // no v5 measurement, so both rows keep their v4.3.2 reads.
    ("MiniMax M3.1 Flash", Some(29.0)),
    ("Qwen3.8 Max (0902)", Some(34.0)),
    ("inclusionAI: Ling 3.1 Flash", None), // not re-measured on v5.0 (dash); unrated (was 41.0 on v4.3.2)
    ("Reflection: Beam 1.0 501B A23B", Some(18.0)), // re-read 2026-10-28 (v5.0): Beam 1.0 page 17.73
    ("Muse Spark Open", Some(25.0)),
    // GLM-5.3-FlashX is the same checkpoint served at up to 200 tok/s (see
    // SAME_WEIGHTS_SKU_ALIASES); AA rates no FlashX page, but the base
    // Flash gained a v5 read with the 2026-11-09 Endpoint-Accuracy coverage
    // expansion, so the row ~proxies it again (was unrated while Flash was a
    // v5 dash).
    ("GLM-5.3-FlashX", Some(28.0)), // ~proxy: GLM-5.3-Flash's v5 read; same checkpoint
    // Added 2026-10-17 for the Surplus listings of 2026-10-15..10-17;
    // re-read 2026-10-28 under v5.0. DeepSeek V4.1 Flash 1017 is the 1017
    // dated refresh of the V4.1 Flash family; like the 0731 build of V4
    // Flash it keeps its release tag in the key, so the undated family row
    // (the 0910 build) stays separate — and keeps its v4.3.2 read, since the
    // undated page is a v5 dash. NVIDIA's Nemotron 3.5 Super VL is the 3.5
    // generation's Super tier with native vision input; re-read 26 → 14.
    // Mistral Large 4's listing priced its matrix at $0.0000 (100%-off
    // launch window) and joins its Preview-read row below.
    ("DeepSeek V4.1 Flash 1017", Some(32.0)), // re-read 2026-12-02 (v5.0.2): payload 32.40 → 32 (was 32.59 → 33 under v5.0.1)
    ("NVIDIA Nemotron 3.5 Super VL", Some(14.0)),
    // Added 2026-10-15 for the Surplus listings of 2026-10-07..10-15;
    // re-read 2026-10-28 under v5.0. Claude Haiku 5.5 re-read 43 → 36 (max —
    // the same page configuration its Sonnet/Opus 5.5 siblings use); its
    // batch SKU is the same weights on the Batch API at half the interactive
    // price, so it inherits through the stripped `batch` deployment token
    // rather than a row of its own. Abliteration AI's Abliterated Large V2
    // is GLM-5.3 with the refusal directions ablated out plus a post-ablation
    // finetune; AA rates no page, and because the listing names the base
    // checkpoint (unlike derivative builds such as Ember-1) the row ~proxies
    // GLM-5.3's v5 read — the app also flags the listing as uncensored so it
    // can be filtered without reading the proxy as a measurement. Meta's
    // Muse Wonder re-read 52 → 43 (max; the stronger Full sibling, 50, has
    // no public API). Mistral Large 4 was read off its Preview release
    // (2026-10-06) through the 2026-10-28 sweep; the 2026-10-29 GA release
    // re-pointed the canonical page at the GA build and the read moved
    // 25 → 26 (see the header notes). Gemini 4 Argon's general listing
    // (2026-10-14) and the "Meta: Muse Spark 1.3" SKU join existing rows via
    // creator-prefix stripping; Muse Spark 1.3 keeps its v4.3.2 read (no v5
    // measurement yet).
    ("Claude Haiku 5.5", Some(37.0)), // re-read 2026-12-02 (v5.0.2): payload 36.54 → 37 (was 36.0)
    ("Abliterated Large V2", Some(32.0)), // ~proxy: GLM-5.3 with refusal directions removed; AA rates no page
    ("Muse Wonder", Some(44.0)),          // re-read 2026-11-12 (v5.0.1): payload 43.57 → 44
    ("Mistral Large 4", Some(26.0)), // re-read 2026-10-29 (v5.0): the GA build; was 25.0 off the deprecated Preview
    // Added 2026-09-30 (second same-day bump), re-read 2026-10-28 under
    // v5.0. Gemini 4 Argon re-read 53 → 50 at high reasoning — still the
    // highest effort Argon exposes — then 50 → 51 with the v5.0.2 regrade
    // (payload 50.51, live 2026-12-02). `argon` is a codename, not a
    // stripped deployment token, so the key joins nothing else.
    ("Gemini 4 Argon", Some(51.0)),
    // Added 2026-09-30 for the Surplus listings of 2026-09-29..09-30;
    // re-read 2026-10-28 under v5.0. GPT-6.1 Sol re-read 52 → 55 (max
    // effort) — the v5 scale now places it alongside GPT-6 Astra's 57, well
    // clear of GPT-6 Sol's retained 48. Its Pro SKU is a
    // `reasoning.mode: "pro"` execution mode of the same weights (see
    // SAME_WEIGHTS_SKU_ALIASES). Mercury 2.5 is Inception's diffusion-LLM
    // refresh of Mercury 2; the name carries the `Inception: ` prefix so it
    // exact-joins the Surplus display name (`inception` is not a stripped
    // creator prefix, same as Cohere); its v5 read is a dash, so the
    // v4.3.2 read is retained. Seed-2.0-Code has no AA page and is unrated —
    // see the header notes.
    ("GPT-6.1 Sol", Some(55.0)),
    ("GPT-6.1 Sol Pro", Some(55.0)), // same weights as GPT-6.1 Sol; see SAME_WEIGHTS_SKU_ALIASES
    ("Inception: Mercury 2.5", None),
    // Added 2026-09-29 for the Surplus listings of 2026-09-23..09-29;
    // re-read 2026-10-28 under v5.0. Claude Sonnet 5.5 re-read 56 → 54
    // (adaptive reasoning at max effort with default fallback — the same
    // page configuration Opus 5.5 was read at). Command A+ re-read 13 → 6.
    // The Qwen3.8 Omni Flash row that ~proxied its text sibling was removed
    // on 2026-10-23 when AA deleted the sibling's page.
    ("Claude Sonnet 5.5", Some(55.0)), // re-read 2026-11-12 (v5.0.1 CritPt v2 regrade): 54 → 55 (max)
    ("Cohere: Command A+", Some(6.0)),
    // Added 2026-09-22 for the Surplus listings of 2026-09-20..09-22; the
    // v5.0 rebaseline re-read these rows where AA measures them. Claude Opus
    // 5.5 stayed the AA leader at 58 through the v5.0 rebaseline. GPT-6 Sol
    // has no v5 measurement (its page reads null; AA marks it "no publicly
    // available API"), so its row keeps the v4.3.2 read. Grok 4.7 re-read
    // 46 → 34 at xhigh, the best effort it exposes (v5 also measures a high
    // run at 35; the row stays xhigh per the no-max policy). MiMo-V2.6-Pro
    // re-read 46 → 30; the UltraSpeed SKU and the V2.6-Flash row are covered
    // by the header notes. GPT-6 Luna re-read 38 → 28.
    ("Claude Opus 5.5", Some(59.0)), // re-read 2026-11-12 (v5.0.1 CritPt v2 regrade): 58 → 59 (max); lost the lead to Claude Fable 5.2 (65)
    ("GPT-6 Sol", None), // not re-measured on v5.0 (page reads null); unrated (was 48.0 on v4.3.2)
    ("GPT-6 Sol Pro", None), // same weights as GPT-6 Sol; see SAME_WEIGHTS_SKU_ALIASES
    ("Grok 4.7", Some(35.0)), // xhigh; re-read 2026-11-12 (v5.0.1): 34 → 35 (payload 35.49)
    ("MiMo-V2.6-Pro", Some(30.0)),
    ("GPT-6 Luna", Some(28.0)),     // re-read 2026-10-28 (v5.0): was 38.0
    ("GPT-6 Luna Pro", Some(28.0)), // same weights as GPT-6 Luna; see SAME_WEIGHTS_SKU_ALIASES
    // Added 2026-09-19 for the Surplus listings of 2026-09-03..09-11;
    // re-read 2026-10-28 under v5.0 where AA measures the family. GPT-6
    // Astra re-read 52.8 → 57 (max), closing to one point under the leader.
    // Claude Fable 5.1 re-read 53.4 → 49 (max with fallback). DeepSeek V4.1
    // Flash is the 09-10 refresh and has no v5 measurement, so it is unrated
    // rather than carrying its old-scale read. Muse Spark 1.3 Contributor is
    // Meta's contributor-licensed SKU of the 1.3 weights, which AA does not
    // rate separately, so it ~proxies the base row's v5 read.
    ("Claude Fable 5.1", Some(49.0)),
    ("GPT-6 Astra", Some(57.0)),
    ("Claude Opus 5", None),
    ("Claude Fable 5", None),
    ("GPT-5.6 Sol", None),
    ("Grok 4.6", None),
    ("Kimi K3", None),
    ("GLM-5.3", Some(32.0)),
    ("GLM-5.3-Flash", Some(28.0)), // gained a v5 read 2026-11-09 (Endpoint Accuracy v1.1 coverage); payload 27.80 → 28
    ("Qwen3.8 Max", Some(34.0)),
    ("Qwen3.8 2.4T A95B", None),
    ("GPT-5.6 Terra", None),
    ("Muse Spark 1.3", Some(37.0)), // re-read 2026-11-12: the hidden page publishes v5 36.62 → 37 (was 48 on v4.3.2)
    ("Meta: Muse Spark 1.3 Contributor", Some(36.0)), // same weights; see SAME_WEIGHTS_SKU_ALIASES (AA rates no Contributor page)
    ("Muse Spark 1.2", None),
    ("DeepSeek V4.1 Flash", None), // not re-measured on v5.0: the undated 0910 build has no current-scale score, so its v4.3.2 39.0 is NOT retained — it outranked the better 1017 refresh (32.0) purely on scale
    ("Gemini 3.8 Flash", Some(31.0)), // re-read 2026-10-28 (v5.0): was 41.2
    ("Gemini 3.7 Flash", None),
    ("Gemini 3.6 Flash", None),
    ("Grok 4.5", None),
    ("Claude Sonnet 5", None),
    ("GPT-5.5", None),
    ("Claude Opus 4.8", None),
    ("Claude Opus 4.7", None),
    ("Muse Spark 1.1", None),
    ("Muse Glimmer 30B", Some(6.0)), // re-read 2026-10-28 (v5.0): was 17.0
    ("DeepSeek V4 Pro 0813", Some(23.0)), // re-read 2026-10-28 (v5.0): was 36.0
    ("GLM-5.2", None),
    ("GPT-5.4", None),
    ("GPT-5.4 Mini", None),
    ("GPT-5.4 Nano", None),
    ("GPT-5.2", None),
    ("GPT-5 Mini", None),
    ("DeepSeek V4 Flash 0731", None), // not re-measured on v5.0; unrated (was 34.0 on v4.3.2)
    ("GPT-5.6 Luna", None),
    ("Gemini 3.5 Flash", None),
    ("Gemini 3.5 Flash Lite", Some(12.0)), // re-read 2026-10-28 (v5.0): was 22.0
    ("Gemini 3.1 Pro Preview", None),
    ("Gemini 3.1 Flash-Lite", None),
    ("Gemini 3 Flash Preview", None),
    ("Claude Sonnet 4.6", None),
    ("MiniMax-M3", Some(19.0)), // re-read 2026-10-28 (v5.0): was 29.0
    ("MiniMax-M2.7", None),
    ("MiniMax-M2.5", None),
    ("MiniMax-M2.1", None),
    ("MiniMax-M2", None),
    ("DeepSeek V4 Pro", Some(23.0)), // re-read 2026-10-28 (v5.0): the canonical page measures the 0813 build, now at 23
    ("Kimi K2.6", None),
    ("Claude Opus 4.6", None),
    ("Qwen3.8 27B", Some(20.0)), // re-read 2026-10-28 (v5.0, xhigh): was 33.9
    ("Kimi K2.7 Code", None),
    ("Kimi K2 Thinking", None),
    ("Kimi K2", None),
    ("MiMo-V2.5-Pro", None),
    ("MiMo-V2.5", None),
    ("Hy3", None),
    ("DeepSeek V4 Flash", None), // not re-measured on v5.0; unrated (was 34.0 on v4.3.2)
    ("GLM-5.1", None),
    ("GLM-5", None),
    ("GLM-4.7", None),
    ("GLM-4.7-Flash", None),
    ("GLM-4.6", None),
    // GLM-4.5 had a v4.1.1-era row (20.0); AA removed its model page before
    // v4.3, so the family is unrated now and falls back to the neutral prior.
    ("GLM-4.5-Air", None),
    ("Grok 4.3", None),
    ("Grok 4.1 Fast", None), // not re-measured on v5.0; unrated (was 11.0 on v4.3.2)
    ("Grok 4", None),
    ("NVIDIA Nemotron 3 Ultra 550B A55B", Some(12.0)), // re-read 2026-10-28 (v5.0): was 23.4; the board's short name aliases onto this row
    ("NVIDIA Nemotron 3.5 Lightning 30B", Some(6.0)), // gained a v5 read 2026-12-02 (v5.0.2 regrade): payload 5.53 → 6 (pre-v5 13.0 prior dropped; the board's short name fuzzy-joins at the 0.80 bar)
    ("Claude 4.5 Sonnet", None),
    ("Claude Opus 4.5", None),
    ("Kimi K2.5", None),
    ("Qwen3.5 397B A17B", None),
    ("Qwen3.5 122B A10B", None),
    ("DeepSeek V3.2", None),
    ("DeepSeek V3.1", None),
    ("DeepSeek V3.1 Terminus", None),
    // AA folded the R1 0528 refresh into the base DeepSeek R1 page, so both
    // Surplus SKUs read the same v4.3 measurement (see
    // SAME_WEIGHTS_SKU_ALIASES).
    ("DeepSeek R1 0528", None),
    ("DeepSeek R1", None),
    ("Qwen3.6 27B", None),
    ("Qwen3.6 35B A3B", None),
    ("Qwen3.5 35B A3B", None),
    ("Qwen3 Next 80B A3B Instruct", None),
    ("Qwen3 Coder Next", None),
    ("Qwen3 Coder 480B", None),
    ("Qwen3 Coder 480B Turbo", None), // same weights served faster; see SAME_WEIGHTS_SKU_ALIASES
    ("Gemma 4 31B", Some(4.0)), // re-read 2026-11-12 (v5.0.1): gained a v5 read (payload 4.38 → 4)
    ("Gemma 4 26B A4B", Some(4.0)), // gained a v5 read 2026-12-02 (v5.0.2 regrade): payload 3.97 → 4 (pre-v5 16.7 prior dropped)
    ("Claude 4.5 Haiku", None),
    ("GPT-5.5 Instant", None),
    ("gpt-oss-120b", Some(4.0)), // re-read 2026-11-12 (v5.0.1): gained a v5 read (payload 3.82 → 4)
    ("gpt-oss-20b", None),
    ("Qwen3 235B A22B 2507", None),
    ("Mistral Small 3.2", None),
    ("Mistral Small 3.2 24B Instruct", None), // same model, open-weights listing name; see SAME_WEIGHTS_SKU_ALIASES
    ("Mistral Small 4", Some(4.0)), // re-read 2026-11-12 (v5.0.1): gained a v5 read (payload 4.30 → 4)
    ("Mistral Large 3", None),
    ("Llama 4 Scout", None),
    ("Llama 3.3 70B", None),
    //
    // Backfill (re-read from the v4.3 model pages on 2026-09-19): remaining
    // Surplus catalog text models. `~proxy` rows reuse the closest variant AA
    // does rate.
    //
    // OpenAI
    ("GPT-4o", None),
    ("GPT-4o Mini", None),
    ("GPT-5 Nano", None),
    ("GPT-5.2 Codex", None),
    ("GPT-5.3 Codex", None),
    ("GPT-5.6 Sol Pro", None), // same weights as GPT-5.6 Sol; see SAME_WEIGHTS_SKU_ALIASES
    ("GPT-5.6 Terra Pro", None), // same weights as GPT-5.6 Terra; see SAME_WEIGHTS_SKU_ALIASES
    ("GPT-5.6 Luna Pro", None), // same weights as GPT-5.6 Luna; see SAME_WEIGHTS_SKU_ALIASES
    // Google
    ("Gemini 2.5 Pro", None),
    ("Gemini 2.5 Flash", None),
    // xAI
    ("Grok 4.20 Beta", None),
    ("Grok Build 0.1", None),
    ("Grok Code Fast 1", None),
    // Z AI
    // GLM-4.7-Thinking's AA page was folded into the base GLM-4.7 page (see
    // SAME_WEIGHTS_SKU_ALIASES), so the SKU reads the base measurement.
    ("GLM-4.7-Thinking", None),
    ("GLM-5 Turbo", None),
    ("GLM 5V Turbo", None),
    // Meta — Llama 3.2 3B lost its AA page along with GLM-4.5; it was an
    // ~est row already and stays unrated under v4.3.
    // Gemma open models
    ("Gemma 3 27B", None),
    ("Gemma 3 12B", None),
    ("Gemma 3 4B", None),
    ("Gemma 4 E2B", None),
    // Mistral family
    ("Magistral Small 2509", None),
    ("Ministral 14B 3.0", None),
    ("Ministral 3 8B", None),
    ("Ministral 3B", None),
    ("Devstral 2 123B", None),
    // NVIDIA
    ("NVIDIA Nemotron 3 Super 120B", None),
    ("NVIDIA Nemotron Cascade 2 30B", None),
    ("NVIDIA Nemotron 3 Nano 30B A3B", None),
    ("NVIDIA Nemotron Nano 12B v2", None), // not re-measured on v5.0; unrated (was 6.0 on v4.3.2)
    ("NVIDIA Nemotron Nano 9B v2", None),
    // Qwen
    ("Qwen 3.7 Max", None),
    ("Qwen 3.7 Plus", None),
    ("Qwen3.5 Plus", None),  // ~proxy: Qwen3.5 Omni Plus
    ("Qwen3.5 Flash", None), // ~proxy: Qwen3.5 Omni Flash, itself unrated on v5.0 (was 12.0 on v4.3.2)
    ("Qwen 3.5 9B", None),
    ("Qwen3 VL 235B A22B", None), // not re-measured on v5.0; unrated (was 10.0 on v4.3.2)
    ("Qwen3 235B A22B Thinking 2507", None),
    ("Qwen3 32B", None),
    ("Qwen3 30B A3B", None), // reasoning variant (instruct is lower)
    ("Qwen3 Coder 30B A3B Instruct", None),
    // Others
    ("Mercury 2", None),
    ("Trinity Large Thinking", None),
];

/// Same-weights SKU aliases: `(SKU display name, base variant name, what the
/// SKU is)`. Rows Surplus sells as separate SKUs that are actually the SAME
/// weights as an already-rated variant — `reasoning.mode: "pro"` execution
/// modes, licensing tiers, same-checkpoint speed variants the key normalizer
/// cannot strip, and duplicate listing names. Each needs its own snapshot row
/// so Surplus prices join, but no leaderboard measures the SKU itself, so the
/// score is inherited from the base variant. The builder appends an
/// inheritance note to the rendered row name, and the composite's alias pass
/// (`build_agentic_composite`) resolves the SKU's canonical model key to the
/// base variant in every source so same-weights SKUs rate identically.
///
/// This is the mechanism for same-weights pairs whose canonical keys differ.
/// Wrappers the key normalizer strips (`prime`, `ultraspeed`, `batch`,
/// `e2ee`, `web`, `private`, …) collapse onto the base key by construction and
/// need no entry here. Same-checkpoint speed variants whose wrapper token
/// CANNOT be stripped because it would collapse onto the wrong base (FlashX
/// would fold onto GLM-5.3 instead of GLM-5.3-Flash) belong here instead.
pub(crate) const SAME_WEIGHTS_SKU_ALIASES: &[(&str, &str, &str)] = &[
    // `reasoning.mode: "pro"` execution modes of the same weights.
    ("GPT-6.2 Sol Pro", "GPT-6.2 Sol", "reasoning.mode: pro"),
    ("GPT-6.2 Astra Pro", "GPT-6.2 Astra", "reasoning.mode: pro"),
    ("GPT-6.1 Sol Pro", "GPT-6.1 Sol", "reasoning.mode: pro"),
    ("GPT-6 Sol Pro", "GPT-6 Sol", "reasoning.mode: pro"),
    ("GPT-6 Luna Pro", "GPT-6 Luna", "reasoning.mode: pro"),
    ("GPT-5.6 Sol Pro", "GPT-5.6 Sol", "reasoning.mode: pro"),
    ("GPT-5.6 Terra Pro", "GPT-5.6 Terra", "reasoning.mode: pro"),
    ("GPT-5.6 Luna Pro", "GPT-5.6 Luna", "reasoning.mode: pro"),
    // Added 2026-10-23 after the Muse Spark 1.3 regression: same-weights SKUs
    // whose keys differ from the base must inherit the base's live board
    // evidence, or the composite rates the same checkpoint twice — the
    // Contributor SKU sat at its AA prior (85.4) while the base joined the
    // LiveBench 2.0 boards and landed at 70.9. FlashX is the same-checkpoint
    // speed variant that cannot be a stripped token (see the header notes).
    // R1 0528 is the refresh AA folded into the base DeepSeek R1 page, so both
    // Surplus SKUs serve the same weights. Mistral Small 3.2 24B Instruct is
    // the open-weights listing name of Mistral Small 3.2, and Qwen3 Coder
    // 480B Turbo is the 480B checkpoint served faster (same weights, like the
    // prime/ultraspeed wrappers).
    (
        "Meta: Muse Spark 1.3 Contributor",
        "Muse Spark 1.3",
        "contributor-licensed SKU of the same weights",
    ),
    // Found 2026-10-23 in the same audit's Surplus catalog sweep: the 1.2
    // generation's Contributor SKU had no snapshot row, so it joined the 1.2
    // rows only through the 0.80 fuzzy bar.
    (
        "Meta: Muse Spark 1.2 Contributor",
        "Muse Spark 1.2",
        "contributor-licensed SKU of the same weights",
    ),
    (
        "GLM-5.3-FlashX",
        "GLM-5.3-Flash",
        "same checkpoint at up to 200 tok/s",
    ),
    (
        "DeepSeek R1 0528",
        "DeepSeek R1",
        "refresh AA folded into the base page",
    ),
    (
        "Mistral Small 3.2 24B Instruct",
        "Mistral Small 3.2",
        "open-weights listing name of the same model",
    ),
    (
        "GLM-4.7-Thinking",
        "GLM-4.7",
        "thinking-mode page AA folded into the base",
    ),
    (
        "Qwen3 Coder 480B Turbo",
        "Qwen3 Coder 480B",
        "same weights served faster",
    ),
];

/// Old-index (v4.3.2) → v5.0 score re-anchoring, fitted on the 39 families
/// AA measured on both indices. v5's harder, more private task sets cut the
/// sub-frontier hardest — small models fell to ~0.5x their old score, the
/// open-weights mid frontier to ~0.65–0.75x — while the current proprietary
/// flagships held (0.84–1.0x). These piecewise-linear hinges trace that
/// shape; on the dual-measured cohort the fit's residuals have a ~1.5-point
/// median, which is plenty for a prior carrying ~0.07–0.18 of posterior
/// weight. Estimates only ever feed the composite prior (see
/// [`PRE_V5_READS`]); they never plot on the board.
pub(crate) const PRE_V5_SCALE_HINGES: &[(f64, f64)] = &[
    (0.0, 0.0),
    (13.0, 6.0),  // Command A+ 13→6: the small-model floor
    (25.0, 12.0), // Inkling 25→12, Nemotron 3 Ultra 23.4→12
    (36.0, 22.0), // DeepSeek V4 Pro 0813 36→23
    (46.0, 32.0), // GLM-5.3 / DeepSeek 1017 / Grok 4.7-class 45-46→32-34
    (52.0, 41.0), // Muse Wonder 52→43 (the current flagships that held sit
    // above every family this estimates)
    (58.0, 58.0), // the leader held: Opus 5.5 58→58
];

/// Re-anchor one pre-v5 (v4.3.2) Intelligence read onto the v5.0 scale by
/// linear interpolation through [`PRE_V5_SCALE_HINGES`]. Monotone by
/// construction, clamped to the 0–58 anchor span.
pub(crate) fn reanchor_pre_v5_score(score: f64) -> f64 {
    let hinges = PRE_V5_SCALE_HINGES;
    if score <= hinges[0].0 {
        return hinges[0].1;
    }
    for window in hinges.windows(2) {
        let (lo_score, lo_est) = window[0];
        let (hi_score, hi_est) = window[1];
        if score <= hi_score {
            let t = (score - lo_score) / (hi_score - lo_score);
            return lo_est + t * (hi_est - lo_est);
        }
    }
    hinges[hinges.len() - 1].1
}

/// Last pre-v5 (v4.3.2) Intelligence read for every family the v5 index has
/// not re-measured — the reads the 2026-10-23 full-table re-read left behind
/// when the v5.0 rebaseline swept them to `None`. Each becomes a disclosed
/// `~est` composite prior via [`reanchor_pre_v5_score`]; the row itself
/// stays unrated (dash) until AA publishes a v5 value, at which point the
/// live overlay replaces both the dash and the estimate. Entries must name
/// `None` rows of [`SNAPSHOT_ROWS`] (a family re-rated on v5 drops its
/// entry here); the reads include the `~proxy`/`~est` values of the old
/// index, which is fine — an estimate of an estimate still beats inventing
/// a cohort-median standing.
pub(crate) const PRE_V5_READS: &[(&str, f64)] = &[
    ("Meta: Muse Spark 1.2 Contributor", 39.8),
    ("inclusionAI: Ling 3.1 Flash", 41.0),
    ("Inception: Mercury 2.5", 12.0),
    ("GPT-6 Sol", 48.0),
    ("GPT-6 Sol Pro", 48.0),
    ("Claude Opus 5", 50.7),
    ("Claude Fable 5", 49.7),
    ("GPT-5.6 Sol", 47.1),
    ("Grok 4.6", 44.4),
    ("Kimi K3", 43.8),
    ("Qwen3.8 2.4T A95B", 40.0),
    ("GPT-5.6 Terra", 42.3),
    ("Muse Spark 1.2", 39.8),
    ("DeepSeek V4.1 Flash", 39.0),
    ("Gemini 3.7 Flash", 39.4),
    ("Gemini 3.6 Flash", 34.3),
    ("Grok 4.5", 39.1),
    ("Claude Sonnet 5", 38.4),
    ("GPT-5.5", 38.0),
    ("Claude Opus 4.8", 42.0),
    ("Claude Opus 4.7", 40.7),
    ("Muse Spark 1.1", 34.3),
    ("GLM-5.2", 34.0),
    ("GPT-5.4", 39.0),
    ("GPT-5.4 Mini", 24.0),
    ("GPT-5.4 Nano", 21.2),
    ("GPT-5.2", 30.4),
    ("GPT-5 Mini", 17.4),
    ("DeepSeek V4 Flash 0731", 34.0),
    ("GPT-5.6 Luna", 37.5),
    ("Gemini 3.5 Flash", 33.0),
    ("Gemini 3.1 Pro Preview", 30.4),
    ("Gemini 3.1 Flash-Lite", 16.0),
    ("Gemini 3 Flash Preview", 26.3),
    ("Claude Sonnet 4.6", 24.7),
    ("MiniMax-M2.7", 23.2),
    ("MiniMax-M2.5", 22.8),
    ("MiniMax-M2.1", 20.9),
    ("MiniMax-M2", 18.6),
    ("Kimi K2.6", 27.5),
    ("Claude Opus 4.6", 26.4),
    ("Kimi K2.7 Code", 26.3),
    ("Kimi K2 Thinking", 22.0),
    ("Kimi K2", 12.7),
    ("MiMo-V2.5-Pro", 26.4),
    ("MiMo-V2.5", 22.3),
    ("Hy3", 25.0),
    ("DeepSeek V4 Flash", 34.0),
    ("GLM-5.1", 26.4),
    ("GLM-5", 27.9),
    ("GLM-4.7", 22.2),
    ("GLM-4.7-Flash", 14.9),
    ("GLM-4.6", 14.9),
    ("GLM-4.5-Air", 11.1),
    ("Grok 4.3", 25.4),
    ("Grok 4.1 Fast", 11.0),
    ("Grok 4", 22.0),
    ("Claude 4.5 Sonnet", 19.3),
    ("Claude Opus 4.5", 23.7),
    ("Kimi K2.5", 23.0),
    ("Qwen3.5 397B A17B", 18.0),
    ("Qwen3.5 122B A10B", 16.2),
    ("DeepSeek V3.2", 16.0),
    ("DeepSeek V3.1", 13.7),
    ("DeepSeek V3.1 Terminus", 13.9),
    ("DeepSeek R1 0528", 13.1),
    ("DeepSeek R1", 13.1),
    ("Qwen3.6 27B", 21.0),
    ("Qwen3.6 35B A3B", 18.0),
    ("Qwen3.5 35B A3B", 19.3),
    ("Qwen3 Next 80B A3B Instruct", 9.6),
    ("Qwen3 Coder Next", 9.0),
    ("Qwen3 Coder 480B", 11.9),
    ("Qwen3 Coder 480B Turbo", 11.9),
    ("Claude 4.5 Haiku", 15.4),
    ("GPT-5.5 Instant", 26.0),
    ("gpt-oss-20b", 9.0),
    ("Qwen3 235B A22B 2507", 12.0),
    ("Mistral Small 3.2", 7.0),
    ("Mistral Small 3.2 24B Instruct", 7.0),
    ("Mistral Large 3", 9.7),
    ("Llama 4 Scout", 6.0),
    ("Llama 3.3 70B", 7.7),
    ("GPT-4o", 8.4),
    ("GPT-4o Mini", 6.7),
    ("GPT-5 Nano", 13.0),
    ("GPT-5.2 Codex", 28.5),
    ("GPT-5.3 Codex", 32.5),
    ("GPT-5.6 Sol Pro", 47.1),
    ("GPT-5.6 Terra Pro", 42.3),
    ("GPT-5.6 Luna Pro", 37.5),
    ("Gemini 2.5 Pro", 16.0),
    ("Gemini 2.5 Flash", 9.9),
    ("Grok 4.20 Beta", 25.7),
    ("Grok Build 0.1", 27.2),
    ("Grok Code Fast 1", 14.1),
    ("GLM-4.7-Thinking", 22.2),
    ("GLM-5 Turbo", 26.6),
    ("GLM 5V Turbo", 23.0),
    ("Gemma 3 27B", 4.9),
    ("Gemma 3 12B", 3.8),
    ("Gemma 3 4B", 4.8),
    ("Gemma 4 E2B", 7.8),
    ("Magistral Small 2509", 8.6),
    ("Ministral 14B 3.0", 6.0),
    ("Ministral 3 8B", 5.0),
    ("Ministral 3B", 4.8),
    ("Devstral 2 123B", 9.4),
    ("NVIDIA Nemotron 3 Super 120B", 13.0),
    ("NVIDIA Nemotron Cascade 2 30B", 11.7),
    ("NVIDIA Nemotron 3 Nano 30B A3B", 8.9),
    ("NVIDIA Nemotron Nano 12B v2", 6.0),
    ("NVIDIA Nemotron Nano 9B v2", 6.8),
    ("Qwen 3.7 Max", 29.0),
    ("Qwen 3.7 Plus", 25.0),
    ("Qwen3.5 Plus", 20.4),
    ("Qwen3.5 Flash", 12.0),
    ("Qwen 3.5 9B", 11.0),
    ("Qwen3 VL 235B A22B", 10.0),
    ("Qwen3 235B A22B Thinking 2507", 12.7),
    ("Qwen3 32B", 7.2),
    ("Qwen3 30B A3B", 7.6),
    ("Qwen3 Coder 30B A3B Instruct", 9.6),
    ("Mercury 2", 11.0),
    ("Trinity Large Thinking", 10.9),
];

/// Exact-name lookup of a family's pre-v5 read.
pub(crate) fn pre_v5_read(model: &str) -> Option<f64> {
    PRE_V5_READS
        .iter()
        .find(|(name, _)| *name == model)
        .map(|(_, score)| *score)
}

/// Canonical keys and display names of UNRATED snapshot families documented
/// as launched within [`CURRENT_GENERATION_DAYS`] of the snapshot date — the
/// composite's current-generation coverage set (the GLM 5.4 rule): a listing
/// no board measures yet still plots, at its prior, instead of vanishing off
/// the chart until AA publishes a read. Legacy families without a documented
/// recent launch date stay off (the unrated-disclosure dashboard in the row
/// names remains their record).
pub(crate) fn current_unrated_families() -> Vec<(String, String)> {
    let snapshot_date =
        chrono::NaiveDate::parse_from_str(ARTIFICIAL_ANALYSIS_SNAPSHOT_DATE, "%Y-%m-%d")
            .expect("snapshot date parses");
    let cutoff = snapshot_date - chrono::Duration::days(CURRENT_GENERATION_DAYS);
    SNAPSHOT_ROWS
        .iter()
        .filter(|(_, score)| score.is_none())
        .filter_map(|(model, _)| {
            let released = crate::release_dates::release_date(model)?;
            let date = chrono::DateTime::from_timestamp(released, 0)?.date_naive();
            (date >= cutoff).then(|| (benchmark_model_key(model), (*model).to_owned()))
        })
        .filter(|(key, _)| !key.is_empty())
        .collect()
}

/// `39.0` renders "39", `44.9` stays "44.9" — for the row-name disclosure.
fn trim_trailing_zero(value: f64) -> String {
    let rendered = format!("{value:.1}");
    rendered.strip_suffix(".0").unwrap_or(&rendered).to_owned()
}

pub(crate) fn artificial_analysis_snapshot() -> Vec<Benchmark> {
    SNAPSHOT_ROWS.iter()
        .map(|(model, score)| {
            // `None` is a family AA has not re-measured under the current
            // index. It stays in the table so the row keeps its identity and
            // provenance, but it carries NO score: a v4.3.2 number left on a
            // v5.0 scale would outrank genuinely measured models (the undated
            // DeepSeek V4.1 Flash, 39.0 on the old scale, outranked its own
            // 1017 refresh at v5's 32.0). Families the previous index DID
            // measure keep that read as a re-anchored `~est` COMPOSITE prior
            // (see PRE_V5_READS) — never a plotted score; the rest fall back
            // to the composite's neutral prior like families AA never covered.
            let mut row = match score {
                Some(score) => score_benchmark(
                    *model,
                    *score,
                    None,
                    None,
                    BenchmarkKind::Model,
                ),
                None => Benchmark {
                    slug: (*model).to_owned(),
                    name: (*model).to_owned(),
                    creator: crate::model_id::infer_creator(model),
                    overall: None,
                    coding: None,
                    agentic_coding: None,
                    agent: None,
                    reasoning_effort: None,
                    kind: BenchmarkKind::Model,
                    tokens_per_task: None,
                    token_profile: None,
                },
            };
            let inherited = SAME_WEIGHTS_SKU_ALIASES.iter()
                .find(|(sku, _, _)| *sku == *model)
                .map(|(_, base, what)| (*base, *what));
            let unrated = if score.is_some() {
                String::new()
            } else if let Some(old) = pre_v5_read(model) {
                format!(
                    " · unrated on this index; pre-v5 {} re-anchored ~{} as the composite prior",
                    trim_trailing_zero(old),
                    trim_trailing_zero(reanchor_pre_v5_score(old)),
                )
            } else {
                " · unrated: no score published on this index".to_owned()
            };
            row.name = match inherited {
                Some((base, what)) => format!(
                    "{} [AA Intelligence {} · snapshot {}{} · inherited from {} — {}; same weights, not separately benchmarked]",
                    model,
                    ARTIFICIAL_ANALYSIS_SNAPSHOT_VERSION,
                    ARTIFICIAL_ANALYSIS_SNAPSHOT_DATE,
                    unrated,
                    base,
                    what,
                ),
                None => format!(
                    "{} [AA Intelligence {} · snapshot {}{}]",
                    model,
                    ARTIFICIAL_ANALYSIS_SNAPSHOT_VERSION,
                    ARTIFICIAL_ANALYSIS_SNAPSHOT_DATE,
                    unrated,
                ),
            };
            row
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_id::benchmark_model_key;

    #[test]
    fn unrated_rows_carry_no_score() {
        // A family AA has not re-measured under the current index must not
        // plot a stale number: mixing scales is what made the undated DeepSeek
        // V4.1 Flash (v4.3.2 39.0) outrank its own 1017 refresh (v5.0 32.0).
        let rows = artificial_analysis_snapshot();
        for (model, score) in SNAPSHOT_ROWS {
            if score.is_some() {
                continue;
            }
            let row = rows
                .iter()
                .find(|row| benchmark_model_key(&row.slug) == benchmark_model_key(model))
                .expect("unrated row still exists");
            assert_eq!(row.agentic_coding, None, "{model} must plot no score");
            assert!(
                row.name.contains("unrated"),
                "{model} must disclose that it is unrated: {}",
                row.name
            );
        }
    }

    #[test]
    fn unrated_families_do_not_outrank_their_measured_refresh() {
        // The reported regression: `deepseek-v4.1-flash` (no v5 measurement)
        // plotted above `DeepSeek V4.1 Flash 1017` (the better, measured
        // build). With the stale read gone, the unrated SKU has no score and
        // the measured refresh is the only one on the board — and the
        // re-anchored prior keeps the ordering honest too: the undated
        // family's ~est (39.0 -> 25) sits below the 1017 refresh's measured
        // 32 instead of above it.
        let rows = artificial_analysis_snapshot();
        let score_of = |name: &str| {
            rows.iter()
                .find(|b| benchmark_model_key(&b.slug) == benchmark_model_key(name))
                .and_then(|b| b.agentic_coding)
        };
        assert_eq!(score_of("DeepSeek V4.1 Flash"), None);
        assert!(score_of("DeepSeek V4.1 Flash 1017").is_some());
        let undated_est = reanchor_pre_v5_score(pre_v5_read("DeepSeek V4.1 Flash").unwrap());
        assert!(
            undated_est < score_of("DeepSeek V4.1 Flash 1017").unwrap(),
            "the undated family's ~est prior ({undated_est}) must sit below its measured 1017 refresh"
        );
    }

    #[test]
    fn pre_v5_reads_name_unrated_rows_and_stay_unique() {
        // The side table must only name `None` rows: a family re-rated on v5
        // carries a real score, and a live estimate alongside it would be a
        // second opinion the board never published.
        let none_rows: std::collections::HashSet<&str> = SNAPSHOT_ROWS
            .iter()
            .filter(|(_, score)| score.is_none())
            .map(|(model, _)| *model)
            .collect();
        let mut seen = std::collections::HashSet::new();
        assert!(!PRE_V5_READS.is_empty());
        for (model, old) in PRE_V5_READS {
            assert!(
                none_rows.contains(model),
                "{model} carries a v5 score; its pre-v5 read must be dropped"
            );
            assert!(seen.insert(*model), "duplicate pre-v5 read for {model}");
            assert!(
                old.is_finite() && *old > 0.0 && *old < 58.0,
                "{model}: implausible pre-v5 read {old}"
            );
        }
    }

    #[test]
    fn pre_v5_reanchor_never_inflates_a_read() {
        // The whole point of the transform: v5 compressed the scale below the
        // leader, so every re-anchored estimate must land strictly below its
        // pre-v5 read (and inside the v5 span), with the flagship-hold
        // segment the only place the curve flattens.
        for step in 1..57 {
            let old = f64::from(step);
            let est = reanchor_pre_v5_score(old);
            assert!(
                est < old,
                "reanchor({old}) = {est} must fall below the read"
            );
            assert!((0.0..=58.0).contains(&est));
        }
        // Spot-check the families that drove the reported overranking.
        // (Gemma 4 26B A4B left the table when AA re-measured it under
        // v5.0.2, so its case went with the entry.)
        let cases = [
            ("Grok 4.5", 39.1, 26.0),
            ("GLM-5.2", 34.0, 21.0),
            ("Kimi K2.6", 27.5, 15.0),
        ];
        for (model, old, ceiling) in cases {
            let est = reanchor_pre_v5_score(pre_v5_read(model).unwrap());
            assert_eq!(pre_v5_read(model), Some(old), "{model}: read drifted");
            assert!(
                est <= ceiling,
                "{model}: ~est {est} exceeds the {ceiling} ceiling (its measured successor class)"
            );
        }
        // And the estimate must stay below each family's measured successor
        // where v5 did re-measure the line.
        assert!(reanchor_pre_v5_score(39.1) < 35.0); // Grok 4.5 below Grok 4.7's 35
        assert!(reanchor_pre_v5_score(34.0) < 32.0); // GLM-5.2 below GLM-5.3's 32
    }

    #[test]
    fn rows_have_unique_normalized_keys() {
        let mut seen = std::collections::HashSet::new();
        for (model, _) in SNAPSHOT_ROWS {
            let key = benchmark_model_key(model);
            assert!(!key.is_empty(), "{model}: normalizes to an empty key");
            assert!(
                seen.insert(key.clone()),
                "duplicate normalized key `{key}` ({model}); collapse_benchmark_rows would silently drop one",
            );
        }
    }

    #[test]
    fn aa_board_name_aliases_resolve_onto_snapshot_rows() {
        // The AA boards (Intelligence Index, AA-3D, speed) name several
        // families under short forms that would fall under the fuzzy bar or
        // duplicate rows in the live overlay; every `alias_display_name`
        // entry must resolve onto a real snapshot row's canonical key.
        let rows = artificial_analysis_snapshot();
        let keys: std::collections::HashSet<String> = rows
            .iter()
            .map(|row| benchmark_model_key(&row.slug))
            .collect();
        for board_name in [
            "Inkling",
            "Inkling 2 Small",
            "Inkling 2 Mini",
            "Command A+",
            "Nemotron 3 Ultra",
            "Muse Glimmer",
            "Beam 1.0",
            "Ling 3.1 Flash 1019",
        ] {
            let aliased = crate::fetch::aa_names::alias_display_name(board_name);
            let key = benchmark_model_key(aliased);
            assert!(
                !key.is_empty() && keys.contains(&key),
                "board name {board_name:?} aliases to {aliased:?}, which matches no snapshot row",
            );
        }
    }
}
