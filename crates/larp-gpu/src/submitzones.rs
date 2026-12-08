//! The submit path's zones in the profiler (builds that are its client,
//! `larp_tracy::ON`; nothing otherwise): the title's queue calls and
//! present, the frame event wait, the layer's places around a submission
//! ([`enter`]), the stages of a submission one after another inside it
//! ([`submission`], [`to`]), and the waits and host calls inside those
//! ([`within`], [`host`]).
//!
//! With `LARP_SUBMIT_PROFILE=1`, lightweight per-stage microsecond totals are
//! accumulated and logged alongside the 5-second FPS line in release builds.

use std::cell::RefCell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use larp_tracy::Zone;

/// A place or stage that has a zone.
#[derive(Clone, Copy)]
#[repr(usize)]
pub(crate) enum Place {
    Lock = 0,
    Plan = 1,
    Blocked = 2,
    Sweep = 3,
    Begin = 4,
    AskOnce = 5,
    Steps = 6,
    Preludes = 7,
    Flush = 8,
    Snapshots = 9,
    PiecesSend = 10,
    TextureSend = 11,
    SmallSend = 12,
    CardBefore = 13,
    Execute = 14,
    After = 15,
    Sync = 16,
    Queue = 17,
    Join = 18,
    Most = 19,
    Land = 20,
    Release = 21,
    Present = 22,
    Signal = 23,
    Wait = 24,
    FrameWait = 25,
    SmallTake = 26,
    SmallCopyQ = 27,
    SmallReadback = 28,
    SparseSend = 29,
    LandState = 30,
    LandUploads = 31,
    LandHostClear = 32,
    LandAllocReset = 33,
    CopyRuns = 34,
    CopyListOpen = 35,
    CopyEmit = 36,
    CopyExec = 37,
    BeginSlotFree = 38,
    BeginObjectSend = 39,
    PreludeCardFills = 40,
    PreludeCopyback = 41,
}

const NUM_PLACES: usize = 42;
const NAMES: [&str; NUM_PLACES] = [
    "Lock", "Plan", "Blocked", "Sweep", "Begin", "AskOnce", "Steps", "Preludes",
    "Flush", "Snapshots", "PiecesSend", "TextureSend", "SmallSend", "CardBefore",
    "Execute", "After", "Sync", "Queue", "Join", "Most", "Land", "Release",
    "Present", "Signal", "Wait", "FrameWait",
    "SmallTake", "SmallCopyQ", "SmallReadback", "SparseSend",
    "LandState", "LandUploads", "LandHostClear", "LandAllocReset",
    "CopyRuns", "CopyListOpen", "CopyEmit", "CopyExec",
    "BeginSlotFree", "BeginObjectSend", "PreludeCardFills", "PreludeCopyback",
];

static PROFILE_US: [AtomicU64; NUM_PLACES] = [const { AtomicU64::new(0) }; NUM_PLACES];

#[inline]
pub(crate) fn profile_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("LARP_SUBMIT_PROFILE")
            .is_some_and(|v| v != "0" && !v.eq_ignore_ascii_case("off"))
    })
}

/// Logs per-frame ms for every non-trivial submit stage when `LARP_SUBMIT_PROFILE=1`.
pub(crate) fn report(frames: f64) {
    if !profile_on() || frames <= 0.0 {
        return;
    }
    let mut parts = Vec::new();
    for (i, name) in NAMES.iter().enumerate() {
        let us = PROFILE_US[i].swap(0, Ordering::Relaxed);
        let ms = (us as f64) / 1000.0 / frames;
        if ms >= 0.05 {
            parts.push(format!("{name}={ms:.2}"));
        }
    }
    if !parts.is_empty() {
        tracing::info!("submit profile (ms/frame): {}", parts.join(" "));
    }
}

/// A wait or host call, a zone until it goes.
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Landings,
    Lock,
    Host,
}

thread_local! {
    static STAGE: RefCell<Option<Zone>> = const { RefCell::new(None) };
    static PROF_STAGE: RefCell<Option<(usize, Instant)>> = const { RefCell::new(None) };
}

#[inline]
fn prof_finish(prev: Option<(usize, Instant)>) {
    if let Some((idx, start)) = prev {
        PROFILE_US[idx].fetch_add(start.elapsed().as_micros() as u64, Ordering::Relaxed);
    }
}

fn of(place: Place) -> Zone {
    use larp_tracy::location as at;
    if !larp_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match place {
        Place::Lock => at!("submit: the submission lock"),
        Place::Plan => at!("submit: plan_card_order"),
        Place::Blocked => at!("submit: late_blocked"),
        Place::Sweep => at!("submit: sweep"),
        Place::Begin => at!("submit: make_waiting"),
        Place::AskOnce => at!("submit: the write-watch asking"),
        Place::Steps => at!("submit: steps (copies, refreshes, fills)"),
        Place::Preludes => at!("submit: preludes"),
        Place::Flush => at!("submit: flushes"),
        Place::Snapshots => at!("submit: snapshots"),
        Place::PiecesSend => at!("submit: pieces_send"),
        Place::TextureSend => at!("submit: texture_send"),
        Place::SmallSend => at!("submit: small_send"),
        Place::CardBefore => at!("submit: card_before"),
        Place::Execute => at!("submit: execute and signal"),
        Place::After => at!("submit: after the send"),
        Place::Sync => at!("submit: waited-for submission"),
        Place::Queue => at!("the title's ExecuteCommandLists"),
        Place::Join => at!("execute_late: join the line"),
        Place::Most => at!("execute_late: the wait under 256 lists"),
        Place::Land => at!("land: lists reset"),
        Place::Release => at!("release_held"),
        Place::Present => at!("the title's present"),
        Place::Signal => at!("the title's queue Signal"),
        Place::Wait => at!("the title's queue Wait"),
        Place::FrameWait => at!("frame event wait"),
        Place::SmallTake => at!("small_send: take"),
        Place::SmallCopyQ => at!("small_send: copy queue"),
        Place::SmallReadback => at!("small_send: readback graphics"),
        Place::SparseSend => at!("small_send: sparse tiles"),
        Place::LandState => at!("land: state clear"),
        Place::LandUploads => at!("land: drop uploads"),
        Place::LandHostClear => at!("land: host clear"),
        Place::LandAllocReset => at!("land: allocator reset"),
        Place::CopyRuns => at!("copy_send: copy_runs"),
        Place::CopyListOpen => at!("copy_send: copy_list open"),
        Place::CopyEmit => at!("copy_send: emit & close"),
        Place::CopyExec => at!("copy_send: ExecuteCommandLists"),
        Place::BeginSlotFree => at!("begin: slotfree::send"),
        Place::BeginObjectSend => at!("begin: object_send"),
        Place::PreludeCardFills => at!("preludes: card_fills"),
        Place::PreludeCopyback => at!("preludes: copyback::behind"),
    })
}

/// Lightweight sub-stage timer active only when `LARP_SUBMIT_PROFILE=1`.
/// Does not touch Tracy or outer stage stacks.
#[must_use]
pub(crate) struct SubTimer(Option<(usize, Instant)>);

#[inline]
pub(crate) fn sub(place: Place) -> SubTimer {
    if profile_on() {
        SubTimer(Some((place as usize, Instant::now())))
    } else {
        SubTimer(None)
    }
}

impl Drop for SubTimer {
    fn drop(&mut self) {
        prof_finish(self.0.take());
    }
}

/// A place's zone and the stage it interrupts, until the guard goes.
#[must_use]
pub(crate) struct Opened {
    zone: Option<Zone>,
    outer: Option<Zone>,
    prof_place: Option<(usize, Instant)>,
    prof_outer: Option<(usize, Instant)>,
}

/// In `place` until the guard goes.
pub(crate) fn enter(place: Place) -> Opened {
    let prof_place = if profile_on() {
        Some((place as usize, Instant::now()))
    } else {
        None
    };
    let prof_outer = if prof_place.is_some() {
        PROF_STAGE.with(|s| s.take())
    } else {
        None
    };
    if !larp_tracy::ON {
        return Opened { zone: None, outer: None, prof_place, prof_outer };
    }
    let zone = of(place);
    let outer = STAGE.with(|s| s.take());
    Opened { zone: Some(zone), outer, prof_place, prof_outer }
}

/// `Host::submit` until the guard goes: its first stage is the lock.
pub(crate) fn submission() -> Opened {
    let prof_outer = if profile_on() {
        PROF_STAGE.with(|s| s.replace(Some((Place::Lock as usize, Instant::now()))))
    } else {
        None
    };
    if !larp_tracy::ON {
        return Opened { zone: None, outer: None, prof_place: None, prof_outer };
    }
    let zone = larp_tracy::zone!("submission");
    let outer = STAGE.with(|s| s.replace(Some(of(Place::Lock))));
    Opened { zone: Some(zone), outer, prof_place: None, prof_outer }
}

impl Drop for Opened {
    fn drop(&mut self) {
        if profile_on() {
            let cur = PROF_STAGE.with(|s| s.take());
            prof_finish(cur);
            prof_finish(self.prof_place.take());
            let outer = self.prof_outer.take();
            PROF_STAGE.with(|s| *s.borrow_mut() = outer);
        }
        if !larp_tracy::ON {
            return;
        }
        drop(STAGE.with(|s| s.take()));
        drop(self.zone.take());
        let outer = self.outer.take();
        STAGE.with(|s| *s.borrow_mut() = outer);
    }
}

/// The next stage of a submission (or the next part of a place).
pub(crate) fn to(place: Place) {
    if profile_on() {
        let prev = PROF_STAGE.with(|s| s.replace(Some((place as usize, Instant::now()))));
        prof_finish(prev);
    }
    if !larp_tracy::ON {
        return;
    }
    drop(STAGE.with(|s| s.take()));
    let next = of(place);
    STAGE.with(|s| *s.borrow_mut() = Some(next));
}

/// A wait or host call, a zone until it goes.
pub(crate) fn within(kind: Kind) -> Zone {
    use larp_tracy::location as at;
    if !larp_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match kind {
        Kind::Landings => at!("wait: landings or the card"),
        Kind::Lock => at!("wait: the submission lock"),
        Kind::Host => at!("host call"),
    })
}

/// `f`, a host call of the layer's own ([`Kind::Host`]).
pub(crate) fn host<R>(f: impl FnOnce() -> R) -> R {
    let _host = within(Kind::Host);
    f()
}