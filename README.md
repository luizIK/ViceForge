# ViceForge

**An optimized compatibility layer and launcher that runs an Xbox Series title natively on Windows (Direct3D 12), from files you supply.**

> 🇧🇷 **[Leia em Português (Brasil)](README.pt-BR.md)**

> [!NOTE]
> **Origin & License:** **ViceForge** is an independent fork of **[Clancy](https://github.com/ka1qux/clancy-larp)** (based on v1.9.8), licensed under **GNU GPL-3.0-or-later** ([LICENSE](LICENSE)). Full upstream credits and lineage (Clancy, VIctory, larp, larp-amd, jaxe, Darner, VODKA, and contributors) are preserved in [NOTICE](NOTICE).

> [!CAUTION]
> **This repository contains no game files, game code, or game assets.** The only third-party binaries are the OptiScaler frame-generation package in [`third_party/optiscaler`](third_party/optiscaler/README.md), redistributed with its licences. You must supply your own copy of the Xbox Series title (`game_scarlett_master.exe`). ViceForge is not affiliated with or endorsed by the game's developer or publisher.

---

## What ViceForge adds over upstream Clancy

- **ViceForge Launcher (`ViceForge Launcher.exe`)**: redesigned Midnight Cyan / Electric Coral native desktop launcher with live hardware & pipeline telemetry, automatic session log rotation (`logs/history/`), output FPS cap control, one-click local logs `.zip` + pre-filled GitHub issue reporting, and SHA-256 verified auto-updates directly from `luizIK/ViceForge` GitHub Releases.
- **Native MVFG v7 Frame Generation (`2× / 3× / 4×`)**: custom compute frame-generation pipeline (`crates/clancy-gpu/src/mvfg.hlsl`) that works on **any** DirectX 12 Ultimate GPU, featuring perspective-correct motion timing, refined vector resolve, anti-artifact acceleration handling behind vehicles, and translucent HUD-less interface compositing (`PASS 7`).
- **8 GB VRAM & Anti-Spike Engine**: tuned specifically to keep 8 GB cards (such as AMD Radeon RX 6600) smooth in multi-hour sessions without WDDM VRAM eviction or texture cycling:
  - Separated CPU/GPU streaming pool (`2000–2150 MB` GPU cap) with preserved streaming category budgets (`840.9 MB` largest category).
  - 3-tier paced texture-heap compaction (`Calm` / `OverTarget` / `Emergency`) with exponential `no_room` backoff.
  - Adaptive Ray Tracing BLAS compaction (`32 BLAS / 8 MB` when calm; boosts to `96 BLAS / 24 MB` under RT/VRAM pressure) and 2 MB compact RT slabs.
  - L0 pooled buffer-object spill (`CLANCY_BUFOBJ_L0_SPILL`) avoiding per-frame kernel allocations once mapped VRAM fills.
- **Output FPS Limiter for Frame Generation (`CLANCY_OUTPUT_FPS`)**: caps final displayed FPS including generated frames (e.g., steady 30 / 40 / 60 FPS even while base FPS varies) without slowing down menus or loading screens.
- **In-Game Quit to Desktop**: native exit option in both the pause menu (`End` / `LB+RB` / mouse click) and the `F10` overlay menu with two-step confirmation and clean Xbox lifecycle shutdown to protect saves.
- **Full Shader Cache Compatibility**: preserves the upstream shader translation key (`manifest 290cb6fb8c87a80d.12`) so existing shader caches remain valid.

See [CHANGELOG.md](CHANGELOG.md) for the complete version history from `1.0` through `4.0.9`.

---

## Download

From [Releases](https://github.com/luizIK/ViceForge/releases/latest):

- **First install:** `ViceForge-<version>-completo.zip` — ready to play, with **OptiScaler v10 + FixFel + MFG Unlocker** frame generation already set up ([details and licences](third_party/optiscaler/README.md)). In game, **Delete** opens OptiScaler's menu; keep the launcher's own Frame Generation **off**. NVIDIA cards: delete `bin\OptiScaler.ini` and rename `bin\OptiScaler-NVIDIA.ini` to `OptiScaler.ini`.
- **Updates:** the launcher downloads `ViceForge-<version>.zip` by itself. It has no OptiScaler, so updates stay small and keep your `OptiScaler.ini`.

---

## Requirements

| Component | Minimum | Reference Test System |
|---|---|---|
| **OS** | Windows 10 / 11 (64-bit) | Windows 11 x64 |
| **CPU** | x86-64 (optional `-C target-cpu=znver3` / `native` build) | AMD Ryzen 5 5600 |
| **GPU** | DirectX 12 Ultimate (mesh shaders, barycentrics, DXR 1.1, SM 6.6): AMD RX 6000+, NVIDIA GTX 16 / RTX 20+, Intel Arc — 8 GB+ VRAM | AMD Radeon RX 6600 8 GB |
| **Memory** | 40 GB combined RAM + Windows page file (32 GB RAM recommended) | 32 GB DDR4 |
| **Game** | Your own copy of the Xbox Series title (`game_scarlett_master.exe`) | — |

Apart from OptiScaler (see [Download](#download)), third-party runtime DLLs are **not** included in this repository. On first launch, `ViceForge Launcher.exe` offers to download and verify (SHA-256 + vendor digital signature) the official binaries directly from their publishers:

- **DirectX 12 Agility SDK 1.620.2** (`bin\D3D12\`, required) — Microsoft (NuGet)
- **AMD FidelityFX SDK / FSR** (`bin\fsr\`, optional) — AMD
- **Intel XeSS Frame Generation** (`bin\xess\`, optional) — Intel
- **NVIDIA DLSS / Streamline** (`bin\dlss\`, `bin\streamline\`, optional, NVIDIA GPUs) — NVIDIA

> [!IMPORTANT]
> **NVIDIA GPUs (GeForce GTX / RTX):** run `nvidia-shader-heap.cmd` as **Administrator** once to raise the driver shader heap for `clancy.exe` from 512 MB to 2048 MB and prevent `Device Lost` (`0x887A0005`) crashes. AMD and Intel GPUs skip this step.

---

## Building from Source

Prerequisites: Windows 10/11 x64, [Rust toolchain](https://rustup.rs/) (see `rust-toolchain.toml`), and Visual Studio Build Tools (C++ / MSVC linker).

```powershell
# Standard portable x86-64 release build
cargo build --release -p clancy -p clancy-launcher

# Optional: Zen 3 optimized build (e.g. Ryzen 5000 series)
$env:RUSTFLAGS = '-C target-cpu=znver3'
cargo build --release -p clancy -p clancy-launcher

# Package into a ready-to-play folder (add -Zip for the release archives: ViceForge-<version>-completo.zip,
# the first install with OptiScaler, and ViceForge-<version>.zip, the update; each with its .sha256)
powershell -ExecutionPolicy Bypass -File tools\package.ps1 -Out C:\Games\ViceForge -Zip
```

Run unit tests:

```powershell
cargo test -p clancy-gpu --lib
cargo test -p clancy-launcher
```

---

## Quick Controls In-Game

- **`F10`** — In-game settings overlay (upscaler, frame gen, Quit to Desktop, etc.)
- **`F9`** — Performance telemetry overlay
- **`F7`** — Toggle first-person view
- **`Alt+Enter`** — Toggle window mode

---

## License & Credits

ViceForge is free software distributed under the **GNU General Public License v3.0 or later** ([LICENSE](LICENSE)).
It is a fork of **[Clancy](https://github.com/ka1qux/clancy-larp)** by ka1qux, which itself builds upon VIctory, larp, larp-amd, jaxe, Darner, VODKA, and many community contributors — see [NOTICE](NOTICE) for full attributions.
