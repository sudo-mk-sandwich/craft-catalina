//! The state of a build and of its result, driven by the "@@" lines of install.sh.
//! No window code in here, so it can be tested without a screen.

use crate::backend::{parse_marker, PidHandle};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const LOG_LIMIT: usize = 20_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

pub struct BuildState {
    pub app: String,
    /// The version being built, as install.sh reports it ("" until then).
    pub version: String,
    pub steps: Vec<String>,
    pub log: VecDeque<String>,
    pub error: Option<String>,
    pub kind: Option<String>,
    pub log_path: Option<String>,
    pub done_path: Option<String>,
    pub status: Status,
    pub cancel_requested: bool,
    pub started: Instant,
    pub ended: Option<Instant>,
    pub pid: Option<PidHandle>,
    /// Cargo's progress: finished parts and total parts (the total can still grow a little).
    pub progress: Option<(u32, u32)>,
    /// install.sh has reached the compile step (cargo fetches dependencies, then compiles).
    pub compiling_phase: bool,
    /// Progress of the current download (git clone, cargo fetching git repositories) in percent.
    pub fetch: Option<u32>,
    /// How many separate downloads cargo has finished so far (it fetches and checks out each repository).
    pub fetch_rounds: u32,
    /// The preparation share shown so far (see prep_fraction).
    pub prep_shown: f32,
    /// The build is frozen (paused). The time of the pause does not count.
    pub paused: bool,
    pause_started: Option<Instant>,
    paused_total: Duration,
}

/// Steps install.sh normally has before the compile step (tools, Rust, clone, patches, ...).
const PREP_STEPS: f32 = 11.0;

impl BuildState {
    pub fn new(app: &str) -> Self {
        BuildState {
            app: app.to_string(),
            version: String::new(),
            steps: Vec::new(),
            log: VecDeque::new(),
            error: None,
            kind: None,
            log_path: None,
            done_path: None,
            status: Status::Running,
            cancel_requested: false,
            started: Instant::now(),
            ended: None,
            pid: None,
            progress: None,
            compiling_phase: false,
            fetch: None,
            fetch_rounds: 0,
            prep_shown: 0.0,
            paused: false,
            pause_started: None,
            paused_total: Duration::ZERO,
        }
    }

    /// The share of finished parts in percent (0 to 100), when cargo reported a progress.
    pub fn percent(&self) -> Option<u32> {
        let (n, total) = self.progress?;
        if total == 0 {
            return None;
        }
        Some((u64::from(n.min(total)) * 100 / u64::from(total)) as u32)
    }

    /// How far the preparation is (0.0 to 1.0): the steps before compiling are the first half, cargo
    /// fetching its dependencies the second half. The second half has no known end (cargo does not say
    /// how many repositories there are), so it fills by halves: the first download half of it, the
    /// next half of the rest, and so on. Once compiling starts, the preparation is finished.
    fn prep_raw(&self) -> f32 {
        if self.progress.is_some() {
            1.0
        } else if self.compiling_phase {
            let x = self.fetch_rounds as f32 + self.fetch.unwrap_or(0) as f32 / 100.0;
            0.5 + 0.5 * (1.0 - 0.5f32.powf(x))
        } else {
            let done = self.steps.len().saturating_sub(1) as f32;
            let sub = self.fetch.unwrap_or(0).min(100) as f32 / 100.0;
            // Craftalina's own step of fetching the newest build script comes on top.
            let own = self.steps.first().is_some_and(|s| s == crate::steps::FETCHING_SCRIPT || s == crate::steps::FETCH_FAILED);
            let total = PREP_STEPS + if own { 1.0 } else { 0.0 };
            ((done + sub) / total).min(1.0) * 0.5
        }
    }

    /// The preparation share shown (0.0 to 1.0); it never goes back.
    pub fn prep_fraction(&self) -> f32 {
        self.prep_shown
    }

    pub fn apply_line(&mut self, line: &str) {
        self.apply_marker_line(line);
        let v = self.prep_raw();
        if v > self.prep_shown {
            self.prep_shown = v;
        }
    }

    fn apply_marker_line(&mut self, line: &str) {
        match parse_marker(line) {
            Some(("STEP", rest)) => {
                // A new step of install.sh: the compile progress belongs to the step before.
                self.progress = None;
                self.fetch = None;
                self.steps.push(rest.to_string())
            }
            Some(("PHASE", "build")) => {
                self.compiling_phase = true;
                self.fetch = None;
            }
            Some(("FETCH", rest)) => {
                if let Ok(p) = rest.trim().parse::<u32>() {
                    // A value far below the last one is the next download of cargo.
                    if self.compiling_phase && self.fetch.is_some_and(|prev| p + 20 < prev) {
                        self.fetch_rounds += 1;
                    }
                    self.fetch = Some(p.min(100));
                }
            }
            Some(("PROGRESS", rest)) => {
                let mut it = rest.split_whitespace().map(|x| x.parse::<u32>());
                if let (Some(Ok(n)), Some(Ok(total))) = (it.next(), it.next()) {
                    self.progress = Some((n, total));
                }
            }
            Some(("ERROR", rest)) => self.error = Some(rest.to_string()),
            Some(("VERSION", rest)) => self.version = rest.trim().to_string(),
            Some(("KIND", rest)) => self.kind = Some(rest.to_string()),
            Some(("LOG", rest)) => self.log_path = Some(rest.to_string()),
            Some(("DONE", rest)) => self.done_path = Some(rest.to_string()),
            Some(("WARN", _)) => {} // the same text is in the log already
            Some(_) => {}
            None => {
                if self.log.len() >= LOG_LIMIT {
                    self.log.pop_front();
                }
                self.log.push_back(line.to_string());
            }
        }
    }

    pub fn finish(&mut self) {
        self.ended = Some(Instant::now());
        self.status = if self.done_path.is_some() {
            Status::Succeeded
        } else if self.cancel_requested {
            Status::Cancelled
        } else {
            Status::Failed
        };
    }

    /// The time the build has run, without the time it was paused.
    pub fn elapsed(&self) -> Duration {
        let now = self.ended.or(self.pause_started).unwrap_or_else(Instant::now);
        now.duration_since(self.started).saturating_sub(self.paused_total)
    }

    /// Pausing is offered while compiling (not while cloning or downloading: connections would time out).
    pub fn can_pause(&self) -> bool {
        self.status == Status::Running && !self.paused && self.progress.is_some()
    }

    pub fn pause(&mut self) {
        if self.can_pause() {
            self.paused = true;
            self.pause_started = Some(Instant::now());
        }
    }

    pub fn resume(&mut self) {
        if self.paused {
            if let Some(t) = self.pause_started.take() {
                self.paused_total += t.elapsed();
            }
            self.paused = false;
        }
    }

    pub fn last_log_line(&self) -> &str {
        self.log.iter().rev().find(|l| !l.trim().is_empty()).map(|s| s.trim()).unwrap_or("")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Busy {
    Copying,
    Cleaning,
}

#[derive(Default)]
pub struct ResultState {
    pub app: String,
    pub app_path: String,
    pub version: String,
    pub installed_path: Option<String>,
    pub installed_version: String,
    pub size_kb: u64,
    pub busy: Option<Busy>,
    pub copied_to: Option<String>,
    pub cleaned_kb: Option<u64>,
    pub kept: bool,
    pub error: Option<String>,
    /// How long the build took, from the click on "Build".
    pub took: Duration,
}

impl ResultState {
    pub fn new(app: &str, app_path: &str) -> Self {
        ResultState { app: app.to_string(), app_path: app_path.to_string(), ..Default::default() }
    }

    pub fn apply_line(&mut self, line: &str) {
        match parse_marker(line) {
            Some(("APP_PATH", rest)) => self.app_path = rest.to_string(),
            // An empty answer keeps the version the build reported.
            Some(("BUILT_VERSION", rest)) if !rest.trim().is_empty() => self.version = rest.to_string(),
            Some(("INSTALLED", rest)) => {
                self.installed_path = rest.strip_prefix("yes ").map(|p| p.to_string());
            }
            Some(("INSTALLED_VERSION", rest)) => self.installed_version = rest.to_string(),
            Some(("SIZE_KB", rest)) => self.size_kb = rest.parse().unwrap_or(0),
            Some(("COPIED", rest)) => {
                self.copied_to = Some(rest.to_string());
                self.installed_path = Some(rest.to_string());
                self.error = None;
            }
            Some(("CLEANED", rest)) => self.cleaned_kb = Some(rest.parse().unwrap_or(0)),
            Some(("ERROR", rest)) => self.error = Some(rest.to_string()),
            _ => {}
        }
    }
}

pub fn format_duration(d: Duration) -> String {
    let s = d.as_secs();
    let (h, m, sec) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m:02}:{sec:02}")
    }
}

/// "24 min 10 s" / "1 h 02 min 03 s" for the time a build took.
pub fn format_took(d: Duration) -> String {
    let s = d.as_secs();
    let (h, m, sec) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{h} h {m:02} min {sec:02} s")
    } else if m > 0 {
        format!("{m} min {sec:02} s")
    } else {
        format!("{sec} s")
    }
}

/// Sizes in KB (as `du -sk` reports them) as "812 MB" / "3.4 GB"; `comma` for German and Spanish.
pub fn format_size(kb: u64, comma: bool) -> String {
    let out = if kb >= 1_048_576 {
        format!("{:.1} GB", kb as f64 / 1_048_576.0)
    } else {
        format!("{} MB", kb / 1024)
    };
    if comma {
        out.replace('.', ",")
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn took_format() {
        assert_eq!(format_took(Duration::from_secs(7)), "7 s");
        assert_eq!(format_took(Duration::from_secs(1450)), "24 min 10 s");
        assert_eq!(format_took(Duration::from_secs(3723)), "1 h 02 min 03 s");
    }

    #[test]
    fn build_success_sequence() {
        let mut b = BuildState::new("wordcraft");
        for l in ["@@STEP App: wordcraft", "Compiling foo v1.0", "@@STEP Building", "   Compiling bar", "@@STEP Done", "@@DONE /x/WordCraft.app"] {
            b.apply_line(l);
        }
        b.finish();
        assert_eq!(b.status, Status::Succeeded);
        assert_eq!(b.steps, vec!["App: wordcraft", "Building", "Done"]);
        assert_eq!(b.last_log_line(), "Compiling bar");
        assert_eq!(b.done_path.as_deref(), Some("/x/WordCraft.app"));
    }

    #[test]
    fn pausing_only_while_compiling_and_the_time_stands_still() {
        let mut b = BuildState::new("x");
        b.apply_line("@@STEP Cloning");
        b.pause();
        assert!(!b.paused, "no pause before compiling");
        b.apply_line("@@PROGRESS 5 100");
        assert!(b.can_pause());
        b.pause();
        assert!(b.paused && !b.can_pause());
        let t1 = b.elapsed();
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!(b.elapsed(), t1, "the time of a paused build does not run");
        let resumed = Instant::now();
        b.resume();
        assert!(!b.paused);
        std::thread::sleep(Duration::from_millis(30));
        let t2 = b.elapsed();
        // Only the time since the resume counts, not the 60 ms of the pause (independent of how
        // slow the machine is).
        assert!(t2 > t1 && t2 - t1 <= resumed.elapsed(), "{t1:?} {t2:?}");
    }

    #[test]
    fn progress_lines() {
        let mut b = BuildState::new("x");
        assert_eq!(b.percent(), None);
        b.apply_line("@@STEP Building");
        b.apply_line("@@PROGRESS 241 463");
        assert_eq!(b.progress, Some((241, 463)));
        assert_eq!(b.percent(), Some(52));
        // The total may grow, and the share is never above 100.
        b.apply_line("@@PROGRESS 470 463");
        assert_eq!(b.percent(), Some(100));
        b.apply_line("@@PROGRESS x y");
        assert_eq!(b.progress, Some((470, 463)));
        // The progress is not shown for the next step of install.sh, and is not part of the log.
        assert!(b.log.is_empty());
        b.apply_line("@@STEP Copying");
        assert_eq!(b.progress, None);
    }

    #[test]
    fn preparation_progress() {
        let mut b = BuildState::new("x");
        assert_eq!(b.prep_fraction(), 0.0);
        // Steps before compiling: ten steps are half of the bar, a download inside a step counts a bit.
        for i in 0..10 {
            b.apply_line(&format!("@@STEP step {i}"));
        }
        b.apply_line("@@FETCH 50");
        let in_steps = b.prep_fraction();
        assert!(in_steps > 0.4 && in_steps <= 0.5, "{in_steps}");
        b.apply_line("@@STEP Building");
        b.apply_line("@@PHASE build");
        assert!((b.prep_fraction() - 0.5).abs() < 1e-6);
        // Cargo fetches two repositories: fetch, checkout, fetch, checkout.
        b.apply_line("@@FETCH 60");
        let a = b.prep_fraction();
        b.apply_line("@@FETCH 99");
        b.apply_line("@@FETCH 10"); // the next download
        assert_eq!(b.fetch_rounds, 1);
        let c = b.prep_fraction();
        assert!(a > 0.5 && c > a && c < 1.0, "{a} {c}");
        // It never goes back, and compiling finishes it.
        b.apply_line("@@FETCH 0");
        assert!(b.prep_fraction() >= c);
        b.apply_line("@@PROGRESS 1 100");
        assert_eq!(b.prep_fraction(), 1.0);
        // None of this is part of the log.
        assert!(b.log.is_empty());
    }

    #[test]
    fn build_failure_and_cancel() {
        let mut b = BuildState::new("x");
        b.apply_line("@@LOG /tmp/l.log");
        b.apply_line("@@KIND undefined-symbols");
        b.apply_line("@@ERROR The build stopped");
        b.finish();
        assert_eq!(b.status, Status::Failed);
        assert_eq!(b.kind.as_deref(), Some("undefined-symbols"));
        let mut c = BuildState::new("x");
        c.cancel_requested = true;
        c.finish();
        assert_eq!(c.status, Status::Cancelled);
    }

    #[test]
    fn result_lines() {
        let mut r = ResultState::new("photocraft", "");
        for l in ["@@SIZE_KB 2097152", "@@APP_PATH /b/PhotoCraft.app", "@@BUILT_VERSION 0.23.1", "@@INSTALLED yes /Applications/PhotoCraft.app", "@@INSTALLED_VERSION 0.22.0"] {
            r.apply_line(l);
        }
        assert_eq!(r.version, "0.23.1");
        assert_eq!(r.installed_path.as_deref(), Some("/Applications/PhotoCraft.app"));
        r.apply_line("@@COPIED /Applications/PhotoCraft.app");
        assert!(r.copied_to.is_some());
        r.apply_line("@@CLEANED 2097152");
        assert_eq!(r.cleaned_kb, Some(2097152));
    }

    #[test]
    fn formats() {
        assert_eq!(format_duration(Duration::from_secs(75)), "01:15");
        assert_eq!(format_duration(Duration::from_secs(3 * 3600 + 5)), "3:00:05");
        assert_eq!(format_size(2_621_440, false), "2.5 GB");
        assert_eq!(format_size(2_621_440, true), "2,5 GB");
        assert_eq!(format_size(512_000, false), "500 MB");
    }
}
