use std::fmt;

use raylib::prelude::*;

const TILE_SIZE: i32 = 16;

pub enum TileType {
    Wall,
    Floor,
}

pub enum TileBiome {
    Unset,
    City,
    Playground
}

pub struct Tile {
    pub tile_type: TileType,
    biome: TileBiome,
}

impl Tile {
    pub fn new(tile_type:TileType, biome:TileBiome) -> Self { 
        Tile {
            tile_type,
            biome
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let symbol = match self.tile_type {
            TileType::Wall => '#',
            TileType::Floor => '.',
        };
        write!(f, "{}", symbol)
    }
}



pub struct WorldGenConfig {
    pub display_name: &'static str,
    pub description: &'static str,
    pub width: usize,
    pub height: usize,
    pub drunk_amount: usize,
    pub drunk_steps: usize,
    pub drunk_turning_chance: f32,
    pub drunk_spawn_radius: i32,
    pub room_chance: f32,
    pub room_radius: i32,
}

pub enum WorldType {
    Default,
}

impl WorldType {
    pub fn config(self) -> WorldGenConfig {
        match self {
            WorldType::Default => WorldGenConfig {
                display_name: "Default",
                description: "A balanced map. Can never go wrong with this one",
                width: 30,
                height: 25,
                drunk_amount: 4,
                drunk_steps: 240,
                drunk_turning_chance: 0.4, // 40% to turn, 60% to go in the same direction
                drunk_spawn_radius: 6,
                room_chance: 0.12,
                room_radius: 3,
            }
        }
    }
}

pub struct World {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
}

impl World {
    pub fn new(width: usize, height: usize, tiles: Vec<Tile>) -> Self {
        World {
            width,
            height,
            tiles
        }
    }

    pub fn to_ascii_table(&self) -> String {
        self.tiles
            .chunks(self.width)
            .map(|row| {
                row.iter()
                    .map(|tile| tile.to_string())
                    .collect::<String>()
            })
            .collect::<Vec<String>>()
            .join("\n")
    }

    pub fn print_to_console(&self) {
        println!("{}", self.to_ascii_table());
    }
}
