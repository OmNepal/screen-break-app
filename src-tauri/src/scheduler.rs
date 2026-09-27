//! Decides when reminders are due.
//!
//! Pure logic: no windows, no OS calls and no real clock. The timer thread
//! calls `tick` about once a second with the current time and whether the
//! screen is locked, and gets back a reminder to show (if any). Because
//! time is passed in, the tests below can simulate hours in microseconds.

use crate::settings::Settings;

/// A gap between ticks longer than this means the computer was asleep.
pub const SLEEP_GAP_SECS: u64 = 30;
/// When meeting mode ends with a break overdue, wait this long before
/// showing it, so the break screen doesn't appear the instant a call ends.
pub const MEETING_END_GRACE_SECS: u64 = 120;

/// The settings the scheduler needs, in seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub blink_enabled: bool,
    pub blink_interval: u64,
    pub break_enabled: bool,
    pub break_interval: u64,
    pub snooze_allowed: bool,
    pub snooze: u64,
    pub reset_after_away: u64,
}

impl From<&Settings> for Config {
    fn from(s: &Settings) -> Self {
        Self {
            blink_enabled: s.blink.enabled,
            blink_interval: s.blink.effective_interval_secs(),
            break_enabled: s.break_.enabled,
            break_interval: s.break_.interval_minutes as u64 * 60,
            snooze_allowed: s.break_.snooze_allowed,
            snooze: s.break_.snooze_minutes as u64 * 60,
            reset_after_away: s.general.reset_after_away_minutes as u64 * 60,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reminder {
    Blink,
    Break { can_snooze: bool },
}

#[derive(Debug, Default)]
pub struct Scheduler {
    /// Screen-on seconds since the last blink reminder.
    pub blink_elapsed: u64,
    /// Screen-on seconds since the last break.
    pub break_elapsed: u64,
    last_tick: Option<u64>,
    /// When the current lock or sleep started, if we're "away" right now.
    away_since: Option<u64>,
    break_open: bool,
    snooze_used: bool,
    in_meeting: bool,
}

impl Scheduler {
    /// Rebuilds the scheduler from saved counters. If the app has been off
    /// for longer than the "away" threshold, that counts as a break.
    pub fn restore(cfg: &Config, blink_elapsed: u64, break_elapsed: u64, saved_at: u64, now: u64) -> Self {
        let mut s = Self { blink_elapsed, break_elapsed, ..Self::default() };
        if now.saturating_sub(saved_at) >= cfg.reset_after_away {
            s.reset_counters();
        }
        s
    }

    /// Advances the clock to `now` (unix seconds). Returns a reminder when one is due.
    pub fn tick(&mut self, cfg: &Config, now: u64, locked: bool, in_meeting: bool) -> Option<Reminder> {
        // Clock moved backwards (e.g. the user changed it)? Treat as no time passing.
        let gap = self.last_tick.map_or(0, |t| now.saturating_sub(t));
        self.last_tick = Some(now);

        let slept = gap > SLEEP_GAP_SECS;
        if slept && self.away_since.is_none() {
            self.away_since = Some(now - gap);
        }
        if locked {
            self.away_since.get_or_insert(now);
            return None;
        }
        // Back from being away: a long absence counts as a break, a short one just pauses.
        if let Some(since) = self.away_since.take() {
            if now - since >= cfg.reset_after_away {
                self.reset_counters();
            }
        }
        let counted = if slept { 0 } else { gap };

        // While the break screen is up, the clock stands still.
        if self.break_open {
            return None;
        }

        // Meeting just ended: make sure there's a short grace period before a break.
        if self.in_meeting && !in_meeting {
            let latest = cfg.break_interval.saturating_sub(MEETING_END_GRACE_SECS);
            self.break_elapsed = self.break_elapsed.min(latest);
        }
        self.in_meeting = in_meeting;

        self.blink_elapsed = if cfg.blink_enabled { self.blink_elapsed + counted } else { 0 };
        self.break_elapsed = if cfg.break_enabled { self.break_elapsed + counted } else { 0 };

        if in_meeting {
            // Missed blink reminders are simply skipped; a due break waits.
            if self.blink_elapsed >= cfg.blink_interval {
                self.blink_elapsed = 0;
            }
            self.break_elapsed = self.break_elapsed.min(cfg.break_interval);
            return None;
        }

        // A break covers the blink too, so it wins if both are due.
        if cfg.break_enabled && self.break_elapsed >= cfg.break_interval {
            self.blink_elapsed = 0;
            self.break_open = true;
            return Some(Reminder::Break { can_snooze: cfg.snooze_allowed && !self.snooze_used });
        }
        if cfg.blink_enabled && self.blink_elapsed >= cfg.blink_interval {
            self.blink_elapsed = 0;
            return Some(Reminder::Blink);
        }
        None
    }

    /// "Take a break now" from the tray. No snooze: you asked for it.
    pub fn start_break_now(&mut self) -> Option<Reminder> {
        if self.break_open {
            return None;
        }
        self.break_open = true;
        Some(Reminder::Break { can_snooze: false })
    }

    /// The user acknowledged the break screen.
    pub fn finish_break(&mut self) {
        self.break_open = false;
        self.snooze_used = false;
        self.reset_counters();
    }

    /// Pushes the break back by the snooze length. Only one snooze per break.
    pub fn snooze_break(&mut self, cfg: &Config) {
        self.break_open = false;
        self.snooze_used = true;
        self.break_elapsed = cfg.break_interval.saturating_sub(cfg.snooze);
    }

    pub fn is_break_open(&self) -> bool {
        self.break_open
    }

    /// Seconds of screen time left until the next break, if breaks are on.
    pub fn secs_until_break(&self, cfg: &Config) -> Option<u64> {
        cfg.break_enabled.then(|| cfg.break_interval.saturating_sub(self.break_elapsed))
    }

    fn reset_counters(&mut self) {
        self.blink_elapsed = 0;
        self.break_elapsed = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: u64 = 60;
    const START: u64 = 1_700_000_000;

    fn cfg() -> Config {
        Config {
            blink_enabled: true,
            blink_interval: 20 * MIN,
            break_enabled: true,
            break_interval: 50 * MIN,
            snooze_allowed: true,
            snooze: 5 * MIN,
            reset_after_away: 5 * MIN,
        }
    }

    /// Drives the scheduler second by second, like the real timer thread.
    struct Sim {
        s: Scheduler,
        cfg: Config,
        now: u64,
        locked: bool,
        meeting: bool,
    }

    impl Sim {
        fn new() -> Self {
            let mut sim = Sim { s: Scheduler::default(), cfg: cfg(), now: START, locked: false, meeting: false };
            sim.s.tick(&sim.cfg, sim.now, false, false);
            sim
        }

        /// Runs `secs` one-second ticks and returns every reminder with the
        /// number of seconds (since this call started) when it fired.
        fn run(&mut self, secs: u64) -> Vec<(u64, Reminder)> {
            let mut out = vec![];
            for i in 1..=secs {
                self.now += 1;
                if let Some(r) = self.s.tick(&self.cfg, self.now, self.locked, self.meeting) {
                    out.push((i, r));
                }
            }
            out
        }

        /// Jumps the clock forward in one step, like the computer sleeping.
        fn sleep(&mut self, secs: u64) -> Option<Reminder> {
            self.now += secs;
            self.s.tick(&self.cfg, self.now, self.locked, self.meeting)
        }
    }

    #[test]
    fn blink_reminders_repeat_on_interval() {
        let mut sim = Sim::new();
        let fired = sim.run(45 * MIN);
        assert_eq!(fired, vec![(20 * MIN, Reminder::Blink), (40 * MIN, Reminder::Blink)]);
    }

    #[test]
    fn break_fires_then_clock_freezes_until_dismissed() {
        let mut sim = Sim::new();
        let fired = sim.run(50 * MIN);
        assert_eq!(fired.last(), Some(&(50 * MIN, Reminder::Break { can_snooze: true })));

        // Nothing fires while the break screen is up, however long it stays.
        assert!(sim.run(30 * MIN).is_empty());

        sim.s.finish_break();
        assert_eq!(sim.s.break_elapsed, 0);
        assert_eq!(sim.run(20 * MIN), vec![(20 * MIN, Reminder::Blink)]);
    }

    #[test]
    fn break_wins_when_both_are_due() {
        let mut sim = Sim::new();
        sim.cfg.blink_interval = 25 * MIN; // 50 min: both due at once
        let fired = sim.run(50 * MIN);
        assert_eq!(fired, vec![(25 * MIN, Reminder::Blink), (50 * MIN, Reminder::Break { can_snooze: true })]);
    }

    #[test]
    fn short_lock_pauses_and_resumes() {
        let mut sim = Sim::new();
        sim.run(10 * MIN);
        sim.locked = true;
        sim.run(3 * MIN);
        sim.locked = false;
        // 10 min before the lock + 10 min after = blink at 20 min of screen time.
        assert_eq!(sim.run(10 * MIN), vec![(10 * MIN, Reminder::Blink)]);
    }

    #[test]
    fn long_lock_counts_as_a_break() {
        let mut sim = Sim::new();
        sim.run(40 * MIN);
        sim.locked = true;
        sim.run(6 * MIN);
        sim.locked = false;
        sim.run(1);
        // Counters restarted (the 1 is the second just ticked after unlocking).
        assert_eq!(sim.s.break_elapsed, 1);
        assert_eq!(sim.s.blink_elapsed, 1);
    }

    #[test]
    fn sleep_is_detected_from_a_clock_jump() {
        let mut sim = Sim::new();
        sim.run(40 * MIN);
        // Short sleep: the gap isn't counted, but the timers carry on.
        assert_eq!(sim.sleep(2 * MIN), None);
        assert_eq!(sim.s.break_elapsed, 40 * MIN);
        // Long sleep: counts as a break.
        assert_eq!(sim.sleep(2 * 60 * MIN), None);
        assert_eq!(sim.s.break_elapsed, 0);
    }

    #[test]
    fn sleeping_while_locked_counts_as_away() {
        let mut sim = Sim::new();
        sim.run(40 * MIN);
        sim.locked = true;
        sim.run(1);
        sim.sleep(8 * 60 * MIN);
        sim.locked = false;
        sim.run(1);
        assert_eq!(sim.s.break_elapsed, 1);
    }

    #[test]
    fn meeting_mode_suppresses_reminders_then_break_follows_after_grace() {
        let mut sim = Sim::new();
        sim.meeting = true;
        assert!(sim.run(60 * MIN).is_empty(), "nothing shows during a meeting");
        sim.meeting = false;
        assert_eq!(sim.run(5 * MIN), vec![(MEETING_END_GRACE_SECS, Reminder::Break { can_snooze: true })]);
    }

    #[test]
    fn meeting_ending_early_does_not_delay_break() {
        let mut sim = Sim::new();
        sim.meeting = true;
        sim.run(10 * MIN);
        sim.meeting = false;
        let fired = sim.run(40 * MIN);
        assert_eq!(fired.last(), Some(&(40 * MIN, Reminder::Break { can_snooze: true })));
    }

    #[test]
    fn only_one_snooze_per_break() {
        let mut sim = Sim::new();
        sim.cfg.blink_enabled = false;
        assert_eq!(sim.run(50 * MIN), vec![(50 * MIN, Reminder::Break { can_snooze: true })]);

        sim.s.snooze_break(&sim.cfg);
        assert_eq!(sim.run(5 * MIN), vec![(5 * MIN, Reminder::Break { can_snooze: false })]);

        // After a real break, snoozing is allowed again.
        sim.s.finish_break();
        assert_eq!(sim.run(50 * MIN), vec![(50 * MIN, Reminder::Break { can_snooze: true })]);
    }

    #[test]
    fn disabled_reminders_never_fire() {
        let mut sim = Sim::new();
        sim.cfg.blink_enabled = false;
        sim.cfg.break_enabled = false;
        assert!(sim.run(3 * 60 * MIN).is_empty());
        assert_eq!(sim.s.secs_until_break(&sim.cfg), None);
    }

    #[test]
    fn manual_break_has_no_snooze_and_cannot_stack() {
        let mut sim = Sim::new();
        assert_eq!(sim.s.start_break_now(), Some(Reminder::Break { can_snooze: false }));
        assert_eq!(sim.s.start_break_now(), None);
        assert!(sim.s.is_break_open());
    }

    #[test]
    fn restore_keeps_progress_after_a_quick_restart() {
        let c = cfg();
        let s = Scheduler::restore(&c, 5 * MIN, 30 * MIN, START, START + 30);
        assert_eq!((s.blink_elapsed, s.break_elapsed), (5 * MIN, 30 * MIN));
        let s = Scheduler::restore(&c, 5 * MIN, 30 * MIN, START, START + 60 * MIN);
        assert_eq!((s.blink_elapsed, s.break_elapsed), (0, 0));
    }
}
