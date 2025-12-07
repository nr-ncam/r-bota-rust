use raylib::prelude::*;

use crate::trait_drawable::Drawable;

//Pickable constants
pub const TOTAL_PICKABLES: i32 = 4;

pub struct PickableObject {
    pub hitbox: Rectangle,
    draw_data: (Texture2D, Rectangle),
    pub is_collected: bool
}

impl PickableObject {
    pub fn new(rl: &mut RaylibHandle, thread:&RaylibThread, start_pos: Vector2, sprite_offset: i32) -> Self {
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


