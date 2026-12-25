//! Food Pyramid tier unlock gates and versioned progress persistence.
//!
//! Tier gates climb the 1992-USDA pyramid from the base:
//! - L1 Fruits and L2 Veggies are unlocked from the start.
//! - L3 Bread & Grains requires clearing both L1 and L2.
//! - L4 Dairy and L5 Meats each require clearing L3.
//! - L6 Sweets & Fats requires clearing either L4 or L5.
//!
//! Persistence uses the engine's `save_store` seam so native builds write pretty JSON
//! to `saves/food-pyramid_progress.json` and web builds write the identical document to
//! `beinsiculous.games.food-pyramid.progress` (`insiculous_2d/docs/WEB_SAVES.md`).

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use engine_core::save_store;
use serde::{Deserialize, Serialize};

use crate::levels::{LEVELS, TIER_BREAD_GRAINS, TIER_DAIRY, TIER_FRUITS, TIER_MEATS, TIER_SWEETS_FATS, TIER_VEGGIES};

const CURRENT_VERSION: u32 = 1;
const RETRY_BACKOFF_SECONDS: [f32; 4] = [0.1, 0.2, 0.5, 1.0];
const SHUTDOWN_LOCK_WAIT: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ProgressDocument {
    version: u32,
    #[serde(default)]
    cleared: BTreeSet<String>,
}

enum SlotRead {
    Absent,
    Valid(ProgressDocument),
    Corrupt(String),
    UnsupportedVersion(u32),
    IoError(io::Error),
}

fn read_slot(path: &Path) -> SlotRead {
    match save_store::read(path) {
        Ok(None) => SlotRead::Absent,
        Ok(Some(raw)) => match serde_json::from_str::<ProgressDocument>(&raw) {
            Ok(document) if document.version == CURRENT_VERSION => SlotRead::Valid(document),
            Ok(document) => SlotRead::UnsupportedVersion(document.version),
            Err(error) => SlotRead::Corrupt(error.to_string()),
        },
        Err(error) => SlotRead::IoError(error),
    }
}

/// Persistent unlock progress for the six tiers of The Food Pyramid.
///
/// Shared across Solo and Co-op so households climbing the pyramid together share
/// tier access. Editor runs and tests construct this with `in_memory()`, which never
/// reads or writes any save slot.
#[derive(Debug, Default)]
pub(crate) struct PyramidProgress {
    path: Option<PathBuf>,
    cleared: BTreeSet<String>,
    /// Refuses writes when the slot holds a newer or unsupported schema version.
    write_fenced: bool,
    /// True when in-memory clears still need to be flushed to the slot.
    dirty: bool,
    retry_after: f32,
    retry_step: usize,
}

impl PyramidProgress {
    pub(crate) fn in_memory() -> Self {
        Self::default()
    }

    pub(crate) fn with_path(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let mut progress = Self {
            path: Some(path.clone()),
            cleared: BTreeSet::new(),
            write_fenced: false,
            dirty: false,
            retry_after: 0.0,
            retry_step: 0,
        };
        match read_slot(&path) {
            SlotRead::Absent => {}
            SlotRead::Valid(document) => {
                progress.cleared = document.cleared;
            }
            SlotRead::Corrupt(error) => {
                log::warn!(
                    "food pyramid: could not parse progress save {}: {error} — starting fresh in memory",
                    path.display()
                );
            }
            SlotRead::UnsupportedVersion(version) => {
                log::warn!(
                    "food pyramid: progress save {} uses unsupported version {version} — keeping slot untouched",
                    path.display()
                );
                progress.write_fenced = true;
            }
            SlotRead::IoError(error) => {
                log::warn!(
                    "food pyramid: could not read progress save {}: {error} — starting empty in memory",
                    path.display()
                );
            }
        }
        progress
    }

    pub(crate) fn is_cleared(&self, level_index: usize) -> bool {
        LEVELS
            .get(level_index)
            .is_some_and(|level| self.cleared.contains(level.id))
    }

    pub(crate) fn is_unlocked(&self, level_index: usize) -> bool {
        match level_index {
            TIER_FRUITS | TIER_VEGGIES => true,
            TIER_BREAD_GRAINS => self.is_cleared(TIER_FRUITS) && self.is_cleared(TIER_VEGGIES),
            TIER_DAIRY | TIER_MEATS => self.is_cleared(TIER_BREAD_GRAINS),
            TIER_SWEETS_FATS => self.is_cleared(TIER_DAIRY) || self.is_cleared(TIER_MEATS),
            _ => false,
        }
    }

    pub(crate) fn lock_reason(level_index: usize) -> Option<&'static str> {
        match level_index {
            TIER_BREAD_GRAINS => Some("Clear Fruits & Veggies to unlock"),
            TIER_DAIRY | TIER_MEATS => Some("Clear Bread & Grains to unlock"),
            TIER_SWEETS_FATS => Some("Clear Dairy or Meats to unlock"),
            _ => None,
        }
    }

    /// Mark `level_index` cleared, persist (or schedule retry if contended/unavailable),
    /// and return every tier index that transitioned from locked to unlocked.
    pub(crate) fn record_clear(&mut self, level_index: usize) -> Vec<usize> {
        let Some(level) = LEVELS.get(level_index) else {
            return Vec::new();
        };
        let was_unlocked: [bool; 6] = std::array::from_fn(|index| self.is_unlocked(index));
        let inserted = self.cleared.insert(level.id.to_string());
        if inserted || self.dirty {
            self.dirty = true;
            self.retry_step = 0;
            self.retry_after = 0.0;
            self.try_flush(false);
        }
        (0..LEVELS.len())
            .filter(|&index| !was_unlocked[index] && self.is_unlocked(index))
            .collect()
    }

    /// Retry any pending save after a lock contention or transient I/O error.
    pub(crate) fn tick_flush(&mut self, delta_time: f32) {
        if !self.dirty || self.path.is_none() || self.write_fenced {
            return;
        }
        self.retry_after = (self.retry_after - delta_time.max(0.0)).max(0.0);
        if self.retry_after == 0.0 {
            self.try_flush(false);
        }
    }

    /// Merge any clears saved by another session into memory without discarding
    /// unsaved local clears or weakening version/I/O safeguards.
    pub(crate) fn refresh_from_disk(&mut self) {
        let Some(path) = self.path.as_deref() else {
            return;
        };
        match read_slot(path) {
            SlotRead::Valid(disk) => {
                self.cleared.extend(disk.cleared);
            }
            SlotRead::UnsupportedVersion(version) => {
                log::warn!(
                    "food pyramid: progress save {} uses unsupported version {version} — keeping slot untouched",
                    path.display()
                );
                self.write_fenced = true;
            }
            SlotRead::Absent | SlotRead::Corrupt(_) | SlotRead::IoError(_) => {}
        }
    }

    /// Choose the most natural next tier to highlight after finishing `cleared_index`.
    pub(crate) fn next_suggested_level(&self, cleared_index: usize, newly_unlocked: &[usize]) -> usize {
        if let Some(&first_new) = newly_unlocked.first() {
            return first_new;
        }
        if let Some(next_open) = (0..LEVELS.len()).find(|&index| self.is_unlocked(index) && !self.is_cleared(index)) {
            return next_open;
        }
        cleared_index.min(LEVELS.len() - 1)
    }

    fn try_flush(&mut self, wait_for_lock: bool) {
        let Some(path) = self.path.clone() else {
            self.dirty = false;
            return;
        };
        if self.write_fenced {
            self.dirty = false;
            return;
        }

        let mut merged_disk = None;
        let mut hit_unsupported_version = None;
        let result: io::Result<()> = {
            let transaction = || -> io::Result<()> {
                let mut outgoing = self.cleared.clone();
                match read_slot(&path) {
                    SlotRead::Absent => {}
                    SlotRead::Valid(disk) => {
                        outgoing.extend(disk.cleared.iter().cloned());
                        merged_disk = Some(disk.cleared);
                    }
                    SlotRead::Corrupt(error) => {
                        log::warn!(
                            "food pyramid: replacing corrupt progress save {}: {error}",
                            path.display()
                        );
                    }
                    SlotRead::UnsupportedVersion(version) => {
                        hit_unsupported_version = Some(version);
                        return Ok(());
                    }
                    SlotRead::IoError(error) => {
                        // Never overwrite unseen disk progress after a read error.
                        return Err(error);
                    }
                }
                let document = ProgressDocument {
                    version: CURRENT_VERSION,
                    cleared: outgoing,
                };
                let json = serde_json::to_string_pretty(&document).map_err(io::Error::other)?;
                save_store::write(&path, &json)
            };
            if wait_for_lock {
                save_store::with_slot_lock_bounded(&path, SHUTDOWN_LOCK_WAIT, transaction)
            } else {
                save_store::with_slot_lock(&path, transaction)
            }
        };

        if let Some(version) = hit_unsupported_version {
            log::warn!(
                "food pyramid: progress save {} uses unsupported version {version} — refusing overwrite",
                path.display()
            );
            self.write_fenced = true;
            self.dirty = false;
            return;
        }

        match result {
            Ok(()) => {
                if let Some(disk_cleared) = merged_disk {
                    self.cleared.extend(disk_cleared);
                }
                self.dirty = false;
                self.retry_step = 0;
                self.retry_after = 0.0;
            }
            Err(error) => {
                log::warn!(
                    "food pyramid: deferring progress save {}: {error}",
                    path.display()
                );
                self.dirty = true;
                let step = self.retry_step.min(RETRY_BACKOFF_SECONDS.len() - 1);
                self.retry_after = RETRY_BACKOFF_SECONDS[step];
                self.retry_step = (self.retry_step + 1).min(RETRY_BACKOFF_SECONDS.len() - 1);
            }
        }
    }
}

impl Drop for PyramidProgress {
    fn drop(&mut self) {
        if self.dirty && self.path.is_some() && !self.write_fenced {
            self.try_flush(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_slot(name: &str) -> PathBuf {
        let unique = format!(
            "insiculous_breakout_progress_{}_{}_{}.json",
            name,
            std::process::id(),
            save_store::unix_seconds()
        );
        let path = std::env::temp_dir().join(unique);
        let _ = std::fs::remove_file(&path);
        let mut lock_name = path.as_os_str().to_os_string();
        lock_name.push(".lock");
        let _ = std::fs::remove_file(PathBuf::from(lock_name));
        path
    }

    fn cleanup_slot(path: &Path) {
        let _ = std::fs::remove_file(path);
        let mut lock_name = path.as_os_str().to_os_string();
        lock_name.push(".lock");
        let _ = std::fs::remove_file(PathBuf::from(lock_name));
    }

    #[test]
    fn initial_unlocks_and_pyramid_gates_follow_settled_rules() {
        let mut progress = PyramidProgress::in_memory();
        assert!(progress.is_unlocked(TIER_FRUITS));
        assert!(progress.is_unlocked(TIER_VEGGIES));
        assert!(!progress.is_unlocked(TIER_BREAD_GRAINS));
        assert!(!progress.is_unlocked(TIER_DAIRY));
        assert!(!progress.is_unlocked(TIER_MEATS));
        assert!(!progress.is_unlocked(TIER_SWEETS_FATS));

        // Clearing only L1 does not unlock L3.
        assert_eq!(progress.record_clear(TIER_FRUITS), Vec::<usize>::new());
        assert!(!progress.is_unlocked(TIER_BREAD_GRAINS));
        assert_eq!(progress.next_suggested_level(TIER_FRUITS, &[]), TIER_VEGGIES);

        // Clearing L2 completes the base and unlocks L3.
        assert_eq!(progress.record_clear(TIER_VEGGIES), vec![TIER_BREAD_GRAINS]);
        assert!(progress.is_unlocked(TIER_BREAD_GRAINS));
        assert!(!progress.is_unlocked(TIER_DAIRY));
        assert!(!progress.is_unlocked(TIER_MEATS));

        // Clearing L3 unlocks both L4 Dairy and L5 Meats.
        assert_eq!(progress.record_clear(TIER_BREAD_GRAINS), vec![TIER_DAIRY, TIER_MEATS]);
        assert!(progress.is_unlocked(TIER_DAIRY));
        assert!(progress.is_unlocked(TIER_MEATS));
        assert!(!progress.is_unlocked(TIER_SWEETS_FATS));

        // Clearing L4 alone unlocks L6 Sweets & Fats.
        assert_eq!(progress.record_clear(TIER_DAIRY), vec![TIER_SWEETS_FATS]);
        assert!(progress.is_unlocked(TIER_SWEETS_FATS));
    }

    #[test]
    fn clearing_meats_alone_also_unlocks_sweets_and_fats() {
        let mut progress = PyramidProgress::in_memory();
        progress.record_clear(TIER_FRUITS);
        progress.record_clear(TIER_VEGGIES);
        progress.record_clear(TIER_BREAD_GRAINS);
        assert!(!progress.is_unlocked(TIER_SWEETS_FATS));
        assert_eq!(progress.record_clear(TIER_MEATS), vec![TIER_SWEETS_FATS]);
        assert!(progress.is_unlocked(TIER_SWEETS_FATS));
    }

    #[test]
    fn persistence_round_trips_merges_and_preserves_unknown_versions() {
        let path = temp_slot("round_trip");

        let mut session_a = PyramidProgress::with_path(&path);
        assert!(!path.exists(), "opening a fresh game never creates a save file");
        let mut session_b = PyramidProgress::with_path(&path);

        session_a.record_clear(TIER_FRUITS);
        session_b.record_clear(TIER_VEGGIES);

        assert!(
            !session_a.is_unlocked(TIER_BREAD_GRAINS),
            "before refreshing, session A has not yet seen session B's clear"
        );
        session_a.refresh_from_disk();
        assert!(
            session_a.is_unlocked(TIER_BREAD_GRAINS),
            "existing session picks up another session's unlock on refresh"
        );

        let reloaded = PyramidProgress::with_path(&path);
        assert!(reloaded.is_cleared(TIER_FRUITS), "merge kept session A's clear");
        assert!(reloaded.is_cleared(TIER_VEGGIES), "merge kept session B's clear");
        assert!(reloaded.is_unlocked(TIER_BREAD_GRAINS));

        // Future schema version must never be overwritten.
        let future_json = r#"{"version": 99, "cleared": ["fruits", "future_tier"]}"#;
        std::fs::write(&path, future_json).expect("write future doc");
        let mut future_session = PyramidProgress::with_path(&path);
        assert!(future_session.write_fenced);
        future_session.record_clear(TIER_FRUITS);
        assert_eq!(
            std::fs::read_to_string(&path).expect("read future doc"),
            future_json,
            "future schema document stayed untouched"
        );

        // Corrupt JSON warns and recovers on the next clear.
        std::fs::write(&path, "{broken json").expect("write corrupt");
        let mut recovered = PyramidProgress::with_path(&path);
        assert!(!recovered.is_cleared(TIER_FRUITS));
        recovered.record_clear(TIER_FRUITS);
        let after_recover = PyramidProgress::with_path(&path);
        assert!(after_recover.is_cleared(TIER_FRUITS));

        cleanup_slot(&path);
    }

    #[test]
    fn lock_contention_retries_and_flushes_without_another_clear() {
        let path = temp_slot("lock_retry");
        let mut progress = PyramidProgress::with_path(&path);

        save_store::with_slot_lock(&path, || -> io::Result<()> {
            progress.record_clear(TIER_FRUITS);
            assert!(progress.dirty, "contended save stays dirty for retry");
            assert!(!path.exists(), "contended save did not bypass the lock");
            Ok(())
        })
        .expect("hold outer slot lock");

        // Lock released: ticking past backoff flushes without clearing another tier.
        progress.tick_flush(0.2);
        assert!(!progress.dirty, "retry flushed the pending save");
        let reloaded = PyramidProgress::with_path(&path);
        assert!(reloaded.is_cleared(TIER_FRUITS));

        cleanup_slot(&path);
    }

    #[test]
    fn read_io_error_aborts_write_and_keeps_dirty_for_recovery() {
        let dir_slot = temp_slot("io_dir");
        // A directory at the save path causes `read_to_string` to fail with an I/O error
        // rather than NotFound, simulating a read failure.
        std::fs::create_dir_all(&dir_slot).expect("create blocking dir");
        let mut progress = PyramidProgress::with_path(&dir_slot);
        progress.record_clear(TIER_FRUITS);
        assert!(progress.dirty, "read I/O error aborts write and keeps dirty");
        assert!(dir_slot.is_dir(), "existing path was not clobbered");

        // Remove the directory obstacle and retry — pending clear now persists cleanly.
        std::fs::remove_dir_all(&dir_slot).expect("remove blocking dir");
        progress.tick_flush(0.2);
        assert!(!progress.dirty);
        let reloaded = PyramidProgress::with_path(&dir_slot);
        assert!(reloaded.is_cleared(TIER_FRUITS));

        cleanup_slot(&dir_slot);
    }
}
