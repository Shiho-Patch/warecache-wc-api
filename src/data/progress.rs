use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};


#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InitPhase {
    Idle = 0,
    PartTypes = 1,
    Parts = 2,
    Boms = 3,
    Projects = 4,
    ProductionSources = 5,
    ProductionOrders = 6,
    ProducedProjects = 7,
    Distributors = 8,
    Done = 9,
}

impl TryFrom<u8> for InitPhase {
    type Error = ();
    fn try_from(v: u8) -> Result<Self, ()> {
        match v {
            0 => Ok(InitPhase::Idle),
            1 => Ok(InitPhase::PartTypes),
            2 => Ok(InitPhase::Parts),
            3 => Ok(InitPhase::Boms),
            4 => Ok(InitPhase::Projects),
            5 => Ok(InitPhase::ProductionSources),
            6 => Ok(InitPhase::ProductionOrders),
            7 => Ok(InitPhase::ProducedProjects),
            8 => Ok(InitPhase::Distributors),
            9 => Ok(InitPhase::Done),
            _ => Err(()),
        }
    }
}

/// Total number of init phases (excluding Idle and Done).
pub const INIT_PHASE_COUNT: u32 = 8;


/// Lock-free progress tracking for cache initialization.
///
/// Lives outside the DataCache RwLock so any thread can read
/// progress while init holds the write lock.
pub struct CacheProgress {
    /// Current phase (InitPhase discriminant).
    pub phase: AtomicU8,
    /// Current item index within the active phase (0-based).
    pub phase_current: AtomicU32,
    /// Total items in the active phase.
    pub phase_total: AtomicU32,
    /// Total items across all phases.
    pub total_items: AtomicU32,
    /// Items completed across all phases.
    pub completed_items: AtomicU32,
}

impl CacheProgress {
    pub fn new() -> Self {
        Self {
            phase: AtomicU8::new(InitPhase::Idle as u8),
            phase_current: AtomicU32::new(0),
            phase_total: AtomicU32::new(0),
            total_items: AtomicU32::new(0),
            completed_items: AtomicU32::new(0),
        }
    }

    /// Reset all counters to idle state.
    pub fn reset(&self) {
        self.phase.store(InitPhase::Idle as u8, Ordering::SeqCst);
        self.phase_current.store(0, Ordering::SeqCst);
        self.phase_total.store(0, Ordering::SeqCst);
        self.total_items.store(0, Ordering::SeqCst);
        self.completed_items.store(0, Ordering::SeqCst);
    }

    /// Begin a new phase with a known item count.
    pub fn begin_phase(&self, phase: InitPhase, count: u32) {
        self.phase.store(phase as u8, Ordering::SeqCst);
        self.phase_current.store(0, Ordering::SeqCst);
        self.phase_total.store(count, Ordering::SeqCst);
    }

    /// Advance the current item within the active phase.
    pub fn advance(&self) {
        self.phase_current.fetch_add(1, Ordering::SeqCst);
        self.completed_items.fetch_add(1, Ordering::SeqCst);
    }

    /// Mark a single-item phase as complete (begin + immediate advance).
    pub fn complete_phase(&self, phase: InitPhase) {
        self.begin_phase(phase, 1);
        self.advance();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_defaults_to_idle_zeros() {
        let p = CacheProgress::new();
        assert_eq!(p.phase.load(Ordering::SeqCst), InitPhase::Idle as u8);
        assert_eq!(p.phase_current.load(Ordering::SeqCst), 0);
        assert_eq!(p.phase_total.load(Ordering::SeqCst), 0);
        assert_eq!(p.total_items.load(Ordering::SeqCst), 0);
        assert_eq!(p.completed_items.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn begin_phase_sets_phase_and_total() {
        let p = CacheProgress::new();
        p.begin_phase(InitPhase::Parts, 42);

        assert_eq!(p.phase.load(Ordering::SeqCst), InitPhase::Parts as u8);
        assert_eq!(p.phase_current.load(Ordering::SeqCst), 0);
        assert_eq!(p.phase_total.load(Ordering::SeqCst), 42);
    }

    #[test]
    fn begin_phase_resets_current() {
        let p = CacheProgress::new();
        p.begin_phase(InitPhase::Parts, 10);
        p.advance();
        p.advance();
        assert_eq!(p.phase_current.load(Ordering::SeqCst), 2);

        p.begin_phase(InitPhase::Boms, 5);
        assert_eq!(p.phase_current.load(Ordering::SeqCst), 0);
        assert_eq!(p.phase_total.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn advance_increments_current_and_completed() {
        let p = CacheProgress::new();
        p.total_items.store(10, Ordering::SeqCst);
        p.begin_phase(InitPhase::Parts, 10);

        p.advance();
        assert_eq!(p.phase_current.load(Ordering::SeqCst), 1);
        assert_eq!(p.completed_items.load(Ordering::SeqCst), 1);

        p.advance();
        p.advance();
        assert_eq!(p.phase_current.load(Ordering::SeqCst), 3);
        assert_eq!(p.completed_items.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn complete_phase_single_item() {
        let p = CacheProgress::new();
        p.complete_phase(InitPhase::Boms);

        assert_eq!(p.phase.load(Ordering::SeqCst), InitPhase::Boms as u8);
        assert_eq!(p.phase_current.load(Ordering::SeqCst), 1);
        assert_eq!(p.phase_total.load(Ordering::SeqCst), 1);
        assert_eq!(p.completed_items.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn reset_clears_everything() {
        let p = CacheProgress::new();
        p.total_items.store(20, Ordering::SeqCst);
        p.begin_phase(InitPhase::Distributors, 5);
        p.advance();
        p.advance();

        p.reset();

        assert_eq!(p.phase.load(Ordering::SeqCst), InitPhase::Idle as u8);
        assert_eq!(p.phase_current.load(Ordering::SeqCst), 0);
        assert_eq!(p.phase_total.load(Ordering::SeqCst), 0);
        assert_eq!(p.total_items.load(Ordering::SeqCst), 0);
        assert_eq!(p.completed_items.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn multi_phase_workflow() {
        let p = CacheProgress::new();
        p.total_items.store(7, Ordering::SeqCst);

        // Phase 1: PartTypes (1 item)
        p.begin_phase(InitPhase::PartTypes, 1);
        p.advance();
        assert_eq!(p.completed_items.load(Ordering::SeqCst), 1);

        // Phase 2: Parts (3 items)
        p.begin_phase(InitPhase::Parts, 3);
        for _ in 0..3 { p.advance(); }
        assert_eq!(p.phase_current.load(Ordering::SeqCst), 3);
        assert_eq!(p.completed_items.load(Ordering::SeqCst), 4);

        // Remaining phases via complete_phase
        p.complete_phase(InitPhase::Boms);
        p.complete_phase(InitPhase::Projects);
        p.complete_phase(InitPhase::Done);
        assert_eq!(p.completed_items.load(Ordering::SeqCst), 7);
    }

    #[test]
    fn init_phase_try_from_valid() {
        let cases = [
            (0u8, InitPhase::Idle),
            (1, InitPhase::PartTypes),
            (2, InitPhase::Parts),
            (3, InitPhase::Boms),
            (4, InitPhase::Projects),
            (5, InitPhase::ProductionSources),
            (6, InitPhase::ProductionOrders),
            (7, InitPhase::ProducedProjects),
            (8, InitPhase::Distributors),
            (9, InitPhase::Done),
        ];
        for (val, expected) in cases {
            assert_eq!(InitPhase::try_from(val), Ok(expected), "failed for {val}");
        }
    }

    #[test]
    fn init_phase_try_from_invalid() {
        assert!(InitPhase::try_from(10).is_err());
        assert!(InitPhase::try_from(255).is_err());
    }

    #[test]
    fn init_phase_count_matches_enum() {
        // 8 real phases: PartTypes through Distributors (excluding Idle and Done)
        assert_eq!(INIT_PHASE_COUNT, 8);
    }
}
