//! Append-only, event-sourced history log.
//!
//! Space efficiency contract: a poll that changes nothing writes zero bytes.
//! The log stores *change events*, not samples:
//! - model identity strings are written once (`Added`), later frames reference
//!   a u16 id;
//! - timestamps are u32 varint deltas from the previous frame in the file;
//! - prices are quantized to 0.001 $/M tokens and stored as zigzag deltas of
//!   the quantized value, so sub-quantum wobble never writes (this is the
//!   change-detection epsilon);
//! - daily market telemetry (requests/volume) is summarized once per model per
//!   UTC day instead of per poll.
//!
//! Frames are `postcard`-encoded back to back with no length prefix (postcard
//! is self-delimiting per type). A crash mid-write can only corrupt the tail
//! frame; replay stops at the first undecodable frame and truncates the file
//! back to the last good offset.
//!
//! Format v2 (2026-10) rescaled `Telemetry` volume into true cents: v1 logs
//! had stored the feed's micro-USD volume misread as dollars. Opening a v1
//! log rescales its telemetry and rewrites the file in place.

use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const MAGIC: [u8; 4] = *b"PWH1";
/// Format history:
/// - v1: `Telemetry.volume_cents` stored the feed's micro-USD volume misread
///   as dollars — 1,000,000× too large.
/// - v2: `volume_cents` stores true cents. Opening a v1 log rescales its
///   telemetry and rewrites the file in place.
const FORMAT_VERSION: u8 = 2;
/// v1 stored `micro_usd * 100` per cent, so rescaling divides by 1e6.
const LEGACY_CENTS_PER_MICRO_CENT: u64 = 1_000_000;

/// Price resolution: 0.001 $/M tokens. Also the minimum price movement that
/// registers as a change.
pub(crate) const PRICE_QUANT: f64 = 0.001;
pub(crate) fn quantize_price(v: f64) -> i32 {
    (v / PRICE_QUANT).round() as i32
}

pub(crate) fn dequantize_price(q: i32) -> f64 {
    q as f64 * PRICE_QUANT
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum PriceField {
    Input,
    Output,
    CacheRead,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) enum EventKind {
    /// First time a model is ever seen. Owns the identity strings so every
    /// later frame only pays a u16 id.
    Added {
        slug: String,
        display: String,
        creator: String,
    },
    /// Zigzag delta (postcard varint) of the quantized price.
    Price { field: PriceField, delta: i32 },
    /// Legacy composite scores. New recordings never emit this variant;
    /// readers retain it so existing history logs remain decodable.
    Composite {
        capability: Option<i32>,
        deployment: Option<i32>,
    },
    /// Once-per-UTC-day summary of market telemetry.
    Telemetry { requests: u64, volume_cents: u64 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Frame {
    pub id: u16,
    /// Seconds since the previously written frame (0 for same-tick events).
    pub dt: u32,
    pub kind: EventKind,
}

pub(crate) struct Replay {
    /// Decoded frames with absolute unix timestamps (seconds).
    pub frames: Vec<(i64, Frame)>,
    pub file_bytes: u64,
}

pub(crate) struct EventStore {
    file: Option<File>,
    /// Unix seconds of the last written frame; used to compute `dt`.
    last_ts: i64,
    pub file_bytes: u64,
    pub frame_count: u64,
    pub degraded_reason: Option<String>,
}

impl EventStore {
    /// Opens (or creates) the log and replays it. A corrupt/unknown-format
    /// file is moved aside rather than lost; an unwritable location or a
    /// failed replay degrades to memory-only operation instead of taking the
    /// app down.
    pub fn open(path: &Path) -> (EventStore, Replay) {
        let (mut replay, note) = match Self::read_all(path) {
            Ok(r) => (r, None),
            Err(why) => (
                Replay {
                    frames: Vec::new(),
                    file_bytes: 0,
                },
                Some(why),
            ),
        };
        replay.frames.shrink_to_fit();
        let mut store = EventStore {
            file: None,
            last_ts: replay.frames.last().map(|(ts, _)| *ts).unwrap_or(0),
            file_bytes: replay.file_bytes,
            frame_count: replay.frames.len() as u64,
            degraded_reason: note,
        };
        // Only append to a log that replayed cleanly: a failed read leaves
        // `last_ts` at 0, and appending onto it would stamp every new event
        // decades into the future (and break per-day telemetry dedup). Stay
        // memory-only until the next launch replays the log successfully.
        if store.degraded_reason.is_none() {
            match OpenOptions::new().create(true).append(true).open(path) {
                Ok(file) => store.file = Some(file),
                Err(err) => store.degraded_reason = Some(format!("history not persisted: {err}")),
            }
        }
        (store, replay)
    }

    fn read_all(path: &Path) -> Result<Replay, String> {
        let bytes = match fs::read(path) {
            Ok(b) => b,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                let len = Self::fresh_log(path)?;
                return Ok(Replay {
                    frames: Vec::new(),
                    file_bytes: len,
                });
            }
            Err(err) => return Err(err.to_string()),
        };
        if bytes.len() < 5 || bytes[..4] != MAGIC || !matches!(bytes[4], 1..=FORMAT_VERSION) {
            let len = Self::archive_and_restart(path)?;
            return Ok(Replay {
                frames: Vec::new(),
                file_bytes: len,
            });
        }
        let legacy_volume = bytes[4] == 1;

        let mut frames = Vec::new();
        let mut ts: i64 = 0;
        let mut rest = &bytes[5..];
        let mut good = 5usize;
        let mut discarded = 0usize;
        while !rest.is_empty() {
            match postcard::take_from_bytes::<Frame>(rest) {
                Ok((frame, remaining)) => {
                    ts += frame.dt as i64;
                    good += rest.len() - remaining.len();
                    rest = remaining;
                    frames.push((ts, frame));
                }
                Err(_) => {
                    // Truncated/corrupt tail (crash mid-write). Drop it and
                    // shrink the file so the next append starts clean.
                    discarded = rest.len();
                    break;
                }
            }
        }
        let file_bytes = if discarded > 0 {
            good as u64
        } else {
            fs::metadata(path).map(|m| m.len()).unwrap_or(good as u64)
        };
        if discarded > 0
            && let Ok(file) = OpenOptions::new().write(true).open(path)
        {
            let _ = file.set_len(good as u64);
        }
        if legacy_volume {
            for (_, frame) in frames.iter_mut() {
                if let EventKind::Telemetry { volume_cents, .. } = &mut frame.kind {
                    *volume_cents = (*volume_cents + LEGACY_CENTS_PER_MICRO_CENT / 2)
                        / LEGACY_CENTS_PER_MICRO_CENT;
                }
            }
            return match Self::rewrite_current(path, &frames) {
                Ok(len) => Ok(Replay {
                    frames,
                    file_bytes: len,
                }),
                // Rewrite failed (disk error, file held by another process):
                // archive like an unknown format rather than mix v1-scale
                // frames with new-scale appends.
                Err(_) => Self::archive_and_restart(path).map(|len| Replay {
                    frames: Vec::new(),
                    file_bytes: len,
                }),
            };
        }
        Ok(Replay { frames, file_bytes })
    }

    /// Create an empty current-format log at `path`.
    fn fresh_log(path: &Path) -> Result<u64, String> {
        let mut file = File::create(path).map_err(|e| e.to_string())?;
        file.write_all(&MAGIC)
            .and_then(|_| file.write_all(&[FORMAT_VERSION]))
            .map_err(|e| e.to_string())?;
        Ok(5)
    }

    /// Move an unreadable log aside and start fresh. Each corruption event
    /// archives under its own timestamped name, so a second corruption never
    /// overwrites a previous archive (the name steps past ones already taken
    /// in the same millisecond — see [`Self::archive_target`]). Best-effort:
    /// if the rename is refused (locked file), the fresh log replaces the
    /// unreadable bytes.
    fn archive_and_restart(path: &Path) -> Result<u64, String> {
        let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%S%.3fZ").to_string();
        let archived = Self::archive_target(path, &stamp);
        let _ = fs::rename(path, &archived);
        Self::fresh_log(path)
    }

    /// The free archive name for `stamp`: the stamped name itself, or the
    /// first `…-1`, `…-2`, … step not taken by an earlier corruption. The
    /// stamp only resolves milliseconds and a rename silently replaces its
    /// target, so reusing a taken name would leave one archive where there
    /// were two corruptions. Stepped names keep sorting after their stamp
    /// and before any later one, so archive order stays oldest-first.
    fn archive_target(path: &Path, stamp: &str) -> PathBuf {
        let mut archived = path.with_extension(format!("bin.old-{stamp}"));
        let mut copy = 0u32;
        while archived.exists() {
            copy += 1;
            archived = path.with_extension(format!("bin.old-{stamp}-{copy}"));
        }
        archived
    }

    /// Rewrite the whole log at `path` in the current format (v1 migration).
    /// Encodes to a sibling temp file and renames over the original, so a
    /// crash mid-rewrite leaves the old log intact.
    fn rewrite_current(path: &Path, frames: &[(i64, Frame)]) -> Result<u64, String> {
        let tmp = path.with_extension("bin.tmp");
        let mut file = File::create(&tmp).map_err(|e| e.to_string())?;
        file.write_all(&MAGIC)
            .and_then(|_| file.write_all(&[FORMAT_VERSION]))
            .map_err(|e| e.to_string())?;
        let mut last = 0i64;
        for (ts, frame) in frames {
            let dt = (*ts - last).clamp(0, u32::MAX as i64) as u32;
            let encoded = postcard::to_allocvec(&Frame {
                dt,
                ..frame.clone()
            })
            .map_err(|e| e.to_string())?;
            file.write_all(&encoded).map_err(|e| e.to_string())?;
            last = *ts;
        }
        file.flush().map_err(|e| e.to_string())?;
        let len = fs::metadata(&tmp).map_err(|e| e.to_string())?.len();
        fs::rename(&tmp, path).map_err(|e| e.to_string())?;
        Ok(len)
    }

    /// Appends frames (absolute timestamps), flushing once. Returns bytes
    /// written; a write failure switches the store to degraded mode rather
    /// than aborting the poll.
    pub fn append(&mut self, events: &[(i64, Frame)]) -> usize {
        let Some(file) = self.file.as_mut() else {
            return 0;
        };
        if events.is_empty() {
            return 0;
        }
        let mut buf = Vec::new();
        let mut last = self.last_ts;
        for (ts, frame) in events {
            let dt = (*ts - last).clamp(0, u32::MAX as i64) as u32;
            let mut encoded = postcard::to_allocvec(&Frame {
                dt,
                ..frame.clone()
            })
            .expect("history frame serialization cannot fail");
            buf.append(&mut encoded);
            last = *ts;
        }
        match file.write_all(&buf).and_then(|_| file.flush()) {
            Ok(()) => {
                self.last_ts = last;
                self.file_bytes += buf.len() as u64;
                self.frame_count += events.len() as u64;
                buf.len()
            }
            Err(err) => {
                // Degraded mode means what the doc above says: stop writing.
                // A failed `write_all` may have emitted a partial frame, and a
                // later append would land after that garbage — on the next
                // launch the replay stops at the first undecodable frame and
                // silently discards every good event appended past it.
                self.degraded_reason = Some(format!("history write failed: {err}"));
                self.file = None;
                0
            }
        }
    }

    pub fn degraded_reason(&self) -> Option<&str> {
        self.degraded_reason.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_path(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join("paretowatch-history-tests")
            .join(format!("{tag}-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        dir.join("history.bin")
    }

    fn added_frame(id: u16, slug: &str) -> Frame {
        Frame {
            id,
            dt: 0,
            kind: EventKind::Added {
                slug: slug.into(),
                display: slug.into(),
                creator: "openai".into(),
            },
        }
    }

    /// Existing `history.bin.old-<timestamp>` archives of `path`, oldest
    /// first (the timestamp sorts lexicographically).
    fn archives_of(path: &Path) -> Vec<PathBuf> {
        let prefix = format!("{}.old-", path.file_name().unwrap().to_string_lossy());
        let mut found: Vec<PathBuf> = fs::read_dir(path.parent().unwrap())
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(&prefix))
            })
            .collect();
        found.sort();
        found
    }

    #[test]
    fn frames_roundtrip_through_disk() {
        let path = temp_path("roundtrip");
        let _ = fs::remove_file(&path);
        let base = 1_700_000_000i64;
        {
            let mut store = EventStore::open(&path).0;
            assert!(store.degraded_reason().is_none());
            store.append(&[
                (base, added_frame(0, "openai/gpt-x")),
                (
                    base + 60,
                    Frame {
                        id: 0,
                        dt: 0,
                        kind: EventKind::Price {
                            field: PriceField::Input,
                            delta: quantize_price(2.5),
                        },
                    },
                ),
                (
                    base + 120,
                    Frame {
                        id: 0,
                        dt: 0,
                        kind: EventKind::Composite {
                            capability: Some(777),
                            deployment: None,
                        },
                    },
                ),
            ]);
        }
        {
            let (store, replay) = EventStore::open(&path);
            assert_eq!(replay.frames.len(), 3);
            assert_eq!(replay.frames[0].0, base);
            assert_eq!(replay.frames[2].0, base + 120);
            assert_eq!(
                replay.frames[1].1.kind,
                EventKind::Price {
                    field: PriceField::Input,
                    delta: quantize_price(2.5)
                }
            );
            assert_eq!(store.frame_count, 3);
        }
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn zero_events_write_zero_bytes() {
        let path = temp_path("noop");
        let _ = fs::remove_file(&path);
        let mut store = EventStore::open(&path).0;
        let before = store.file_bytes;
        assert_eq!(store.append(&[]), 0);
        assert_eq!(store.file_bytes, before);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn truncated_tail_is_discarded_and_file_shrunk() {
        let path = temp_path("truncated");
        let _ = fs::remove_file(&path);
        {
            let mut store = EventStore::open(&path).0;
            store.append(&[(1, added_frame(0, "a/b"))]);
            drop(store);
            let mut file = OpenOptions::new().append(true).open(&path).unwrap();
            // Simulate a crash mid-frame: half a valid frame's bytes.
            let half = postcard::to_allocvec(&added_frame(1, "c/d")).unwrap();
            file.write_all(&half[..half.len() / 2]).unwrap();
            drop(file);
        }
        let corrupted_len = fs::metadata(&path).unwrap().len();
        {
            let (_, replay) = EventStore::open(&path);
            assert_eq!(replay.frames.len(), 1);
            assert_eq!(fs::metadata(&path).unwrap().len(), replay.file_bytes);
            assert!(replay.file_bytes < corrupted_len);
        }
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn quantization_is_stable_and_lossless_for_repr() {
        assert_eq!(quantize_price(2.5004), 2500);
        assert_eq!(dequantize_price(quantize_price(2.5)), 2.5);
        // Sub-epsilon change quantizes identically → no event.
        assert_eq!(quantize_price(1.0001), quantize_price(1.0004));
    }

    #[test]
    fn bad_magic_archives_and_restarts() {
        let path = temp_path("badmagic");
        let _ = fs::remove_file(&path);
        fs::write(&path, b"JUNKJUNKJUNK").unwrap();
        let (store, replay) = EventStore::open(&path);
        assert_eq!(replay.frames.len(), 0);
        assert_eq!(store.frame_count, 0);
        assert!(fs::read(&path).unwrap()[..4] == MAGIC);
        let archives = archives_of(&path);
        assert_eq!(archives.len(), 1);
        assert_eq!(fs::read(&archives[0]).unwrap(), b"JUNKJUNKJUNK");
        let _ = fs::remove_file(&path);
        for archive in archives {
            let _ = fs::remove_file(archive);
        }
    }

    #[test]
    fn archive_names_step_past_names_already_taken() {
        // Two corruptions inside one stamp must not share an archive name:
        // the rename silently replaces its target, so the second would
        // overwrite the first (CI, 2026-12-02: two corruptions opened
        // back-to-back landed in one millisecond and left one archive).
        // The end-to-end test above only hits that window when timing
        // cooperates; this pins the stepping directly.
        let path = temp_path("archive-step");
        let _ = fs::remove_file(&path);
        let stamp = "20260101T000000Z";
        let first = EventStore::archive_target(&path, stamp);
        assert_eq!(
            first.file_name().unwrap().to_string_lossy(),
            "history.bin.old-20260101T000000Z"
        );
        fs::write(&first, b"first").unwrap();
        let second = EventStore::archive_target(&path, stamp);
        assert_eq!(
            second.file_name().unwrap().to_string_lossy(),
            "history.bin.old-20260101T000000Z-1"
        );
        fs::write(&second, b"second").unwrap();
        let third = EventStore::archive_target(&path, stamp);
        assert_eq!(
            third.file_name().unwrap().to_string_lossy(),
            "history.bin.old-20260101T000000Z-2"
        );
        // A later stamp still sorts after every step of the earlier one, so
        // `archives_of` keeps listing archives oldest-first.
        let later = EventStore::archive_target(&path, "20260101T000001Z");
        assert!(later > third);
        let _ = fs::remove_file(&first);
        let _ = fs::remove_file(&second);
    }

    #[test]
    fn second_corruption_preserves_the_first_archive() {
        let path = temp_path("double-corruption");
        let _ = fs::remove_file(&path);
        fs::write(&path, b"first-corruption").unwrap();
        EventStore::open(&path);
        fs::write(&path, b"second-corruption").unwrap();
        EventStore::open(&path);
        // Each corruption event kept its own bytes: the timestamped archive
        // name means the second one cannot overwrite the first.
        let archives = archives_of(&path);
        assert_eq!(archives.len(), 2);
        assert_eq!(fs::read(&archives[0]).unwrap(), b"first-corruption");
        assert_eq!(fs::read(&archives[1]).unwrap(), b"second-corruption");
        let _ = fs::remove_file(&path);
        for archive in archives {
            let _ = fs::remove_file(archive);
        }
    }

    #[test]
    fn unreadable_log_degrades_to_memory_only() {
        // A log path whose parent does not exist cannot be read (missing) or
        // written: the store must degrade to memory-only operation without
        // panicking.
        let path = std::env::temp_dir()
            .join("paretowatch-history-tests")
            .join("missing-parent")
            .join(format!("degraded-{}", std::process::id()))
            .join("history.bin");
        let (mut store, replay) = EventStore::open(&path);
        assert_eq!(replay.frames.len(), 0);
        assert!(store.degraded_reason().is_some());
        assert!(store.file.is_none());
        assert_eq!(store.append(&[(1_000, added_frame(0, "a/b"))]), 0);
    }

    /// A replay failure must leave the store memory-only: appending onto an
    /// unreplayed log would compute `dt` from `last_ts == 0` and stamp every
    /// event decades into the future. Simulate an unreadable-but-writable
    /// log by holding a handle that denies read-sharing (so `fs::read` fails
    /// with a sharing violation) while still permitting append access.
    #[cfg(windows)]
    #[test]
    fn append_after_failed_replay_does_not_touch_the_log() {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_WRITE: u32 = 0x2;
        let path = temp_path("replay-failed");
        let _ = fs::remove_file(&path);
        {
            let mut store = EventStore::open(&path).0;
            store.append(&[(1_000, added_frame(0, "a/b"))]);
        }
        let good = fs::read(&path).unwrap();
        {
            let _lock = OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_WRITE)
                .open(&path)
                .unwrap();
            let (mut store, replay) = EventStore::open(&path);
            assert!(replay.frames.is_empty());
            assert!(store.degraded_reason().is_some());
            // The unreadable log is never opened for append.
            assert!(store.file.is_none());
            assert_eq!(store.append(&[(2_000, added_frame(1, "c/d"))]), 0);
        }
        // The append wrote nothing: the replayed bytes are intact.
        assert_eq!(fs::read(&path).unwrap(), good);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn v1_volume_cents_are_rescaled_and_file_rewritten_as_v2() {
        let path = temp_path("v1migrate");
        let _ = fs::remove_file(&path);
        // Hand-built v1 log: its telemetry stored the feed's micro-USD volume
        // misread as dollars ($962 traded was written as 96_200_000_000
        // micro-cents) alongside ordinary Added/Price frames.
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&MAGIC);
        bytes.push(1);
        bytes.extend_from_slice(
            &postcard::to_allocvec(&added_frame(0, "anthropic/opus-5-5")).unwrap(),
        );
        bytes.extend_from_slice(
            &postcard::to_allocvec(&Frame {
                id: 0,
                dt: 86_400,
                kind: EventKind::Telemetry {
                    requests: 20_000,
                    volume_cents: 96_200_000_000,
                },
            })
            .unwrap(),
        );
        bytes.extend_from_slice(
            &postcard::to_allocvec(&Frame {
                id: 0,
                dt: 0,
                kind: EventKind::Price {
                    field: PriceField::Input,
                    delta: quantize_price(2.5),
                },
            })
            .unwrap(),
        );
        fs::write(&path, bytes).unwrap();

        {
            let (_, replay) = EventStore::open(&path);
            assert_eq!(replay.frames.len(), 3);
            assert_eq!(
                replay.frames[1].1.kind,
                EventKind::Telemetry {
                    requests: 20_000,
                    volume_cents: 96_200
                }
            );
            assert_eq!(
                replay.frames[2].1.kind,
                EventKind::Price {
                    field: PriceField::Input,
                    delta: quantize_price(2.5)
                }
            );
            // The file itself is now v2 and exactly the rewritten length.
            let head = fs::read(&path).unwrap();
            assert_eq!(head[4], FORMAT_VERSION);
            assert_eq!(head.len() as u64, replay.file_bytes);
        }
        // Reopening the migrated file must not divide again.
        {
            let (_, replay) = EventStore::open(&path);
            assert_eq!(
                replay.frames[1].1.kind,
                EventKind::Telemetry {
                    requests: 20_000,
                    volume_cents: 96_200
                }
            );
        }
        let _ = fs::remove_file(&path);
    }
}
