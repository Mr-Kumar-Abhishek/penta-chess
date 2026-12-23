# COCOMO II.2000 Post-Architecture Cost & Effort Report — Penta-Chess

## 1. Executive Summary
- **Project:** Penta-Chess (`Mr-Kumar-Abhishek/penta-chess`) — 5-Player Pentagonal Chess in `#![no_std]` Rust + WebAssembly
- **Model:** COCOMO II.2000 Post-Architecture (`A = 2.94`, `B = 0.91`, `C = 3.67`, `D = 0.28`)
- **Measured Codebase Size:** **1,550 SLOC** (**1.550 KSLOC**; `1,798` raw lines)
- **Nominal Effort ($PM_{\text{nominal}}$):** **4.74 Person-Months**
- **Adjusted Effort ($PM_{\text{adjusted}}$):** **2.47 Person-Months**
- **Development Schedule ($TDEV$):** **4.88 Months**
- **Average Staffing:** **0.51 FTE**
- **Estimated Cost (at $10,000 / PM):** **$24,727**

---

## 2. Measured Source Lines of Code (SLOC)

| File | Raw Lines | Logical SLOC | Role |
|---|---:|---:|---|
| `crates/penta-chess-core/src/lib.rs` | 10 | 7 | Core crate exports |
| `crates/penta-chess-core/src/board.rs` | 240 | 183 | 160-square 5-wing pentagonal board & involutions |
| `crates/penta-chess-core/src/engine.rs` | 596 | 527 | 5-player rules, move gen, check/checkmate, 14 TDD tests |
| `crates/penta-chess-wasm/src/lib.rs` | 206 | 150 | no_std WASM C-ABI bindings & 2 TDD tests |
| `web/index.html` | 92 | 87 | Mobile-friendly HTML5 shell & 5-player PvP controls |
| `web/style.css` | 162 | 143 | Responsive layout & touch styles |
| `web/app.js` | 354 | 321 | Pentagonal rosette SVG board, WASM bridge, PeerJS P2P, turn links |
| `web/docs.html` | 54 | 54 | In-app engineering documentation viewer |
| `.github/workflows/ci.yml` | 30 | 28 | Rust test, TDD count gate, Clippy, WASM CI |
| `.github/workflows/pages.yml` | 54 | 50 | GitHub Pages WASM & docs deployment |
| **Total** | **1,798** | **1,550** | **1.550 KSLOC** |

---

## 3. Scale Factors & Effort Multipliers

- **Scale Factors:** `PREC=3.72`, `FLEX=3.04`, `RESL=4.24`, `TEAM=2.19`, `PMAT=4.68` → $\sum SF_j = 17.87$, $E = 1.0887$
- **Effort Adjustment Factor (17 Drivers):** $\text{EAF} = 0.5219$

---

## 4. Lifecycle Phase Distribution

| Lifecycle Phase | Effort Share | Effort (PM) | Schedule Share | Duration (Months) |
|---|---:|---:|---:|---:|
| **Inception** | 6% | 0.15 | 12.5% | 0.61 |
| **Elaboration** | 24% | 0.59 | 37.5% | 1.83 |
| **Construction** | 58% | 1.43 | 37.5% | 1.83 |
| **Transition** | 12% | 0.30 | 12.5% | 0.61 |
| **Total** | **100%** | **2.47** | **100%** | **4.88** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **6** attributed AI session(s) and enriched via `gh` for `Mr-Kumar-Abhishek/penta-chess`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`Mr-Kumar-Abhishek/penta-chess`](https://github.com/Mr-Kumar-Abhishek/penta-chess) (Public, `28 KB` on GitHub) |
| **Primary Language (`gh`)** | `Rust` |
| **Attributed AI Sessions** | **6** |
| **Deduplicated Brain Data** | **0.15 MB** (`153.2 KB`) |
| **Raw Brain On-Disk Footprint** | 0.43 MB (`442.2 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **7,809** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.09 KB/SLOC` (`4.7 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `5.47x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$10,988** (`9,34,003 INR`, `0.98 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.18% share)** | **$1** (`53 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 120.0 KB | 0.12 MB | 78.3% |
| Steps, Tasks & Messages | 31.3 KB | 0.03 MB | 20.5% |
| Scratch Scripts (`scratch/`) | 1.0 KB | 0.00 MB | 0.6% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 0.9 KB | 0.00 MB | 0.6% |

<!-- END_BRAIN_DATA_ADDENDUM -->
