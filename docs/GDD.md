# Game Design Document (GDD) — Penta-Chess (5-Player Pentagonal Chess)

## 1. High Concept
**Penta-Chess** is a 5-player turn-based chess variant played on a **160-square pentagonal rosette board** (`5 sectors × 4 ranks × 8 files`), implemented as a zero-dependency `#![no_std]` Rust engine compiled to WebAssembly (`wasm32-unknown-unknown`) and deployed on GitHub Pages with **generated PvP invite links** and **mobile-first responsive controls**.

## 2. Board Geometry & Rules
- **Playable Squares:** `160` (`5` wings × `4` ranks × `8` files).
- **Players & Turn Order:** `White → Crimson → Gold → Emerald → Cobalt → White` (skipping eliminated players).
- **Center-Seam Crossing (`rank = 3`):**
  - Left half (`file 0..3`) of sector `s` borders right half (`file 7..4`) of sector `(s + 4) mod 5`.
  - Right half (`file 4..7`) of sector `s` borders left half (`file 3..0`) of sector `(s + 1) mod 5`.
  - At the central pentagonal rosette vertex (`rank = 3, file ∈ {3, 4}`), same-color center squares connect symmetrically across all 5 wings.
- **Starting Setup (80 Pieces):** 16 standard pieces per player (`R N B Q K B N R` + `8 Pawns`).
- **Promotion & Elimination:** Pawns auto-promote to **Queen** upon reaching any opponent's back rank (`rank = 0`). Checkmated players are eliminated and their pieces cleared; last player standing wins.

## 3. PvP Multiplayer & Mobile UX
- **Create PvP Room:** Generates seat-locked WebRTC P2P invite URLs (`?room=PENTA-XXXX&seat=1..4`) for Crimson, Gold, Emerald, and Cobalt.
- **Async Turn Link:** Compact hex-encoded `?moves=<hex>&seat=<0..4>` URL updated on every move.
- **Mobile UI:** Sticky turn banner, `44px` touch targets, `touch-action: manipulation`, and `72°` seat rotation with upright glyphs.
