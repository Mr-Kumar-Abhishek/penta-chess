# Penta-Chess — 5-Player Pentagonal Chess (Rust + WASM)

A **5-player pentagonal chess** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, featuring **PvP multiplayer via generated invite links** (live WebRTC P2P + async URL-encoded turn links), **mobile-friendly touch UI with 72° seat rotation**, and automated **GitHub Pages** deployment.

- **Play Live (GitHub Pages):** [https://mr-kumar-abhishek.github.io/penta-chess/](https://mr-kumar-abhishek.github.io/penta-chess/)
- **Documentation:**
  - [Game Design Document (GDD)](docs/GDD.md)
  - [Software Development Life Cycle (SDLC)](docs/SDLC.md)
  - [Agile Sprints & Backlog](docs/AGILE-SPRINTS.md)
  - [COCOMO II.2000 Cost & Effort Report](docs/COCOMO-2000-REPORT.md)

## Build & Test

```bash
cargo test --workspace
cargo build -p penta-chess-wasm --target wasm32-unknown-unknown --release
```

## License
MIT — see [LICENSE](LICENSE).
