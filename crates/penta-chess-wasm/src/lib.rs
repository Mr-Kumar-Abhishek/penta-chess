#![cfg_attr(target_arch = "wasm32", no_std)]

use core::cell::UnsafeCell;

use penta_chess_core::{GameState, NUM_CELLS, Player};

struct StateCell(UnsafeCell<WasmState>);

struct WasmState {
    game: GameState,
    legal_buf: [u8; NUM_CELLS],
    legal_len: usize,
}

// SAFETY: WebAssembly execution is single-threaded.
unsafe impl Sync for StateCell {}

static STATE: StateCell = StateCell(UnsafeCell::new(WasmState {
    game: GameState::new(),
    legal_buf: [0; NUM_CELLS],
    legal_len: 0,
}));

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn with_state<R>(f: impl FnOnce(&mut WasmState) -> R) -> R {
    // SAFETY: Single-threaded WASM / synchronized unit test access.
    let state = unsafe { &mut *STATE.0.get() };
    f(state)
}

/// Resets the 5-player chess game to the initial 160-square starting layout.
#[unsafe(no_mangle)]
pub extern "C" fn pc_init() {
    with_state(|s| {
        s.game = GameState::new();
        s.legal_len = 0;
    });
}

/// Returns packed `(player << 4) | kind` for square `idx` (`0..160`), or `0` if empty.
#[unsafe(no_mangle)]
pub extern "C" fn pc_cell(idx: u32) -> u32 {
    with_state(|s| {
        let i = idx as usize;
        if i >= NUM_CELLS {
            return 0;
        }
        s.game.cells[i].map_or(0, |p| u32::from(p.pack()))
    })
}

/// Returns current turn (`0`..=`4`).
#[unsafe(no_mangle)]
pub extern "C" fn pc_turn() -> u32 {
    with_state(|s| s.game.turn as u32)
}

/// Returns winner (`0`..=`4`), or `-1` if the match is ongoing.
#[unsafe(no_mangle)]
pub extern "C" fn pc_winner() -> i32 {
    with_state(|s| s.game.winner.map_or(-1, |w| i32::from(w as u8)))
}

/// Returns bitmask of eliminated players (bits `0..=4`).
#[unsafe(no_mangle)]
pub extern "C" fn pc_eliminated_mask() -> u32 {
    with_state(|s| {
        let mut mask = 0u32;
        for p in Player::ALL {
            if s.game.eliminated[p as usize] {
                mask |= 1 << (p as u32);
            }
        }
        mask
    })
}

/// Returns bitmask of players currently in check (bits `0..=4`).
#[unsafe(no_mangle)]
pub extern "C" fn pc_check_mask() -> u32 {
    with_state(|s| {
        let mut mask = 0u32;
        for p in Player::ALL {
            if s.game.in_check[p as usize] {
                mask |= 1 << (p as u32);
            }
        }
        mask
    })
}

/// Computes legal destination squares from `from` and returns the count.
#[unsafe(no_mangle)]
pub extern "C" fn pc_legal_moves_from(from: u32) -> u32 {
    with_state(|s| {
        if from >= NUM_CELLS as u32 {
            s.legal_len = 0;
            return 0;
        }
        s.legal_len = s.game.legal_moves_from(from as u8, &mut s.legal_buf);
        s.legal_len as u32
    })
}

/// Returns the `i`-th legal destination square from the last `pc_legal_moves_from` call.
#[unsafe(no_mangle)]
pub extern "C" fn pc_legal_move_at(i: u32) -> u32 {
    with_state(|s| {
        let idx = i as usize;
        if idx >= s.legal_len {
            return 255;
        }
        u32::from(s.legal_buf[idx])
    })
}

/// Attempts to play move `from -> to`. Returns `1` on success, `0` if illegal.
#[unsafe(no_mangle)]
pub extern "C" fn pc_make_move(from: u32, to: u32) -> u32 {
    with_state(|s| {
        if from >= NUM_CELLS as u32 || to >= NUM_CELLS as u32 {
            return 0;
        }
        if s.game.make_move(from as u8, to as u8) {
            s.legal_len = 0;
            1
        } else {
            0
        }
    })
}

/// Returns total half-moves played so far.
#[unsafe(no_mangle)]
pub extern "C" fn pc_move_count() -> u32 {
    with_state(|s| s.game.move_count as u32)
}

/// Returns `from` square of move `i`.
#[unsafe(no_mangle)]
pub extern "C" fn pc_move_from(i: u32) -> u32 {
    with_state(|s| {
        let idx = i as usize;
        if idx >= s.game.move_count {
            255
        } else {
            u32::from(s.game.move_history[idx].from)
        }
    })
}

/// Returns `to` square of move `i`.
#[unsafe(no_mangle)]
pub extern "C" fn pc_move_to(i: u32) -> u32 {
    with_state(|s| {
        let idx = i as usize;
        if idx >= s.game.move_count {
            255
        } else {
            u32::from(s.game.move_history[idx].to)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use penta_chess_core::cell_id;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn wasm_ffi_boots_and_rotates_five_players() {
        let _guard = TEST_LOCK.lock().unwrap();
        pc_init();
        assert_eq!(pc_turn(), 0);
        assert_eq!(pc_winner(), -1);
        let from = u32::from(cell_id(0, 1, 4));
        assert_eq!(pc_legal_moves_from(from), 2);
        let to = pc_legal_move_at(1);
        assert_eq!(pc_make_move(from, to), 1);
        assert_eq!(pc_turn(), 1);
        assert_eq!(pc_move_count(), 1);
    }

    #[test]
    fn wasm_ffi_exposes_masks_and_rejects_illegal_moves() {
        let _guard = TEST_LOCK.lock().unwrap();
        pc_init();
        assert_eq!(pc_check_mask(), 0);
        assert_eq!(pc_eliminated_mask(), 0);
        assert_eq!(
            pc_make_move(u32::from(cell_id(0, 2, 4)), u32::from(cell_id(0, 3, 4))),
            0
        );
        assert_eq!(pc_turn(), 0);
    }
}
