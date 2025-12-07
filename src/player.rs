use raylib::prelude::*;

use crate::SCREEN_W;
use crate::SCREEN_H;

use crate::trait_drawable::Drawable;

const PLAYER_SPEED_WALK: f32 = 72.0;
const PLAYER_SPEED_RUN: f32 = 144.0;
pub const PLAYER_STAMINA_MAX: f32 = 100.0;
const PLAYER_STAMINA_DRAIN: f32 = 30.0;
const PLAYER_STAMINA_REGEN: f32 = 20.0;

pub struct Player {
    pub hitbox: Rectangle,
    velocity: Vector2,
    pub stamina: f32,
    pub is_running: bool
}

impl Player {
    pub fn new() -> Self {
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

    pub fn update(&mut self, rl: &RaylibHandle) {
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

    pub fn get_hitbox(&self) -> Rectangle {
        self.hitbox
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


