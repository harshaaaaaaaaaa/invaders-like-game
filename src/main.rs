use macroquad::prelude::*;

const PLAYER_SIZE: f32 = 24.0;
const PLAYER_SPEED: f32 = 260.0;

const ENEMY_SIZE: f32 = 18.0;
const ENEMY_SPEED_MIN: f32 = 60.0;
const ENEMY_SPEED_MAX: f32 = 120.0;

const BULLET_SPEED: f32 = 420.0;
const BULLET_TTL: f32 = 1.6;
const FIRE_COOLDOWN: f32 = 0.70;

const SCORE_PER_KILL: i32 = 10;
const ENEMY_SPAWN_RATE: f32 = 0.2;
const POWERUP_DROP_CHANCE: f32 = 0.15;
const POWERUP_DURATION: f32 = 10.0;
const POWERUP_DURATION_BONUS: f32 = 5.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum GameStatus {
    Playing,
    Died,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PowerUpType {
    SpeedBoost,
    RapidFire,
    DoubleShot,
}

impl PowerUpType {
    fn color(self) -> Color {
        match self {
            PowerUpType::SpeedBoost => GREEN,
            PowerUpType::RapidFire => ORANGE,
            PowerUpType::DoubleShot => PURPLE,
        }
    }
}

struct PowerUp {
    pos: Vec2,
    vel: Vec2,
    power_type: PowerUpType,
    size: f32,
    alive: bool,
}

impl PowerUp {
    fn new(pos: Vec2) -> Self {
        let power_types = [PowerUpType::SpeedBoost, PowerUpType::RapidFire, PowerUpType::DoubleShot];
        let power_type = power_types[rand::gen_range(0, power_types.len())];
        
        Self {
            pos,
            vel: vec2(0.0, 60.0),
            power_type,
            size: 16.0,
            alive: true,
        }
    }
    
    fn circle(&self) -> Circle {
        Circle { pos: self.pos, r: self.size * 0.5 }
    }
    
    fn update(&mut self, dt: f32) {
        self.pos += self.vel * dt;
        
        if self.pos.y > screen_height() + self.size {
            self.alive = false;
        }
    }
    
    fn draw(&self) {
        let color = self.power_type.color();
        let half_size = self.size * 0.5;
        
        let top = vec2(self.pos.x, self.pos.y - half_size);
        let right = vec2(self.pos.x + half_size, self.pos.y);
        let bottom = vec2(self.pos.x, self.pos.y + half_size);
        let left = vec2(self.pos.x - half_size, self.pos.y);
        
        draw_triangle(top, right, bottom, color);
        draw_triangle(top, bottom, left, color);
        
        draw_line(top.x, top.y, right.x, right.y, 2.0, WHITE);
        draw_line(right.x, right.y, bottom.x, bottom.y, 2.0, WHITE);
        draw_line(bottom.x, bottom.y, left.x, left.y, 2.0, WHITE);
        draw_line(left.x, left.y, top.x, top.y, 2.0, WHITE);
    }
}

#[derive(Clone, Copy)]
struct Circle {
    pos: Vec2,
    r: f32,
}

impl Circle {
    fn collides(self, other: Circle) -> bool {
        self.pos.distance_squared(other.pos) <= (self.r + other.r).powi(2)
    }
}

struct Player {
    pos: Vec2,
    size: f32,
    speed: f32,
    fire_timer: f32,
    speed_boost_timer: f32,
    speed_boost_level: i32,
    rapid_fire_timer: f32,
    rapid_fire_level: i32,
    double_shot_timer: f32,
    double_shot_level: i32,
}

impl Player {
    fn new(center: Vec2) -> Self {
        Self {
            pos: center,
            size: PLAYER_SIZE,
            speed: PLAYER_SPEED,
            fire_timer: 0.0,
            speed_boost_timer: 0.0,
            speed_boost_level: 0,
            rapid_fire_timer: 0.0,
            rapid_fire_level: 0,
            double_shot_timer: 0.0,
            double_shot_level: 0,
        }
    }
    fn circle(&self) -> Circle {
        Circle { pos: self.pos, r: self.size * 0.5 }
    }
    fn update(&mut self, dt: f32) {
        let mut dir = Vec2::ZERO;
        if is_key_down(KeyCode::Left) { dir.x -= 1.0; }
        if is_key_down(KeyCode::Right) { dir.x += 1.0; }
        if is_key_down(KeyCode::Up) { dir.y -= 1.0; }
        if is_key_down(KeyCode::Down) { dir.y += 1.0; }
        
        let current_speed = if self.speed_boost_timer > 0.0 {
            self.speed * (1.0 + 0.3 * self.speed_boost_level as f32)
        } else {
            self.speed
        };
        
        if dir != Vec2::ZERO {
            self.pos += dir.normalize() * current_speed * dt;
        }
        self.pos.x = self.pos.x.clamp(0.0, screen_width());
        self.pos.y = self.pos.y.clamp(0.0, screen_height());

        self.fire_timer = (self.fire_timer - dt).max(0.0);
        
        self.speed_boost_timer = (self.speed_boost_timer - dt).max(0.0);
        if self.speed_boost_timer <= 0.0 { self.speed_boost_level = 0; }
        
        self.rapid_fire_timer = (self.rapid_fire_timer - dt).max(0.0);
        if self.rapid_fire_timer <= 0.0 { self.rapid_fire_level = 0; }
        
        self.double_shot_timer = (self.double_shot_timer - dt).max(0.0);
        if self.double_shot_timer <= 0.0 { self.double_shot_level = 0; }
    }
    fn can_fire(&self) -> bool { 
        self.fire_timer <= 0.0
    }
    
    fn fired(&mut self) { 
        let fire_rate = if self.rapid_fire_timer > 0.0 {
            FIRE_COOLDOWN * (0.8_f32.powf(self.rapid_fire_level as f32))
        } else {
            FIRE_COOLDOWN
        };
        self.fire_timer = fire_rate;
    }
    
    fn activate_powerup(&mut self, power_type: PowerUpType) {
        match power_type {
            PowerUpType::SpeedBoost => {
                self.speed_boost_level += 1;
                self.speed_boost_timer = POWERUP_DURATION + (self.speed_boost_level - 1) as f32 * POWERUP_DURATION_BONUS;
            },
            PowerUpType::RapidFire => {
                self.rapid_fire_level += 1;
                self.rapid_fire_timer = POWERUP_DURATION + (self.rapid_fire_level - 1) as f32 * POWERUP_DURATION_BONUS;
            },
            PowerUpType::DoubleShot => {
                if self.double_shot_level < 5 {
                    self.double_shot_level += 1;
                }
                self.double_shot_timer = POWERUP_DURATION + (self.double_shot_level - 1) as f32 * POWERUP_DURATION_BONUS;
            },
        }
    }
    
    fn has_double_shot(&self) -> bool {
        self.double_shot_timer > 0.0
    }
    
    fn get_bullet_count(&self) -> i32 {
        if self.double_shot_timer > 0.0 {
            self.double_shot_level * 2
        } else {
            1
        }
    }
    fn draw(&self) {
        // draw a little “ship” triangle
        let forward = vec2(0.0, -1.0);
        let p1 = self.pos + forward * self.size;
        let p2 = self.pos + vec2(-0.6 * self.size, 0.6 * self.size);
        let p3 = self.pos + vec2(0.6 * self.size, 0.6 * self.size);
        draw_triangle(p1, p2, p3, RED);
    }
}

struct Enemy {
    pos: Vec2,
    vel: Vec2,
    size: f32,
    alive: bool,
}

impl Enemy {
    fn new() -> Self {
        let w = screen_width();
        let x = rand::gen_range(0.0, w);
        let y = -ENEMY_SIZE;
        
        let speed = rand::gen_range(ENEMY_SPEED_MIN, ENEMY_SPEED_MAX);
        let dir = vec2(0.0, 1.0);
        
        Self {
            pos: vec2(x, y),
            vel: dir * speed,
            size: ENEMY_SIZE,
            alive: true,
        }
    }
    fn circle(&self) -> Circle {
        Circle { pos: self.pos, r: self.size * 0.6 }
    }
    fn update(&mut self, dt: f32) {
        self.pos += self.vel * dt;

        if self.pos.y > screen_height() + self.size {
            self.alive = false;
        }
    }
    fn draw(&self) {
        draw_rectangle(self.pos.x - self.size/2.0, self.pos.y - self.size/2.0, self.size, self.size, BLUE);
    }
}

struct Bullet {
    pos: Vec2,
    vel: Vec2,
    ttl: f32,
    r: f32,
}

impl Bullet {
    fn new(origin: Vec2) -> Self {
        Self {
            pos: origin + vec2(0.0, -18.0),
            vel: vec2(0.0, -BULLET_SPEED),
            ttl: BULLET_TTL,
            r: 4.0,
        }
    }
    
    fn new_v_pattern(origin: Vec2, angle_offset: f32) -> Self {
        let vel = vec2(angle_offset * BULLET_SPEED * 0.3, -BULLET_SPEED);
        Self {
            pos: origin + vec2(0.0, -18.0),
            vel,
            ttl: BULLET_TTL,
            r: 4.0,
        }
    }
    fn circle(&self) -> Circle {
        Circle { pos: self.pos, r: self.r }
    }
    fn update(&mut self, dt: f32) {
        self.pos += self.vel * dt;
        self.ttl -= dt;
    }
    fn draw(&self) { draw_circle(self.pos.x, self.pos.y, self.r, YELLOW); }
    fn dead(&self) -> bool { self.ttl <= 0.0 || self.pos.y < -20.0 }
}

struct Game {
    player: Player,
    enemies: Vec<Enemy>,
    bullets: Vec<Bullet>,
    powerups: Vec<PowerUp>,
    score: i32,
    status: GameStatus,
    enemy_spawn_timer: f32,
}

impl Game {
    fn new() -> Self {
        let center = vec2(screen_width() * 0.5, screen_height() * 0.75);
        Self {
            player: Player::new(center),
            enemies: Vec::new(),
            bullets: Vec::new(),
            powerups: Vec::new(),
            score: 0,
            status: GameStatus::Playing,
            enemy_spawn_timer: 0.0,
        }
    }

    fn update(&mut self, dt: f32) {
        if self.status != GameStatus::Playing {
            if is_key_pressed(KeyCode::Enter) { *self = Game::new(); }
            return;
        }

        self.player.update(dt);

        if self.player.can_fire() {
            if self.player.has_double_shot() {
                let bullet_count = self.player.get_bullet_count();
                for i in 0..bullet_count {
                    let offset = if bullet_count == 1 {
                        0.0
                    } else {
                        let spread = 2.0;
                        let step = spread / (bullet_count - 1) as f32;
                        -spread * 0.5 + i as f32 * step
                    };
                    self.bullets.push(Bullet::new_v_pattern(self.player.pos, offset));
                }
            } else {
                self.bullets.push(Bullet::new(self.player.pos));
            }
            self.player.fired();
        }

        self.enemy_spawn_timer -= dt;
        if self.enemy_spawn_timer <= 0.0 {
            self.enemies.push(Enemy::new());
            self.enemy_spawn_timer = ENEMY_SPAWN_RATE;
        }

        for e in &mut self.enemies { if e.alive { e.update(dt); } }
        for b in &mut self.bullets { b.update(dt); }
        for p in &mut self.powerups { if p.alive { p.update(dt); } }

        // collisions: bullets vs enemies
        for e in &mut self.enemies {
            if !e.alive { continue; }
            for b in &mut self.bullets {
                if b.dead() { continue; }
                if b.circle().collides(e.circle()) {
                    e.alive = false;
                    b.ttl = 0.0;
                    self.score += SCORE_PER_KILL;
                    
                    if rand::gen_range(0.0, 1.0) < POWERUP_DROP_CHANCE {
                        self.powerups.push(PowerUp::new(e.pos));
                    }
                }
            }
        }

        // player vs enemies
        for e in &mut self.enemies {
            if e.alive && self.player.circle().collides(e.circle()) {
                self.status = GameStatus::Died;
            }
        }

        // player vs power-ups
        for p in &mut self.powerups {
            if p.alive && self.player.circle().collides(p.circle()) {
                self.player.activate_powerup(p.power_type);
                p.alive = false;
            }
        }

        self.enemies.retain(|e| e.alive);
        self.bullets.retain(|b| !b.dead());
        self.powerups.retain(|p| p.alive);

        if is_key_pressed(KeyCode::Escape) {
            std::process::exit(0);
        }
    }

    fn draw(&mut self) {
        clear_background(BLACK);

        match self.status {
            GameStatus::Playing => {},
            GameStatus::Died => {
                let msg = "Game Over! (Enter to restart)";
                let tw = measure_text(msg, None, 40, 1.0).width;
                draw_text(msg, (screen_width()-tw)/2.0, screen_height()*0.45, 40.0, WHITE);
                
                let score_msg = format!("Final Score: {}", self.score);
                let score_tw = measure_text(&score_msg, None, 32, 1.0).width;
                draw_text(&score_msg, (screen_width()-score_tw)/2.0, screen_height()*0.55, 32.0, WHITE);
            }
        }

        let hud = format!("Score: {}", self.score);
        draw_text(&hud, 12.0, 24.0, 28.0, WHITE);

        let mut hud_y = 50.0;
        if self.player.speed_boost_timer > 0.0 {
            draw_text(&format!("SPEED x{}: {:.1}s", self.player.speed_boost_level, self.player.speed_boost_timer), 12.0, hud_y, 20.0, GREEN);
            hud_y += 25.0;
        }
        if self.player.rapid_fire_timer > 0.0 {
            draw_text(&format!("RAPID x{}: {:.1}s", self.player.rapid_fire_level, self.player.rapid_fire_timer), 12.0, hud_y, 20.0, ORANGE);
            hud_y += 25.0;
        }
        if self.player.double_shot_timer > 0.0 {
            let bullet_count = self.player.get_bullet_count();
            draw_text(&format!("SHOTS x{}: {:.1}s", bullet_count, self.player.double_shot_timer), 12.0, hud_y, 20.0, PURPLE);
        }

        self.player.draw();
        for e in &self.enemies { e.draw(); }
        for b in &self.bullets { b.draw(); }
        for p in &self.powerups { p.draw(); }
    }
}

#[macroquad::main("Chicken Invader")]
async fn main() {
    let mut game = Game::new();
    loop {
        let dt = get_frame_time();
        game.update(dt);
        game.draw();
        next_frame().await;
    }
}
