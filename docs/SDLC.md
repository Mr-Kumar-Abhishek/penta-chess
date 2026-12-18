# Software Development Life Cycle (SDLC) — Penta-Chess

## 1. Process Model
Penta-Chess follows an **Iterative & Incremental Agile SDLC** backed by strict Rust TDD, automated CI quality gates (unit tests, TDD count `>= 18`, Clippy, `wasm32-unknown-unknown` release build), and automated deployment to a separate `gh-pages` branch.

## 2. System Architecture

```mermaid
flowchart LR
  UI["Mobile-Friendly SVG UI (web/)"] -->|"C-ABI FFI"| WASM["penta-chess-wasm (no_std cdylib)"]
  WASM --> CORE["penta-chess-core (160-sq Pentagonal Engine)"]
  UI <-->|"WebRTC DataChannel (PeerJS)"| PEERS["Crimson / Gold / Emerald / Cobalt"]
  UI -->|"URL ?moves=hex&seat=n"| LINK["Async Shareable Turn Link"]
```

## 3. SDLC Phases
1. **Requirements & Design (`docs/GDD.md`, `docs/AGILE-SPRINTS.md`):** 160-square pentagonal rosette geometry, 5-player turn/elimination rules, PvP invite links, mobile viewport ergonomics.
2. **Implementation (`crates/*`, `web/*`):** Zero-dependency `#![no_std]` Rust core + WASM C-ABI + responsive 5-wing SVG frontend with `72°` seat rotation.
3. **Verification (TDD & CI):** 18+ automated unit tests covering involutions, rosette symmetry, 5-way rotation, all check types, and WASM FFI.
4. **Deployment (`.github/workflows/pages.yml`):** Automated release `.wasm` compilation and deployment to `gh-pages`.
5. **Cost & Effort Tracking (`docs/COCOMO-2000-REPORT.md`):** Post-Architecture COCOMO II.2000 analysis.
