use raylib::prelude::*;

pub trait Drawable {
    fn get_y(&self) -> f32;
    fn draw(&self, d: &mut RaylibDrawHandle);
}


