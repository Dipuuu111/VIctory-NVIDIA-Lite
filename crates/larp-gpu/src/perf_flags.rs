//! Environment-variable feature flags for GPU CPU-overhead optimizations.
//! Every optimization defaults to ON; set `<FLAG>=0` or `<FLAG>=off` to
//! disable it for A/B testing without rebuilding.

use std::sync::OnceLock;

#[inline]
pub(crate) fn env_bool(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = std::env::var_os(var)
            .is_none_or(|v| v != "0" && !v.eq_ignore_ascii_case("off"));
        tracing::info!(on, "perf: {label} ({var})");
        on
    })
}

/// Opt-in flag (defaults to OFF; enable with `<VAR>=1` or `<VAR>=on`).
#[inline]
pub(crate) fn env_bool_opt_in(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = std::env::var_os(var)
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true"));
        tracing::info!(on, "perf: {label} ({var})");
        on
    })
}

#[inline]
pub(crate) fn fast_heap_tables() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_FAST_HEAP_TABLES", "fast heap table cache")
}

#[inline]
pub(crate) fn opt_copy_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_COPY_BATCH", "copy-upload batching & coalescing")
}

#[inline]
pub(crate) fn opt_view_mirror() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_VIEW_MIRROR", "descriptor view mirror fast path")
}

#[inline]
pub(crate) fn opt_list_reuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_LIST_REUSE", "command-list reset/recycle fast path")
}

#[inline]
pub(crate) fn opt_release_held() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_RELEASE_HELD",
        "non-blocking release_held + bounded COM reaper",
    )
}

#[inline]
pub(crate) fn opt_coalesce_held() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_COALESCE_HELD",
        "coalesce consecutive ready held runs in drain_held",
    )
}

#[inline]
pub(crate) fn opt_fed_gpu_upload() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool_opt_in(
        &ON,
        "LARP_OPT_FED_GPU_UPLOAD",
        "direct CPU-to-VRAM GPU_UPLOAD heap for fed graphics heap",
    )
}

#[inline]
pub(crate) fn opt_bufobj_gpu_upload() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool_opt_in(
        &ON,
        "LARP_OPT_BUFOBJ_GPU_UPLOAD",
        "direct CPU-to-VRAM GPU_UPLOAD heap for uploaded buffer objects",
    )
}

#[inline]
pub(crate) fn opt_taken_gpu_upload() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool_opt_in(
        &ON,
        "LARP_OPT_TAKEN_GPU_UPLOAD",
        "direct CPU-to-VRAM GPU_UPLOAD heap for non-readback taken buffers",
    )
}

#[inline]
pub(crate) fn opt_skip_single_queue_touch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool_opt_in(
        &ON,
        "LARP_OPT_SKIP_SINGLE_QUEUE_TOUCH",
        "skip cross-queue Touch::of tracking while compute queue is unused",
    )
}

#[inline]
pub(crate) fn opt_fast_slotfree() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_FAST_SLOTFREE",
        "lock-free watermark early-exit and O(1) cursor stamping in slotfree::send",
    )
}

#[inline]
pub(crate) fn opt_fast_host_clear() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_FAST_HOST_CLEAR",
        "reaper-offloaded HostList::clear COM drops, skipped empty locks, and unlocked recycle overflow",
    )
}


