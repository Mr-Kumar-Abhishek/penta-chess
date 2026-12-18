#![cfg_attr(not(test), no_std)]

pub mod board;
pub mod engine;

pub use board::{
    CellId, Coord, NUM_CELLS, Piece, PieceKind, Player, cell_id, coord_of,
    rosette_diag_neighbors, step_diag, step_ortho,
};
pub use engine::{GameState, Move};
