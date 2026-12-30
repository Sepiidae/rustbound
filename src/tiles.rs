//! Map tiles and their properties.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Tile {
    // overworld
    Grass,
    Path,
    Flower,
    Tree,
    Rock,
    Water,
    Bush,
    Cave,
    // dungeon
    Wall,
    Floor,
    Block,
    Locked,
    Stairs,
    // gates: they hide a cave (if a warp is there) or block a path until cleared with the right item
    /// `%` cracked rock / wall: blown open by a bomb.
    Cracked,
    /// `Y` withered thicket: burnt away by the Ember spell.
    Thicket,
    /// `O` boulder: shoved aside with the Ring of Strength.
    Boulder,
    /// `!` eye-stone: opens when struck by an arrow.
    EyeStone,
    // water travel
    /// `W` deep water: too rough to swim; cross it on the raft.
    DeepWater,
    /// `=` dock: push off onto the water from here with the raft.
    Dock,
    /// `+` door of a hut, shop or den (needs a warp).
    Hut,
}

impl Tile {
    pub fn from_char(c: char) -> Option<Tile> {
        Some(match c {
            '.' => Tile::Grass,
            ',' => Tile::Path,
            'f' => Tile::Flower,
            'T' => Tile::Tree,
            '^' => Tile::Rock,
            '~' => Tile::Water,
            'b' => Tile::Bush,
            'D' => Tile::Cave,
            '#' => Tile::Wall,
            '_' => Tile::Floor,
            'B' => Tile::Block,
            'L' => Tile::Locked,
            'S' => Tile::Stairs,
            '%' => Tile::Cracked,
            'Y' => Tile::Thicket,
            'O' => Tile::Boulder,
            '!' => Tile::EyeStone,
            'W' => Tile::DeepWater,
            '=' => Tile::Dock,
            '+' => Tile::Hut,
            _ => return None,
        })
    }

    pub fn to_char(self) -> char {
        match self {
            Tile::Grass => '.',
            Tile::Path => ',',
            Tile::Flower => 'f',
            Tile::Tree => 'T',
            Tile::Rock => '^',
            Tile::Water => '~',
            Tile::Bush => 'b',
            Tile::Cave => 'D',
            Tile::Wall => '#',
            Tile::Floor => '_',
            Tile::Block => 'B',
            Tile::Locked => 'L',
            Tile::Stairs => 'S',
            Tile::Cracked => '%',
            Tile::Thicket => 'Y',
            Tile::Boulder => 'O',
            Tile::EyeStone => '!',
            Tile::DeepWater => 'W',
            Tile::Dock => '=',
            Tile::Hut => '+',
        }
    }

    /// Blocks walking creatures.
    pub fn solid(self) -> bool {
        matches!(
            self,
            Tile::Tree
                | Tile::Rock
                | Tile::Water
                | Tile::Bush
                | Tile::Wall
                | Tile::Block
                | Tile::Locked
                | Tile::Cracked
                | Tile::Thicket
                | Tile::Boulder
                | Tile::EyeStone
                | Tile::DeepWater
        )
    }

    pub fn is_water(self) -> bool {
        matches!(self, Tile::Water | Tile::DeepWater)
    }

    /// Blocks flying creatures (bats glide over water).
    pub fn solid_for_flyer(self) -> bool {
        self.solid() && !self.is_water()
    }

    /// Blocks a swimmer wearing flippers (shallow water is open, deep water is not).
    pub fn solid_for_swimmer(self) -> bool {
        self.solid() && self != Tile::Water
    }

    /// Blocks the player riding the raft (any water is open).
    pub fn solid_for_raft(self) -> bool {
        self.solid() && !self.is_water()
    }

    /// Stepping on this tile moves you to another map.
    pub fn is_warp(self) -> bool {
        matches!(self, Tile::Cave | Tile::Stairs | Tile::Hut)
    }

    /// Obstacles that an item clears for good (remembered in the save).
    pub fn is_gate(self) -> bool {
        matches!(self, Tile::Cracked | Tile::Thicket | Tile::Boulder | Tile::EyeStone)
    }
}
