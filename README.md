# VIctory-NVIDIA-Lite (CNF / `larp` Engine Merge)

A modified compatibility layer for running an Xbox Series title natively on Windows from user-supplied files, tuned for 8 GB VRAM / 16 GB RAM NVIDIA PCs and crisp native visuals.

**This repository contains no game files, code, or assets.** Licensed **GPL-3.0-or-later** (see [LICENSE](LICENSE) and [CREDITS.md](CREDITS.md)).

## What This Merge Adds on Top of CNF (`larp`)
- **Discrete GPU auto-selection (`host.rs`)**: Automatically selects the highest-VRAM discrete D3D12 adapter on hybrid/Optimus laptops instead of falling back to an integrated GPU.
- **Series S native mode 6 fallback (`hooks.rs`, `run.rs`)**: Redirects Series S upscaler mode 7 -> mode 6 when external upscalers are disabled (`LARP_UPSCALER=off`), fixing the black screen caused by untranslatable console-only upscaler shaders.
- **Native & natural visual settings (`settings.rs`, `dlss.rs`)**:
  - Added `native` (`1.0x` / DLAA) and `ultra quality` (`0.77x`) to `upscaler_mode` (`LARP_UPSCALER_SCALE`).
  - Added environment variable overrides and promoted high-impact sharpness/clarity controls into the main **F10 Picture** menu: `scaling_mode` (`LARP_SCALING_MODE=1/1` for true 100% native internal resolution), `motion_blur` (`LARP_MOTION_BLUR=off`), `vrs_enabled` (`LARP_VRS=off`), `manual_mip_bias` (`LARP_MIP_BIAS=-0.5`), `max_tex_upgrades_per_frame` (`LARP_TEX_UPGRADES=20`), `lod_scale` (`LARP_LOD_SCALE`), and `tex_lod_scale_global` (`LARP_TEX_LOD_SCALE`).
- **Adaptive Series X stream budget (`run.rs`)**: On hosts with `<= 20 GB` physical RAM, automatically applies a percentage-based stream budget (~22% of total RAM) when `--stream-budget` is not explicitly passed, allowing Series X to boot cleanly on 16 GB RAM / 8 GB VRAM systems.

## Credits
- **CNF (`larp`)** for the event-driven memory, streaming pager, texture/mip lifecycle, and shader-replacement architecture.
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors (GPL-3.0-or-later).
- **TrustNo1 & contributors (VIctory-NVIDIA / Darner)** for NVIDIA & D3D12 optimizations.
- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors (GPL-2.0-only reference).

## Building
Requirements: Windows 10/11 x64, Rust (pinned in `rust-toolchain.toml`), a C++17 compiler, `dxc` (Windows SDK), and Microsoft's D3D12 Agility SDK 1.620.2 (`D3D12\D3D12Core.dll` beside `larp.exe`).

```powershell
cargo build --release -p larp --locked
target\release\larp.exe run <game_dir>\<executable> --execute --console series-x
```