use cgt::{
    drawing::{self, Canvas, Color, Draw},
    grid::{vec_grid::VecGrid, CharTile, FiniteGrid, Grid},
    short::partizan::partizan_game::PartizanGame,
};

use cgt_derive::Tile;
use std::{
    fmt::{self, Display},
    str::FromStr,
};

// Set up tiles on the board
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Tile)]
pub enum Tile {
    /// Empty tile, no frog or toad
    #[tile(default, char('.'))]
    Empty,

    /// Left
    #[tile(char('T'))]
    Toad,

    /// Left, jumped and reversed. Now moves by sliding only left
    #[tile(char('t'))]
    ReboundedToad,

    /// Right
    #[tile(char('F'))]
    Frog,

    /// Right, jumped and reversed. Now moves by sliding only right
    #[tile(char('f'))]
    ReboundedFrog,
}

impl Tile {
    const fn is_toad(self) -> bool {
        matches!(self, Tile::Toad | Tile::ReboundedToad)
    }
    const fn is_frog(self) -> bool {
        matches!(self, Tile::Frog | Tile::ReboundedFrog)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReboundingToadsAndFrogs {
    tiles: Vec<Tile>,
}

impl ReboundingToadsAndFrogs {
    /// Makes a new board
    pub const fn new(tiles: Vec<Tile>) -> Self {
        Self { tiles }
    }

    /// Construct grid in cgt-tools' shape
    pub fn grid(&self) -> VecGrid<Tile> {
        let mut grid = VecGrid::filled(self.tiles.len() as u8, 1, Tile::Empty).unwrap();
        for (i, t) in self.tiles.iter().copied().enumerate() {
            grid.set(i as u8, 0, t);
        }
        grid
    }

    fn position_after_move(&self, from: usize, to: usize, new_tile: Tile) -> Self {
        // copy current state
        let mut new_tiles = self.tiles.clone();
        new_tiles[from] = Tile::Empty; // clear the space that is now empty
        new_tiles[to] = new_tile; // where it lands
        Self::new(new_tiles)
    }
}

impl FromStr for ReboundingToadsAndFrogs {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut tiles = Vec::with_capacity(s.len());
        for c in s.chars() {
            tiles.push(Tile::char_to_tile(c).ok_or(())?);
        }
        Ok(Self::new(tiles))
    }
}

impl Display for ReboundingToadsAndFrogs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for tile in &self.tiles {
            write!(f, "{}", tile.tile_to_char())?;
        }
        Ok(())
    }
}

impl Draw for ReboundingToadsAndFrogs {
    fn draw<C>(&self, canvas: &mut C)
    where
        C: Canvas,
    {
        self.grid().draw(canvas, |tile| {
            let (text_color, letter) = match tile {
                Tile::Empty => {
                    return drawing::Tile::Square {
                        color: Color::Surface,
                    };
                }
                Tile::Toad => (Color::Blue, 'T'),
                Tile::ReboundedToad => (Color::Blue, 't'),
                Tile::Frog => (Color::Red, 'F'),
                Tile::ReboundedFrog => (Color::Red, 'f'),
            };
            drawing::Tile::Char {
                tile_color: Color::Surface,
                text_color,
                letter,
            }
        });
    }
}

impl PartizanGame for ReboundingToadsAndFrogs {
    fn left_moves(&self) -> Vec<Self> {
        let n = self.tiles.len();
        let mut moves = Vec::new();

        for (idx, tile) in self.tiles.iter().copied().enumerate() {
            match tile {
                // not rebounded toad: slide right, or jump a frog and rebound
                Tile::Toad => {
                    if idx + 1 < n && self.tiles[idx + 1] == Tile::Empty {
                        moves.push(self.position_after_move(idx, idx + 1, Tile::Toad));
                    } else if idx + 2 < n
                        && self.tiles[idx + 1].is_frog()
                        && self.tiles[idx + 2] == Tile::Empty
                    {
                        moves.push(self.position_after_move(idx, idx + 2, Tile::ReboundedToad));
                    }
                }
                // rebounded toad - slide left only
                Tile::ReboundedToad => {
                    if idx > 0 && self.tiles[idx - 1] == Tile::Empty {
                        moves.push(self.position_after_move(idx, idx - 1, Tile::ReboundedToad));
                    }
                }
                _ => {}
            }
        }

        moves
    }

    fn right_moves(&self) -> Vec<Self> {
        let n = self.tiles.len();
        let mut moves = Vec::new();

        for (idx, tile) in self.tiles.iter().copied().enumerate() {
            match tile {
                // not rebounded frog: slide left, or jump a toad and rebound
                Tile::Frog => {
                    if idx > 0 && self.tiles[idx - 1] == Tile::Empty {
                        moves.push(self.position_after_move(idx, idx - 1, Tile::Frog));
                    } else if idx > 1
                        && self.tiles[idx - 1].is_toad()
                        && self.tiles[idx - 2] == Tile::Empty
                    {
                        moves.push(self.position_after_move(idx, idx - 2, Tile::ReboundedFrog));
                    }
                }
                // rebounded frog: slide right only
                Tile::ReboundedFrog => {
                    if idx + 1 < n && self.tiles[idx + 1] == Tile::Empty {
                        moves.push(self.position_after_move(idx, idx + 1, Tile::ReboundedFrog));
                    }
                }
                _ => {}
            }
        }

        moves
    }
}
