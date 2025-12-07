use raylib::prelude::*;

//Level constants
const TILE_SIZE: i32 = 16;
pub const LEVEL_TIME: f32 = 60.0;

//LEVEL DATA THAT ISNT CONSTANTS GOES HERE
#[derive(Clone, Copy, PartialEq)]
pub enum TileType {
    Empty,
    Grass,
    Road,
    Building
}

#[derive(PartialEq)]
pub struct Tile {
    pub rect: Rectangle,
    pub tile_type: TileType,
    variant: u8
}

pub struct Level {
    pub tiles: Vec<Tile>,
    tileset_texture: Texture2D,
    pub lv_width: f32,
    pub lv_height: f32
}

impl Level {
    pub fn new( rl: &mut RaylibHandle, 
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

    pub fn draw(&self, d: &mut RaylibDrawHandle) {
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


