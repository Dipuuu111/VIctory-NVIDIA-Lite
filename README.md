# The project has been paused for a few more weeks i had some updates lined up with di give marginal improvements but could release because of other personal work, i will try to give more updates and try to resume the project in the second week of january, when most of my personal work will be almost done. Sorry and Thankyou


# VIctory-NVIDIA-Lite (CNF / `larp` v1.1.0 Engine Merge)

A modified compatibility layer for running an Xbox Series title natively on Windows from user-supplied files, upgraded to **CNF (`larp`) v1.1.0** and tuned for 8 GB VRAM / 16 GB RAM NVIDIA PCs and crisp native visuals.

**This repository contains no game files, code, or assets.** Licensed **GPL-3.0-or-later** (see [LICENSE](LICENSE) and [CREDITS.md](CREDITS.md)).

## What This Merge Adds on Top of CNF (`larp` v1.1.0)
- **Discrete GPU auto-selection (`host.rs`)**: Automatically selects the highest-VRAM discrete D3D12 adapter on hybrid/Optimus laptops instead of falling back to an integrated GPU.
- **Series S native mode 6 fallback (`hooks.rs`, `run.rs`)**: Redirects Series S upscaler mode 7 -> mode 6 when external upscalers are disabled (`LARP_UPSCALER=off`) or unavailable, fixing the black screen caused by untranslatable console-only upscaler shaders.
- **Native & natural visual settings (`settings.rs`, `dlss.rs`)**:
  - Maps `native` (`1.0x` / DLAA) and `ultra quality` (`0.77x` -> NGX `UltraQuality`) in `dlss.rs` (`LARP_UPSCALER_SCALE`).
  - Added environment variable overrides and promoted high-impact sharpness/clarity controls into the main **F10 Picture** menu: `scaling_mode` (`LARP_SCALING_MODE=1/1` for true 100% native internal resolution), `motion_blur` (`LARP_MOTION_BLUR=off`), `vrs_enabled` (`LARP_VRS=off`), `manual_mip_bias` (`LARP_MIP_BIAS=-0.5`), `max_tex_upgrades_per_frame` (`LARP_TEX_UPGRADES=20`), `lod_scale` (`LARP_LOD_SCALE`), and `tex_lod_scale_global` (`LARP_TEX_LOD_SCALE`).
- **Adaptive Series X stream budget (`run.rs`)**: On hosts with `<= 20 GB` physical RAM, automatically applies a percentage-based stream budget (~22% of total RAM, rounded down to 100 MiB, min 2000 MiB) when `--stream-budget` is not explicitly passed, allowing Series X to boot cleanly on 16 GB RAM / 8 GB VRAM systems.
- **Older `MSVCP140` allocator shim fix (`crates/larp-gpu/build.rs`, Darner `13cabf97`)**: Compiles `D3D12MemAlloc.cpp` / `shim.cpp` with `_DISABLE_CONSTEXPR_MUTEX_CONSTRUCTOR` to prevent first-lock crashes when a game folder ships `MSVCP140` 14.29.
- **Stage profiler & env-var choice parsing (`df0772ef`)**: Fixes `Target::Field` text choice parsing in environment variables and adds opt-in `LARP_SUBMIT_PROFILE=1` per-stage submit timing.

## Performance Gains (`fb2b63fc` — Phase 4 GPU/CPU Submit Stack)
Measured on an **RTX 5060 Laptop GPU (8 GB VRAM) / 16 GB RAM / 16-thread Zen 4** at **1920x1080 native (`1/1` scaling, upscaler off, frame generation off)** in a 12-minute Series S soak:

| Metric | `larp` v1.1.0 Baseline | `VIctory-NVIDIA-Lite` (`fb2b63fc`) | Change |
|---|---:|---:|---|
| **Median Raw FPS** | 21.3–23.3 FPS | **33.4 FPS** (29.8 ms p50 / 33.3 ms p95 / 35.7 ms p99) | **+43% to +57%** |
| **CPU Frame Prep** | 10.4–10.8 ms | **1.4 ms** | **~7.5x faster** |
| **Peak VRAM** | ~6.5–6.9 GiB | **6,712 MiB** (81.8C) | Fits 8 GB VRAM cap |

Key optimizations included in `fb2b63fc`:
- **Direct `GPU_UPLOAD` (ReBAR) placement (`027165f6`, `2a6d480b`, `a484c04d`)**: Places fed graphics heaps, uploaded buffer objects, and non-readback taken buffers directly in `D3D12_HEAP_TYPE_GPU_UPLOAD` for zero-staging CPU-to-VRAM writes, cutting prep from `4.9 ms` down to `1.6 ms`.
- **Single-queue `Touch::of` fast path (`a484c04d`)**: Skips redundant cross-queue touch tracking when operating on a single queue.
- **Fast watermark `slotfree::send` & reaper-offloaded `HostList` clear/recycle (`fb2b63fc`)**: Moves command-list cleanup off the hot submit path, trimming prep further to `1.4 ms`.
- **Coalesced `drain_held`, batched descriptor releases & 2-thread lander (`ba3c8e18`, `71f71949`, `284c3e4c`)**: Coalesces consecutive ready held runs in `VecDeque`, drops leases unlocked, batches dynamic descriptor releases, and parallelizes landing across 2 worker threads.
- **Recommended raw-native env tuning** (from isolated A/B runs): `LARP_GUARD_HOT=30`, `LARP_PIPELINE_WAIT_MS=4`, `LARP_SUBRENDER_WORKERS=6` (keeps async compute off to avoid `Release`/`SmallSend` lock contention).

## Windows-Native HLE Rework (`b5347aeb` ? Phase 5)
Replaces console-style allocation, threading, and locking overhead across hot HLE shims with native Windows / zero-alloc Rust primitives (verified with 78/78 `larp-hle` unit tests and a 12-minute Series S 1080p native soak: `32.3 FPS` median, `1.9 ms` CPU prep, `0` crashes, `79.5C` max):
- **DirectStorage native I/O (`e20147f1`, `dstorage.rs`)**: Hints `FILE_FLAG_RANDOM_ACCESS` on `CreateFileW` handles to curb Windows Cache Manager read-ahead bloat on 16 GB RAM hosts, streams uncompressed reads directly into layer-owned mip buffers with zero intermediate copy, and reuses bounded 4 MiB per-worker thread-local scratch pools.
- **Zero-alloc Rust audio pipeline (`0becd02e`, `apu.rs`)**: Reuses a bounded thread-local `APU_PCM_SCRATCH` buffer across Opus/PCM decode and sample-rate conversion, streams directly from `VecDeque::as_slices()`, and uses bulk little-endian `copy_from_slice` writes.
- **Shared Windows timer scheduler (`d856e095`, `xasync.rs`)**: Replaces per-call OS thread spawns for delayed `XTaskQueueSubmitCallback` work with a single persistent `BinaryHeap` + `Condvar` timer thread and skips monitor `Vec` cloning when no monitors are registered.
- **Lock-free-read virtual drive table (`b5347aeb`, `files.rs`)**: Replaces the global `Mutex` on mounted virtual drives with a Windows `SRWLOCK`-backed `RwLock` and pre-sized single-allocation path translation.

## Credits
- **CNF (`larp` v1.1.0)** for the event-driven memory, streaming pager, texture/mip lifecycle, and shader-replacement architecture.
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors (GPL-3.0-or-later).
- **TrustNo1 & contributors (VIctory-NVIDIA / Darner)** for NVIDIA & D3D12 optimizations and the `MSVCP140` fix.
- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors (GPL-2.0-only reference).

## Building
Requirements: Windows 10/11 x64, Rust (pinned in `rust-toolchain.toml`), a C++17 compiler, `dxc` (Windows SDK), and Microsoft's D3D12 Agility SDK 1.620.2 (`D3D12\D3D12Core.dll` beside `larp.exe`).

```powershell
cargo build --release -p larp --locked
target\release\larp.exe run <game_dir>\<executable> --execute --console series-x
```
