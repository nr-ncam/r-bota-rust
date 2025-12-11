use raylib::prelude::*;
use rand::{rng, Rng, SeedableRng};
use rand::rngs::StdRng;

use crate::world::*;

struct Drunkard {
    x: i32,
    y: i32,
    turn_chance: f32,
    room_chance: f32,
    prev_dir: i8,
}

impl Drunkard {
    pub fn new(x: i32, y: i32, turn_chance: f32, room_chance: f32) -> Self {
        let mut rng = rng();
        Drunkard { 
            x, 
            y,
            turn_chance,
            room_chance,
            prev_dir: rng.random_range(0..4) as i8 //well we need SOME initial direction..
        }
    }

    pub fn step(&mut self, rng: &mut StdRng, tiles: &mut Vec<Tile>, config: &WorldGenConfig) {
        let new_dir: i8 = rng.random_range(0..4);
        let do_turn = rng.random_bool(self.turn_chance as f64);

        // Basically if the chance does roll we turn. If not, keep going in the same direction
        // Technically even if we do roll to turn there's still a 1/4 chance to go in the same
        // direction anyway. Nobody will ever know.
        let move_dir = if do_turn {
            new_dir
        } else {
            self.prev_dir
        };

        // Ok now we actually move
        // 0 = right
        // 1 = down
        // 2 = left
        // 3 = up
        match move_dir {
            0 => self.x += 1,
            1 => self.y += 1,
            2 => self.x -= 1,
            3 => self.y -= 1,
            _ => println!("wtf we somehow rolled a {} for move direction", move_dir)
        }

        self.x = self.x.clamp(1, config.width as i32 - 2);
        self.y = self.y.clamp(1, config.height as i32 - 2);

        self.carve_tile(rng, tiles, config);

        self.prev_dir = move_dir;
    }

    fn carve_tile(&self, rng: &mut StdRng, tiles: &mut Vec<Tile>, config: &WorldGenConfig) {
        let spawn_room = rng.random_bool(self.room_chance as f64);

        if !spawn_room {
            let tile_index = (self.y * config.width as i32 + self.x) as usize;

            tiles[tile_index].tile_type = TileType::Floor;
        } else {
            let start_carve_x = self.x - (config.room_radius / 2);
            let start_carve_y = self.y - (config.room_radius / 2);

            for y in start_carve_y..start_carve_y+config.room_radius {
                for x in start_carve_x..start_carve_x+config.room_radius 
                {
                    // Checking whether the room is about to cut through the border
                    let x_bound_check = (x <= 1) || (x >= config.width as i32 - 1);
                    let y_bound_check = (y <= 1) || (y >= config.height as i32 - 1);

                    if x_bound_check || y_bound_check {
                        continue;
                    }

                    let tile_index = (y * config.width as i32 + x) as usize;

                    tiles[tile_index].tile_type = TileType::Floor;
                }
            }
        }
    }
}

pub fn generate_world (
    input_seed: i64,
    world_type: WorldType 
) -> World 
{
    // Setting up the random generator with a seed
    let mut random = StdRng::seed_from_u64(input_seed as u64);
    let config = world_type.config();

    // Actual generating happening
    let mut tiles = base_map(&mut random, &config); 

    // And now, we return the generated world
    let world = World::new(
        config.width, 
        config.height, 
        tiles
    );
    world
}

fn base_map(rng: &mut StdRng, config: &WorldGenConfig) -> Vec<Tile> {
    let mut generated_tiles: Vec<Tile> = Vec::new();

    // Filling the map with walls by default
    for y in 0..config.height 
    {
        for x in 0..config.width 
        {
            generated_tiles.push(
                Tile::new (
                    TileType::Wall,
                    TileBiome::Unset
                )
            );
        }
    }

    // Carving the passages through drunks!
    let drunkards: Vec<Drunkard> = Vec::new();

    // Get a random spawn position for all the drunkards..
    let spawn_x = rng.random_range(config.width/4..3*config.width/4) as i32;
    let spawn_y = rng.random_range(config.height/4..3*config.height/4) as i32;

    // ..and then spawn them near that point
    for _ in 0..config.drunk_amount {
        let mut drunkard = Drunkard::new(
            spawn_x + rng.random_range(-config.drunk_spawn_radius..config.drunk_spawn_radius),
            spawn_y + rng.random_range(-config.drunk_spawn_radius..config.drunk_spawn_radius),
            config.drunk_turning_chance,
            config.room_chance
        );

        for _ in 0..config.drunk_steps {
            drunkard.step(rng, &mut generated_tiles, config);
        }
    }

    generated_tiles
}
