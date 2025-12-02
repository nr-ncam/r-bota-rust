use raylib::prelude::*;
use raylib::consts::KeyboardKey::*;



const SCREEN_W: i32 = 800;
const SCREEN_H: i32 = 600;
const WINDOW_TITLE: &str = "R*bota";

const PLAYER_SPEED_WALK: f32 = 72.0;
const PLAYER_SPEED_RUN: f32 = 144.0;
const PLAYER_STAMINA_MAX: f32 = 100.0;
const PLAYER_STAMINA_DRAIN: f32 = 30.0;
const PLAYER_STAMINA_REGEN: f32 = 20.0;

const TOTAL_PICKABLES: i32 = 4;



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
        self.hitbox.y - 4.0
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



struct Game {
    player: Player,
    pickables: Vec<PickableObject>
}

impl Game {
    fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Self {
        let mut game = Game {
            player: Player::new(),
            pickables: Vec::new()
        };

        game.spawn_pickables(rl, thread);

        game
    }

    fn update(&mut self, rl: &RaylibHandle) {
        self.player.update(&rl);
    }

    fn draw(&self, d: &mut RaylibDrawHandle) {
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
            obj.draw(d);
        }
    }

    fn spawn_pickables(
        &mut self, 
        rl: &mut RaylibHandle, 
        thread: &RaylibThread
    ) {
        use rand::Rng;

        let mut rng = rand::rng();

        for i in 0..TOTAL_PICKABLES {
            self.pickables.push(PickableObject::new(
                rl, 
                thread, 
                Vector2 { 
                    x: rng.random_range(0.0..(SCREEN_W - 8) as f32),
                    y: rng.random_range(0.0..(SCREEN_H - 8) as f32)
                }, 
                i
            ));
        }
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
