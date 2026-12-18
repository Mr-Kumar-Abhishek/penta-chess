//! 160-square pentagonal 5-player chess board geometry (`5 sectors × 4 ranks × 8 files`).

/// Total number of squares on the 5-wing pentagonal board (`5 * 4 * 8`).
pub const NUM_CELLS: usize = 160;

/// Linear square index (`0..160`).
pub type CellId = u8;

/// The five players seated around the pentagonal rosette board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Player {
    White = 0,
    Crimson = 1,
    Gold = 2,
    Emerald = 3,
    Cobalt = 4,
}

impl Player {
    pub const ALL: [Player; 5] = [
        Player::White,
        Player::Crimson,
        Player::Gold,
        Player::Emerald,
        Player::Cobalt,
    ];

    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::White),
            1 => Some(Self::Crimson),
            2 => Some(Self::Gold),
            3 => Some(Self::Emerald),
            4 => Some(Self::Cobalt),
            _ => None,
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::White => Self::Crimson,
            Self::Crimson => Self::Gold,
            Self::Gold => Self::Emerald,
            Self::Emerald => Self::Cobalt,
            Self::Cobalt => Self::White,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::White => "White",
            Self::Crimson => "Crimson",
            Self::Gold => "Gold",
            Self::Emerald => "Emerald",
            Self::Cobalt => "Cobalt",
        }
    }
}

/// Standard chess piece kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PieceKind {
    Pawn = 1,
    Knight = 2,
    Bishop = 3,
    Rook = 4,
    Queen = 5,
    King = 6,
}

impl PieceKind {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::Pawn),
            2 => Some(Self::Knight),
            3 => Some(Self::Bishop),
            4 => Some(Self::Rook),
            5 => Some(Self::Queen),
            6 => Some(Self::King),
            _ => None,
        }
    }
}

/// A chess piece owned by a [`Player`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub player: Player,
    pub kind: PieceKind,
}

impl Piece {
    #[must_use]
    pub const fn new(player: Player, kind: PieceKind) -> Self {
        Self { player, kind }
    }

    /// Packs into `(player << 4) | kind` for compact FFI transfer.
    #[must_use]
    pub const fn pack(self) -> u8 {
        ((self.player as u8) << 4) | (self.kind as u8)
    }
}

/// Sector-local board coordinate: `sector ∈ 0..5`, `rank ∈ 0..4`, `file ∈ 0..8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coord {
    pub sector: u8,
    pub rank: u8,
    pub file: u8,
}

/// Converts `(sector, rank, file)` to a linear [`CellId`] (`0..160`).
#[must_use]
pub const fn cell_id(sector: u8, rank: u8, file: u8) -> CellId {
    sector * 32 + rank * 8 + file
}

/// Converts a linear [`CellId`] (`0..160`) to [`Coord`].
#[must_use]
pub const fn coord_of(id: CellId) -> Coord {
    Coord {
        sector: id / 32,
        rank: (id % 32) / 8,
        file: id % 8,
    }
}

/// Steps one square orthogonally from `id` in local `(dr, df)`.
/// Returns `Some((next_cell, new_dr, new_df))` preserving ray direction across center seams.
#[must_use]
pub const fn step_ortho(id: CellId, dr: i8, df: i8) -> Option<(CellId, i8, i8)> {
    let c = coord_of(id);
    let nf = c.file as i8 + df;
    if nf < 0 || nf >= 8 {
        return None;
    }
    let nr = c.rank as i8 + dr;
    if nr < 0 {
        return None;
    }
    if nr < 4 {
        return Some((cell_id(c.sector, nr as u8, nf as u8), dr, df));
    }
    // Crossing center seam from rank 3 with dr == +1.
    let next_sector = if c.file < 4 {
        (c.sector + 4) % 5
    } else {
        (c.sector + 1) % 5
    };
    let next_file = 7 - c.file;
    Some((cell_id(next_sector, 3, next_file), -dr, -df))
}

/// Steps one square diagonally from `id` in local `(dr, df)`.
/// Returns `Some((next_cell, new_dr, new_df))` across wing interiors and left/right center seams.
#[must_use]
pub const fn step_diag(id: CellId, dr: i8, df: i8) -> Option<(CellId, i8, i8)> {
    let c = coord_of(id);
    let nf = c.file as i8 + df;
    if nf < 0 || nf >= 8 {
        return None;
    }
    let nr = c.rank as i8 + dr;
    if nr < 0 {
        return None;
    }
    if nr < 4 {
        return Some((cell_id(c.sector, nr as u8, nf as u8), dr, df));
    }
    if (c.file < 4 && nf >= 4) || (c.file >= 4 && nf < 4) {
        return None;
    }
    let next_sector = if c.file < 4 {
        (c.sector + 4) % 5
    } else {
        (c.sector + 1) % 5
    };
    let next_file = 7 - (nf as u8);
    Some((cell_id(next_sector, 3, next_file), -dr, -df))
}

/// Returns the 4 symmetric rosette center-vertex diagonal neighbors if `id` is on `(rank 3, file 3|4)`.
#[must_use]
pub const fn rosette_diag_neighbors(id: CellId) -> [Option<CellId>; 4] {
    let c = coord_of(id);
    if c.rank == 3 && (c.file == 3 || c.file == 4) {
        [
            Some(cell_id((c.sector + 1) % 5, 3, c.file)),
            Some(cell_id((c.sector + 2) % 5, 3, c.file)),
            Some(cell_id((c.sector + 3) % 5, 3, c.file)),
            Some(cell_id((c.sector + 4) % 5, 3, c.file)),
        ]
    } else {
        [None, None, None, None]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ortho_and_diag_steps_are_exact_involutions_across_160_cells() {
        for id in 0..(NUM_CELLS as u8) {
            for &(dr, df) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some((next, ndr, ndf)) = step_ortho(id, dr, df) {
                    let back = step_ortho(next, -ndr, -ndf);
                    assert_eq!(back, Some((id, -dr, -df)), "ortho involution failed at {id}");
                }
            }
            for &(dr, df) in &[(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                if let Some((next, ndr, ndf)) = step_diag(id, dr, df) {
                    let back = step_diag(next, -ndr, -ndf);
                    assert_eq!(back, Some((id, -dr, -df)), "diag involution failed at {id}");
                }
            }
        }
    }

    #[test]
    fn rosette_links_and_player_cycle_are_symmetric() {
        assert_eq!(Player::White.next(), Player::Crimson);
        assert_eq!(Player::Cobalt.next(), Player::White);
        for s in 0..5 {
            for f in [3u8, 4u8] {
                let id = cell_id(s, 3, f);
                for n in rosette_diag_neighbors(id).into_iter().flatten() {
                    assert!(rosette_diag_neighbors(n).contains(&Some(id)));
                }
            }
        }
    }
}
