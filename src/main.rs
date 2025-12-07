mod player;
mod level;
mod trait_drawable;
mod pickable;



use raylib::prelude::*;
use raylib::consts::KeyboardKey::*;
use rand::seq::SliceRandom;

use player::Player;
use player::PLAYER_STAMINA_MAX;

use level::Level;
use level::LEVEL_TIME;
use level::Tile;
use level::TileType;

use trait_drawable::Drawable;

use pickable::PickableObject;
use pickable::TOTAL_PICKABLES;



//Window data
const SCREEN_W: i32 = 800;
const SCREEN_H: i32 = 600;
const WINDOW_TITLE: &str = "R*bota";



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
            self.player.get_hitbox().x + self.player.get_hitbox().width / 2.0,
            self.player.get_hitbox().y + self.player.get_hitbox().height / 2.0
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
            if !pickable.is_collected && pickable.hitbox.check_collision_recs(&self.player.get_hitbox()) {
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
}
