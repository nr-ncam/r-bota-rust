mod world;
mod worldgen;

use raylib::prelude::*;
use raylib::consts::KeyboardKey::*;
use rand::seq::SliceRandom;

use crate::world::*;
use crate::worldgen::*;



//Ye Great block of constants

//Window data
const SCREEN_W: i32 = 800;
const SCREEN_H: i32 = 600;
const WINDOW_TITLE: &str = "R*bota";

//Player constants
const PLAYER_SPEED_WALK: f32 = 72.0;
const PLAYER_SPEED_RUN: f32 = 144.0;
const PLAYER_STAMINA_MAX: f32 = 100.0;
const PLAYER_STAMINA_DRAIN: f32 = 30.0;
const PLAYER_STAMINA_REGEN: f32 = 20.0;

//Pickable constants
const TOTAL_PICKABLES: i32 = 4;

//Level constants
const TILE_SIZE: i32 = 16;
const LEVEL_TIME: f32 = 60.0;



trait Drawable {
    fn get_y(&self) -> f32;
    fn draw(&self, d: &mut RaylibDrawHandle);
}



struct Player {
    hitbox: Rectangle,
    velocity: Vector2,
    stamina: f32,
    is_running: bool
}

impl Player {
    fn new() -> Self {
        Player {
            hitbox: Rectangle {
                x:(SCREEN_W / 2) as f32, 
                y:(SCREEN_H / 2) as f32, 
                width:16.0, 
                height:16.0
            },
            velocity: Vector2::zero(),
            stamina: PLAYER_STAMINA_MAX,
            is_running: false
        }
    }

    fn update(&mut self, rl: &RaylibHandle) {
        self.velocity = Vector2::zero();

        let mut input_vec = Vector2::zero();
        if rl.is_key_down(KeyboardKey::KEY_W) { input_vec.y -= 1.0; }
        if rl.is_key_down(KeyboardKey::KEY_S) { input_vec.y += 1.0; }
        if rl.is_key_down(KeyboardKey::KEY_A) { input_vec.x -= 1.0; }
        if rl.is_key_down(KeyboardKey::KEY_D) { input_vec.x += 1.0; }

        if input_vec.length() > 0.0 {
            input_vec.normalize();
        }

        let wants_to_run = rl.is_key_down(KeyboardKey::KEY_LEFT_SHIFT);
        let can_run = wants_to_run && self.stamina > 0.0;

        let speed = if can_run {
            self.is_running = true;
            PLAYER_SPEED_RUN
        } else {
            self.is_running = false;
            PLAYER_SPEED_WALK
        };

        self.velocity = input_vec * speed;

        if can_run {
            self.stamina -= PLAYER_STAMINA_DRAIN * rl.get_frame_time();
            if self.stamina < 0.0 { self.stamina = 0.0; }
        } else if !self.is_running {
            self.stamina += PLAYER_STAMINA_REGEN * rl.get_frame_time();
            if self.stamina > PLAYER_STAMINA_MAX { self.stamina = PLAYER_STAMINA_MAX; }
        }

        self.hitbox.x += self.velocity.x * rl.get_frame_time();
        self.hitbox.y += self.velocity.y * rl.get_frame_time();
    }
}

impl Drawable for Player {
    fn get_y(&self) -> f32 {
        self.hitbox.y + 8.0
    }

    fn draw(&self, d: &mut RaylibDrawHandle) {
        //TODO: Replace with an actual sprite draw
        //preferably with animations and stuff
        d.draw_rectangle_rec(self.hitbox, Color::WHITE);
    }
}



struct PickableObject {
    hitbox: Rectangle,
    draw_data: (Texture2D, Rectangle),
    is_collected: bool
}

impl PickableObject {
    fn new(rl: &mut RaylibHandle, thread:&RaylibThread, start_pos: Vector2, sprite_offset: i32) -> Self {
        let tex = rl.load_texture(&thread, "assets/pickables8.png")
            .expect("Could not load spritesheet!");

        PickableObject {
            hitbox: Rectangle{x:start_pos.x, y:start_pos.y, width:8.0, height:8.0},
            draw_data: (
                tex, 
                Rectangle { x: 8.0*sprite_offset as f32, y: 0.0, width: 8.0, height: 8.0 }
            ),
            is_collected: false
        }
    }
}

impl Drawable for PickableObject {
    fn get_y(&self) -> f32 {
        self.hitbox.y
    }

    fn draw(&self, d: &mut RaylibDrawHandle) {
        //Do not draw if collected!1
        if self.is_collected { return; }

        d.draw_texture_pro(
            &self.draw_data.0,
            self.draw_data.1,
            self.hitbox,
            Vector2::zero(),
            0.0,
            Color::WHITE
        );
    }
}



//LEVEL DATA THAT ISNT CONSTANTS GOES HERE
#[derive(Clone, Copy, PartialEq)]
enum TileType {
    Empty,
    Grass,
    Road,
    Building
}

#[derive(PartialEq)]
struct Tile {
    rect: Rectangle,
    tile_type: TileType,
    variant: u8
}

struct Level {
    tiles: Vec<Tile>,
    tileset_texture: Texture2D,
    lv_width: f32,
    lv_height: f32
}

impl Level {
    fn new(
        rl: &mut RaylibHandle, 
        thread: &RaylibThread,
        level_img_path: &str, 
        tileset_path: &str
    ) -> Self 
    {
        let tileset_texture = rl.load_texture(thread, tileset_path)
            .expect(&format!("Failed to load tileset: {}", tileset_path));

        let tiles = Self::parse_level_image(level_img_path);

        let mut lv_img = Image::load_image(level_img_path)
            .expect("Cant load level image to check for size");

        Level { 
            tiles, 
            tileset_texture, 
            lv_width: lv_img.width() as f32 * TILE_SIZE as f32, 
            lv_height: lv_img.height() as f32 * TILE_SIZE as f32,
        }

       
    }

    fn parse_level_image(image_path: &str) -> Vec<Tile> {
        let mut img = Image::load_image(image_path)
            .expect("Failed to load level image");

        let width = img.width() as usize;
        let height = img.height() as usize;
        let mut tiles = Vec::new();

        let mut found_color:Vec<Color> = Vec::new();

        for y in 0..height {
            for x in 0..width {
                //Get the color of a pixel
                let color = img.get_color(x as i32, y as i32);

                let r = (color.r as f32 * 255.0) as u32;
                let g = (color.g as f32 * 255.0) as u32;
                let b = (color.b as f32 * 255.0) as u32;

                let rgb_color = (r << 16) | (g << 8) | b;

                if !found_color.contains(&color) {
                    found_color.push(color);
                    println!("Found new color: {:06x}", rgb_color);
                }

                //COLOR-TO-TILE
                let (tile_type, variant) = match rgb_color {
                    0x11feafd1 => (TileType::Grass, 0),
                    0x29d654ab => (TileType::Road, 0),
                    0xbbf5cb3e => (TileType::Road, 1),
                    0x7e91ffe0 => (TileType::Building, 0),
                    _ => (TileType::Empty, 0),
                };

                if tile_type != TileType::Empty {
                    tiles.push(Tile {
                        rect: Rectangle::new(
                            (x as i32 * TILE_SIZE) as f32,
                            (y as i32 * TILE_SIZE) as f32,
                            TILE_SIZE as f32,
                            TILE_SIZE as f32
                        ),
                        tile_type,
                        variant
                    });
                }
            }
        }

        println!("Level parser: Loaded {} tiles from image", tiles.len());
        tiles
    }

    fn draw(&self, d: &mut RaylibDrawHandle) {
        for tile in &self.tiles {
            let src_rect = self.tile_to_source_rect(tile);

            d.draw_texture_pro(
                &self.tileset_texture,
                src_rect,
                tile.rect,
                Vector2::zero(),
                0.0,
                Color::WHITE
            );
        }
    }

    fn tile_to_source_rect(&self, tile: &Tile) -> Rectangle {
        let (row, col) = match tile.tile_type {
            TileType::Grass => (1, tile.variant as i32),
            TileType::Road => (2, tile.variant as i32),
            TileType::Building => (3, tile.variant as i32),
            TileType::Empty => {
                return Rectangle::new(0.0, 0.0, 0.0, 0.0);
            }
        };

        Rectangle::new(
            col as f32 * TILE_SIZE as f32,
            row as f32 * TILE_SIZE as f32,
            TILE_SIZE as f32,
            TILE_SIZE as f32
        )
    }
}

#[derive(PartialEq)]
enum GameState {
    Playing,
    GameOverWin,
    GameOverLose,
}

struct Game {
    player: Player,
    pickables: Vec<PickableObject>,
    level: Level,
    camera: Camera2D,
    time_remaining: f32,
    game_state: GameState,
}

impl Game {
    fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Self {
        let mut game = Game {
            player: Player::new(),
            pickables: Vec::new(),
            level: Level::new(rl, thread, "assets/level.png", "assets/tileset.png"),
            camera: Camera2D {
                target: Vector2::new(SCREEN_W as f32 / 2.0, SCREEN_H as f32 / 2.0),
                offset: Vector2::new(SCREEN_W as f32 / 2.0, SCREEN_H as f32 / 2.0),
                rotation: 0.0,
                zoom: 2.0,
            },
            time_remaining: LEVEL_TIME,
            game_state: GameState::Playing,
        }; 

        
        game.spawn_pickables(rl, thread);

        game
    }

    fn update(&mut self, rl: &RaylibHandle) {
        if self.game_state != GameState::Playing {
            return; //Freeze upon GameOver
        }

        self.player.update(&rl);

        let target = Vector2::new(
            self.player.hitbox.x + self.player.hitbox.width / 2.0,
            self.player.hitbox.y + self.player.hitbox.height / 2.0
        );

        self.camera.target.x += (target.x - self.camera.target.x) * 0.1;
        self.camera.target.y += (target.y - self.camera.target.y) * 0.1;

        let half_view_x = (SCREEN_W as f32 / 2.0) / self.camera.zoom;
        let half_view_y = (SCREEN_H as f32 / 2.0) / self.camera.zoom;

        self.camera.target.x = self.camera.target.x.clamp(
            half_view_x,
            self.level.lv_width - half_view_x
        );
        self.camera.target.y = self.camera.target.y.clamp(
            half_view_y,
            self.level.lv_height - half_view_y
        );
        // 1. Update Timer
        self.time_remaining -= rl.get_frame_time();
        if self.time_remaining <= 0.0 {
            self.time_remaining = 0.0;
            self.game_state = GameState::GameOverLose;
        }

        // 2. Check Pickable Collection (Win Condition)
        let all_collected = self.pickables.iter().all(|p| p.is_collected);
        if all_collected {
            self.game_state = GameState::GameOverWin;
        }

        // 3. Check collisions to mark pickables as collected
        for pickable in &mut self.pickables {
            if !pickable.is_collected && pickable.hitbox.check_collision_recs(&self.player.hitbox) {
                pickable.is_collected = true;
                // Optional: Play a sound here
            }
        }
    }

    fn draw(&self, d: &mut RaylibDrawHandle) {
        //Drawing in 2d mode
        {
            let mut d2d = d.begin_mode2D(&self.camera);

            self.level.draw(&mut d2d);

            let mut draw_list: Vec<&dyn Drawable> = Vec::new();

            //Adding all the stuff that needs to be drawn
            draw_list.push(&self.player);
            for pickable in &self.pickables {
                if !pickable.is_collected {
                    draw_list.push(pickable);
                }
            }

            //Sorting by y..
            draw_list.sort_by(|a, b| a.get_y().partial_cmp(&b.get_y()).unwrap());

            //Actually drawing
            for obj in draw_list {
                obj.draw(&mut d2d);
            }
        }

        //TODO: Draw UI here
        // A) Draw Timer (top-left)
        let timer_text = format!("Time: {:.1}", self.time_remaining);
        let timer_color = if self.time_remaining < 10.0 { Color::RED } else { Color::WHITE };
        d.draw_text(&timer_text, 20, 20, 30, timer_color);

        // B) Draw Stamina Bar (top-center)
        let bar_width = 200;
        let bar_height = 20;
        let bar_x = SCREEN_W / 2 - bar_width / 2;
        let bar_y = 20;
        let fill_width = (self.player.stamina / PLAYER_STAMINA_MAX * bar_width as f32) as i32;

        // Bar background
        d.draw_rectangle(bar_x, bar_y, bar_width, bar_height, Color::DARKGRAY);
        // Bar fill
        let fill_color = if self.player.is_running { Color::RED } else { Color::GREEN };
        d.draw_rectangle(bar_x, bar_y, fill_width, bar_height, fill_color);
        // Bar outline
        d.draw_rectangle_lines(bar_x, bar_y, bar_width, bar_height, Color::WHITE);
        
        // C) Draw Game Over Text (center screen)
        match self.game_state {
            GameState::GameOverWin => {
                d.draw_text("YOU WIN!", SCREEN_W/2 - 100, SCREEN_H/2 - 20, 50, Color::GREEN);
                d.draw_text("All items collected!", SCREEN_W/2 - 150, SCREEN_H/2 + 40, 30, Color::WHITE);
            },
            GameState::GameOverLose => {
                d.draw_text("GAME OVER", SCREEN_W/2 - 150, SCREEN_H/2 - 20, 50, Color::RED);
                d.draw_text("Time's up!", SCREEN_W/2 - 80, SCREEN_H/2 + 40, 30, Color::WHITE);
            },
            _ => {} // Playing state, draw nothing extra
        }

        // Optional: Draw remaining pickables count
        let remaining = self.pickables.iter().filter(|p| !p.is_collected).count();
        d.draw_text(&format!("Items: {}", remaining), SCREEN_W - 150, 20, 30, Color::WHITE);
    }

    fn spawn_pickables(
        &mut self, 
        rl: &mut RaylibHandle, 
        thread: &RaylibThread
    ) {
        use rand::Rng;

        let mut rng = rand::rng();

        let mut used_tiles: Vec<&Tile> = Vec::new();
        let total_tiles = self.level.tiles.len() as i32;

        for i in 0..TOTAL_PICKABLES {
            let mut selected_tile: &Tile = &self.level.tiles[0];
            let mut is_road: bool = false;
            let mut is_used: bool = true;

            while !is_road || is_used {
                let random_index = rng.random_range(0..total_tiles) as usize;
                selected_tile = &self.level.tiles[random_index];

                is_road = selected_tile.tile_type == TileType::Road;
                is_used = used_tiles.contains(&selected_tile);
            }

            self.pickables.push(PickableObject::new(
                rl, thread, Vector2::new(selected_tile.rect.x + 4.0, selected_tile.rect.y + 4.0), i
            ));

            println!("Spawning a pickable at ({}, {})", selected_tile.rect.x, selected_tile.rect.y);
        }

        println!("Level is ({}, {}) pixels wide and tall", self.level.lv_width, self.level.lv_height);

    }
}



//MAIN GAME LOOP
fn main() {
    /*
    let (mut rl, thread) = raylib::init()
        .size(SCREEN_W, SCREEN_H)
        .title(WINDOW_TITLE)
        .build();
    rl.set_target_fps(60);

    let mut game = Game::new(&mut rl, &thread);
    while !rl.window_should_close() {
        game.update(&rl);
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        game.draw(&mut d);
    }
    */

    let world: World = generate_world(8675309, WorldType::Default);
    world.print_to_console();
}
