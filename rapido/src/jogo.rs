//! Cópia das regras do jogo que mexem na física: peças, personagens, projéteis, trabuco e a
//! parte de `Game` que decide o fim do castelo. Mesma regra de `fisica.rs`: repetir o jogo conta
//! por conta. Os nomes originais (classes do pacote `core`) estão nos comentários.

use crate::fisica::*;
use crate::materiais::*;

pub const DEG2RAD: f64 = 0.017453277;
pub const RAD2DEG: f64 = 57.2958279;

// Extra.tipo
pub const PURO: u8 = 0;
pub const BLOCO_T: u8 = 1;
pub const PERSONAGEM: u8 = 2;
pub const PROJETIL: u8 = 3;

/// Projéteis, na ordem de ProjectileMaterial.projectiles.
pub const PROJETEIS: [&str; 16] =
    ["rw", "rwc", "rs", "rsc", "ri", "ric", "rb", "rbc", "rfb", "rpb", "rrb", "rf", "rl", "rr", "ra", "rp"];
pub const P_WOOD: u16 = 0;
pub const P_WOOD_C: u16 = 1;
pub const P_STONE: u16 = 2;
pub const P_STONE_C: u16 = 3;
pub const P_IRON: u16 = 4;
pub const P_IRON_C: u16 = 5;
pub const P_BOMB: u16 = 6;
pub const P_BOMB_C: u16 = 7;
pub const P_FUSE: u16 = 8;
pub const P_PARA: u16 = 9;
pub const P_REMOTE: u16 = 10;
pub const P_FIRE: u16 = 11;
pub const P_LIGHT: u16 = 12;
pub const P_FREEZE: u16 = 13;
pub const P_ACID: u16 = 14;
pub const P_PORTAL: u16 = 15;
pub const PERSONAGENS: [&str; 9] = ["king", "queen", "prince", "princess", "knight", "guard", "wizard", "jester", "peasant"];

/// O que o jogo guarda a mais em cada corpo (GameBlock, Character, Projectile).
#[derive(Clone, Default, Debug)]
pub struct Extra {
    pub tipo: u8,
    /// Bloco: posição em MATERIAIS. Personagem: posição em PERSONAGENS. Projétil: posição em PROJETEIS.
    pub mat: u16,
    pub max_life: i32,
    pub life: i32,
    pub cracked: u32,
    pub morto: bool,
    pub fogo: bool,
    pub derrete: bool,
    pub eletrico: bool,
    pub gelo: bool,
    pub timer: i32,
    pub frame: u32,
    pub prev_vel: f64,
    pub prev_ang_vel: f64,
    pub tocando: Vec<u32>,
    // projétil
    pub prev_v: V,
    pub lancado: bool,
    pub colidiu: bool,
    pub clicou: bool,
    pub cntr: u32,
    pub massa: f64,
    pub paraquedas: u32,
}

pub const STARTING: u8 = 0;
pub const PLAYING: u8 = 1;
pub const END: u8 = 2;
pub const LOADED: u8 = 0;
pub const LAUNCHING: u8 = 1;
pub const RELEASED: u8 = 2;

#[derive(Clone, Copy, Default, Debug)]
pub struct Tween {
    pub ativo: bool,
    pub espera: i32,
    pub t: i32,
    pub dur: i32,
    pub de: [f64; 3],
    pub para: [f64; 3],
    pub com_zoom: bool,
}

#[derive(Clone, Default)]
pub struct Jogo {
    pub frame: u32,
    pub estado: u8,
    pub shots: i32,
    pub mortos: i32,
    pub total: i32,
    pub blocks: Vec<u32>,
    pub projectiles: Vec<u32>,
    pub largura: f64,
    pub altura: f64,
    pub cur_proj: u16,
    /// startDelay: 1 ao chegar do mapa, 0 ao reiniciar com R
    pub atraso: f64,
    /// terrainOffset: onde começa o terreno do castelo
    pub terreno: f64,
    // trabuco
    pub tx: f64,
    pub ty: f64,
    pub braco: u32,
    pub peso: u32,
    pub carregado: u32,
    pub junta_proj: u32,
    pub proj_mat: u16,
    pub testado: u8,
    pub tprev: u8,
    /// _armSprite.x/y em twips (1/20 de pixel), como o Flash guarda.
    pub braco_tx: i32,
    pub braco_ty: i32,
    // câmera (world.cameraX, cameraY, cameraZoom)
    pub cam: [f64; 3],
    pub tween: Tween,
    /// Estado de Math.random (AvmRng.u_value do Ruffle).
    pub sorteio: u32,
    /// ParticleEngine._seedCntr: a cada 30 quadros o motor de partículas pede um sorteio novo.
    pub seed_cntr: u32,
    /// A classe Random das partículas já rodou a primeira vez? (a primeira vez gasta um sorteio a mais)
    pub random_ini: bool,
    /// Random.seed das partículas.
    pub pseed: u32,
    /// Quadros do jogo em que morreu cada personagem (para relatório).
    pub mortes: Vec<u32>,
    /// Quadro (contado em `frame`) em que a partida passou a "ended"; 0 se ainda não.
    pub fim: u32,
    /// Verdadeiro se aconteceu algo que o rápido ainda não copia igual (partículas, poção secreta).
    pub inexato: bool,
}

/// Number → int do ActionScript (ToInt32).
pub fn to_i32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let t = x.trunc();
    if t.abs() < 2147483648.0 { t as i32 } else { (t.rem_euclid(4294967296.0)) as u32 as i32 }
}
/// Math.min do ActionScript: NaN se algum for NaN.
fn as_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else if a < b { a } else { b }
}
/// DisplayObject.x = valor; depois ler de volta (o Ruffle guarda em twips, cortando).
pub fn twips(px: f64) -> i32 {
    (px * 20.0) as i32
}
pub fn px(t: i32) -> f64 {
    t as f64 / 20.0
}
fn mag2(q: V) -> f64 {
    q.x * q.x + q.y * q.y
}
fn distance2(a: f64, b: f64, c: f64, d: f64) -> f64 {
    let l5 = a - c;
    let l6 = b - d;
    l5 * l5 + l6 * l6
}

impl Sim {
    fn flags(&self, c: u32) -> u16 {
        let e = &self.corpos[c as usize].jogo;
        if e.tipo == BLOCO_T { MATERIAIS[e.mat as usize].1 } else { 0 }
    }
    fn nome_mat(&self, c: u32) -> &'static str {
        let e = &self.corpos[c as usize].jogo;
        match e.tipo {
            BLOCO_T => MATERIAIS[e.mat as usize].0,
            PERSONAGEM => PERSONAGENS[e.mat as usize],
            PROJETIL => PROJETEIS[e.mat as usize],
            _ => "",
        }
    }
    fn eh_lapide(&self, c: u32) -> bool {
        self.corpos[c as usize].jogo.tipo == BLOCO_T && self.nome_mat(c) == "ph"
    }
    fn eh_gameblock(&self, c: u32) -> bool {
        matches!(self.corpos[c as usize].jogo.tipo, BLOCO_T | PERSONAGEM)
    }

    // ------------------------------------------------------------ sorteio (Math.random do Ruffle)

    /// Math.random()
    pub fn random(&mut self) -> f64 {
        const C1: i32 = 1376312589;
        const C2: i32 = 789221;
        const C3: i32 = 15731;
        const MAX: i32 = 0x7FFFFFFF;
        let u = &mut self.jogo.sorteio;
        assert!(*u != 0, "sorteio ainda não iniciado");
        if *u & 1 != 0 {
            *u = (*u >> 1) ^ 0x48000000;
        } else {
            *u >>= 1;
        }
        let mut s = (*u as i32).wrapping_mul(71);
        s = ((s << 13) ^ s).wrapping_sub(s >> 21);
        let mut r = s.wrapping_mul(s);
        r = r.wrapping_mul(C3);
        r = r.wrapping_add(C2);
        r = r.wrapping_mul(s);
        r = r.wrapping_add(C1);
        r &= MAX;
        r = r.wrapping_add(s);
        r = ((r << 13) ^ r).wrapping_sub(r >> 21);
        ((r & MAX) as f64) / (0x7FFFFFFFu32 as f64 + 1.0)
    }
    /// MathEx.randRangeInt(a, b)
    pub fn rand_range_int(&mut self, a: i32, b: i32) -> i32 {
        to_i32(a as f64 + self.random() * (b + 1 - a) as f64)
    }

    // ------------------------------------------------------------ avisos da física

    pub fn on_wake(&mut self, c: u32) {
        match self.corpos[c as usize].ao_acordar {
            1 | 2 => {
                // Trebuchet.handleArmWake / handleBallastWake
                if self.jogo.testado != LOADED {
                    return;
                }
                if !self.rotation_locked(c) {
                    self.set_rotation_locked(c, true);
                }
                self.sleep(c);
            }
            3 => {
                // handleProjectileWake
                if self.jogo.carregado == NIL || self.jogo.testado != LOADED {
                    return;
                }
                self.sleep(self.jogo.carregado);
            }
            _ => {}
        }
    }
    pub fn on_sleep(&mut self, c: u32) {
        let e = &self.corpos[c as usize].jogo;
        if matches!(e.tipo, BLOCO_T | PERSONAGEM) && (e.fogo || e.derrete || e.eletrico || e.gelo) {
            self.wake(c, self.stamp);
        }
    }
    pub fn on_pre_step(&mut self, c: u32) {
        let b = &mut self.corpos[c as usize];
        match b.jogo.tipo {
            BLOCO_T | PERSONAGEM => {
                b.jogo.prev_vel = mag2(b.v);
                b.jogo.prev_ang_vel = b.w;
            }
            PROJETIL => {
                b.jogo.prev_vel = mag2(b.v);
                b.jogo.prev_v = b.v;
                if b.jogo.mat == P_FUSE && b.jogo.lancado {
                    b.jogo.cntr += 1;
                    if b.jogo.cntr >= 280 {
                        self.proj_explode(c);
                        self.corpos[c as usize].jogo.cntr = 0;
                    }
                } else if b.jogo.mat == P_PARA && b.jogo.clicou && b.jogo.paraquedas != NIL {
                    b.p.y += 2.0;
                    let j = b.jogo.paraquedas;
                    self.juntas[j as usize].anchr1.y += 2.0;
                }
            }
            _ => {}
        }
    }
    pub fn on_post_physics_step(&mut self, c: u32) {
        let b = &self.corpos[c as usize];
        if b.jogo.tipo == PROJETIL && b.jogo.mat == P_PARA && b.jogo.clicou && b.jogo.paraquedas != NIL {
            let an = self.juntas[b.jogo.paraquedas as usize].anchr1;
            let l2 = (b.p.y - an.y).atan2(b.p.x - an.x) * RAD2DEG;
            self.set_angle(c, (l2 - 90.0) * DEG2RAD);
        }
    }
    pub fn on_post_step(&mut self, c: u32) {
        match self.corpos[c as usize].jogo.tipo {
            BLOCO_T => {
                let e = &mut self.corpos[c as usize].jogo;
                e.frame = e.frame.wrapping_add(1);
                e.timer -= 1;
                if e.timer < 0 {
                    e.timer = 0;
                }
                if e.fogo && e.frame % 30 == 0 {
                    e.life -= 10;
                    self.spread(c, 0);
                }
                let e = &mut self.corpos[c as usize].jogo;
                if e.derrete && e.frame % 30 == 0 {
                    e.life -= 10;
                    self.spread_acid(c);
                }
                let e = &mut self.corpos[c as usize].jogo;
                if e.eletrico && e.frame % 2 == 0 {
                    if e.timer > 30 {
                        self.spread(c, 1);
                    }
                    let e = &mut self.corpos[c as usize].jogo;
                    if e.timer == 0 {
                        e.eletrico = false;
                        return;
                    }
                    self.rand_range_int(0, 2);
                }
                if self.corpos[c as usize].jogo.life <= 0 || self.corpos[c as usize].p.x <= self.jogo.tx + 200.0 {
                    self.bloco_kill(c);
                }
            }
            PERSONAGEM => {
                let e = &mut self.corpos[c as usize].jogo;
                e.frame = e.frame.wrapping_add(1);
                e.timer -= 1;
                if e.timer < 0 {
                    e.timer = 0;
                }
                if e.fogo && e.frame % 30 == 0 {
                    e.life -= 5;
                    self.spread(c, 0);
                }
                let e = &mut self.corpos[c as usize].jogo;
                if e.derrete && e.frame % 30 == 0 {
                    e.life -= 5;
                    self.spread_acid(c);
                }
                let e = &mut self.corpos[c as usize].jogo;
                if e.eletrico && e.frame % 2 == 0 {
                    if e.timer <= 0 {
                        self.pers_kill(c);
                    } else {
                        self.spread(c, 1);
                    }
                }
                if self.corpos[c as usize].jogo.life <= 0 {
                    self.pers_kill(c);
                }
            }
            _ => {}
        }
    }

    pub fn on_collision(&mut self, c: u32, p1: u32) {
        if !self.eh_gameblock(c) {
            return;
        }
        if self.corpos[c as usize].jogo.frame % 10 == 0 && self.eh_gameblock(p1) {
            let t = &mut self.corpos[c as usize].jogo.tocando;
            if !t.contains(&p1) {
                t.push(p1);
            }
        }
    }
    pub fn on_end_collision(&mut self, c: u32, p1: u32) {
        if !self.eh_gameblock(c) {
            return;
        }
        if self.eh_gameblock(p1) {
            let t = &mut self.corpos[c as usize].jogo.tocando;
            if let Some(k) = t.iter().position(|&x| x == p1) {
                t.remove(k);
            }
        }
    }
    pub fn on_start_collision(&mut self, c: u32, p1: u32) {
        match self.corpos[c as usize].jogo.tipo {
            BLOCO_T => self.bloco_start(c, p1),
            PERSONAGEM => self.pers_start(c, p1),
            PROJETIL => self.proj_start(c, p1),
            _ => {}
        }
    }
    fn eh_mago(mat: u16) -> bool {
        matches!(mat, P_FIRE | P_FREEZE | P_LIGHT | P_ACID | P_PORTAL)
    }

    /// GameBlock.onStartCollision
    fn bloco_start(&mut self, c: u32, p1: u32) {
        let t1 = self.corpos[p1 as usize].jogo.tipo;
        if t1 == PURO {
            return;
        }
        if t1 == BLOCO_T || t1 == PERSONAGEM {
            if !self.corpos[c as usize].jogo.tocando.contains(&p1) {
                self.corpos[c as usize].jogo.tocando.push(p1);
                // som de impacto: gasta um sorteio se a peça for de madeira, pedra ou ferro
                if self.flags(c) & (MADEIRA | PEDRA | FERRO) != 0 {
                    self.rand_range_int(0, 2);
                }
            }
        }
        if t1 == PROJETIL {
            if Self::eh_mago(self.corpos[p1 as usize].jogo.mat) {
                let b = &mut self.corpos[c as usize];
                b.w = b.jogo.prev_ang_vel;
                let k = b.jogo.prev_vel.sqrt();
                b.v.x *= k;
                b.v.y *= k;
                return;
            }
            self.handle_projectile_collision(c, p1);
        }
        let e = &mut self.corpos[c as usize].jogo;
        if e.max_life == i32::MAX {
            return;
        }
        // rachaduras: só enfeite, mas o nível fica guardado
        if !e.gelo && !e.fogo && !e.derrete {
            let (l, m) = (e.life as f64, e.max_life as f64);
            let f = MATERIAIS[e.mat as usize].1;
            if f & (MADEIRA | PEDRA) != 0 {
                if l <= m * 0.6 && l > m * 0.3 && e.cracked < 1 {
                    e.cracked = 1;
                } else if l <= m * 0.3 && e.cracked < 2 {
                    e.cracked = 2;
                }
            }
        }
    }
    /// GameBlock.handleProjectileCollision
    fn handle_projectile_collision(&mut self, c: u32, p1: u32) {
        let (pv, pprev) = (self.corpos[p1 as usize].v, self.corpos[p1 as usize].jogo.prev_vel);
        let b = &mut self.corpos[c as usize];
        if b.jogo.gelo {
            b.jogo.life = 0;
            return;
        }
        if b.jogo.max_life == i32::MAX {
            return;
        }
        let l2 = as_min(1.0, (mag2(b.v) - b.jogo.prev_vel).abs() / 100000.0);
        let l3 = as_min(1.0, (mag2(pv) - pprev).abs() / 1000000.0);
        b.jogo.life = to_i32(b.jogo.life as f64 - 100.0 * ((l2 + l3) / 2.0));
    }
    /// Character.onStartCollision
    fn pers_start(&mut self, c: u32, p1: u32) {
        let t1 = self.corpos[p1 as usize].jogo.tipo;
        if t1 == PURO {
            return;
        }
        if t1 == PROJETIL && !Self::eh_mago(self.corpos[p1 as usize].jogo.mat) {
            self.handle_projectile_collision(c, p1);
        } else if t1 == BLOCO_T || t1 == PERSONAGEM {
            // handleGameBlockCollistion
            let (pv, pprev) = (self.corpos[p1 as usize].v, self.corpos[p1 as usize].jogo.prev_vel);
            let b = &mut self.corpos[c as usize];
            let l2 = as_min(1.0, (mag2(b.v) - b.jogo.prev_vel).abs() / 100000.0);
            let l3 = as_min(1.0, (mag2(pv) - pprev).abs() / 1000000.0);
            let mut l4 = (l2 + l3) / 2.0;
            if l4 < 0.1 {
                l4 = 0.1;
            }
            if b.a < 5.0 * DEG2RAD && b.a > -5.0 * DEG2RAD && l4 < 0.3 {
                b.jogo.life = to_i32(b.jogo.life as f64 - 5.0 * l4);
            } else {
                b.jogo.life = to_i32(b.jogo.life as f64 - 200.0 * l4);
            }
        } else {
            let b = &mut self.corpos[c as usize];
            let l2 = as_min(1.0, (mag2(b.v) - b.jogo.prev_vel).abs() / 100000.0);
            let mut l3 = l2;
            if l3 < 0.1 {
                l3 = 0.1;
            }
            if l3 > 0.3 {
                b.jogo.life = to_i32(b.jogo.life as f64 - 200.0 * l3);
            }
        }
        if t1 == BLOCO_T || t1 == PERSONAGEM {
            let t = &mut self.corpos[c as usize].jogo.tocando;
            if !t.contains(&p1) {
                t.push(p1);
            }
        }
    }
    /// Projectile.onStartCollision
    fn proj_start(&mut self, c: u32, p1: u32) {
        if p1 == self.jogo.braco || p1 == self.jogo.peso {
            return;
        }
        let t1 = self.corpos[p1 as usize].jogo.tipo;
        let mat = self.corpos[c as usize].jogo.mat;
        if t1 == PROJETIL && self.corpos[p1 as usize].jogo.mat == mat {
            return;
        }
        if t1 == BLOCO_T || t1 == PERSONAGEM {
            if self.corpos[p1 as usize].jogo.gelo {
                let b = &mut self.corpos[c as usize];
                b.v = b.jogo.prev_v;
            }
            if matches!(mat, P_WOOD | P_STONE | P_IRON) {
                self.rand_range_int(0, 2);
            }
        } else {
            self.rand_range_int(0, 2);
        }
        if self.corpos[c as usize].p.x > self.jogo.tx + 200.0 {
            self.corpos[c as usize].jogo.colidiu = true;
        }
        if matches!(mat, P_BOMB | P_PARA | P_FIRE | P_FREEZE | P_LIGHT | P_ACID | P_PORTAL) && self.corpos[c as usize].jogo.colidiu {
            self.proj_explode(c);
        }
    }

    // ------------------------------------------------------------ efeitos

    /// spreadFire (qual=0) / spreadElectricity (qual=1)
    fn spread(&mut self, c: u32, qual: u8) {
        let mut k = 0;
        while k < self.corpos[c as usize].jogo.tocando.len() {
            let o = self.corpos[c as usize].jogo.tocando[k];
            if qual == 0 {
                self.burn(o);
            } else {
                self.electrocute(o);
            }
            k += 1;
        }
    }
    /// RigidBody.getAABB → (l, b, r, t)
    fn get_aabb(&self, c: u32) -> (f64, f64, f64, f64) {
        let (mut l1, mut l2, mut l3, mut l4) = (f64::MAX, 5e-324, f64::MAX, 5e-324);
        for &f in &self.corpos[c as usize].formas {
            let f = &self.formas[f as usize];
            if f.l < l1 {
                l1 = f.l;
            }
            if f.r > l2 {
                l2 = f.r;
            }
            if f.t < l3 {
                l3 = f.t;
            }
            if f.b > l4 {
                l4 = f.b;
            }
        }
        (l1, l4, l2, l3)
    }
    fn spread_acid(&mut self, c: u32) {
        let mut k = 0;
        while k < self.corpos[c as usize].jogo.tocando.len() {
            let o = self.corpos[c as usize].jogo.tocando[k];
            let l2 = self.get_aabb(c);
            let l3 = self.get_aabb(o);
            if l2.1 <= l3.3 + 5.0 {
                self.acid_melt(o);
            }
            k += 1;
        }
    }
    fn remove_effects(e: &mut Extra) {
        e.derrete = false;
        e.fogo = false;
        e.gelo = false;
        e.eletrico = false;
    }
    fn burn(&mut self, c: u32) {
        let lapide = self.eh_lapide(c);
        let nome = self.nome_mat(c);
        let fl = self.flags(c);
        let e = &mut self.corpos[c as usize].jogo;
        if e.tipo == PERSONAGEM {
            if e.fogo {
                return;
            }
            if e.gelo {
                e.gelo = false;
                return;
            }
            self.particulas("fogo personagem");
            self.corpos[c as usize].jogo.fogo = true;
        } else {
            if e.fogo || lapide {
                return;
            }
            Self::remove_effects(e);
            let queima = !matches!(nome, "bwn" | "bsn" | "bin") && fl & MADEIRA != 0;
            if !queima {
                return;
            }
            e.fogo = true;
            e.frame = 1;
            self.particulas("fogo bloco");
        }
    }
    fn freeze(&mut self, c: u32) {
        let lapide = self.eh_lapide(c);
        let e = &mut self.corpos[c as usize].jogo;
        if e.tipo == PERSONAGEM {
            e.gelo = true;
        } else {
            if e.gelo || lapide {
                return;
            }
            Self::remove_effects(e);
            e.gelo = true;
            e.life = 10;
        }
    }
    fn electrocute(&mut self, c: u32) {
        let lapide = self.eh_lapide(c);
        let fl = self.flags(c);
        let e = &mut self.corpos[c as usize].jogo;
        if e.tipo == PERSONAGEM {
            if e.eletrico {
                return;
            }
            e.eletrico = true;
            e.timer = 30;
        } else {
            if e.eletrico || e.gelo || lapide {
                return;
            }
            if fl & FERRO == 0 {
                return;
            }
            e.eletrico = true;
            e.timer = 60;
            e.frame = 1;
            self.rand_range_int(0, 2);
        }
    }
    fn acid_melt(&mut self, c: u32) {
        let lapide = self.eh_lapide(c);
        let e = &mut self.corpos[c as usize].jogo;
        if e.tipo == PERSONAGEM {
            if e.derrete {
                return;
            }
            if e.gelo {
                e.gelo = false;
            }
            e.derrete = true;
            self.particulas("ácido personagem");
        } else {
            if e.derrete || lapide {
                return;
            }
            Self::remove_effects(e);
            e.derrete = true;
            e.frame = 1;
            if e.life > 100 {
                e.life = 100;
            }
            self.particulas("ácido bloco");
        }
    }
    /// As partículas do jogo gastam sorteios. Ainda não copiadas: marca que o resultado deixou de ser exato.
    fn particulas(&mut self, _o_que: &'static str) {
        self.jogo.inexato = true;
    }

    /// GameBlock.blowup
    fn blowup(&mut self, c: u32, p1: f64) {
        let e = &mut self.corpos[c as usize].jogo;
        if e.gelo {
            e.life = 0;
        } else {
            e.life = to_i32(e.life as f64 - 150.0 * p1);
        }
        if self.corpos[c as usize].dorme {
            self.wake(c, self.stamp);
        }
    }
    /// Forces.inverseSqrAttractor
    fn inverse_sqr_attractor(&mut self, c: u32, p2: V, p3: f64) {
        let p = self.corpos[c as usize].p;
        let mut l4 = v(p2.x - p.x, p2.y - p.y);
        let mut l5 = (l4.x * l4.x + l4.y * l4.y).sqrt();
        if l5 == 0.0 {
            l5 = 0.0001;
        }
        let k = 1.0 / l5;
        l4.x *= k;
        l4.y *= k;
        let k = p3 / (l5 / 100.0);
        l4.x *= k;
        l4.y *= k;
        self.apply_forces(c, l4, V::default());
    }
    /// Game.explode(ponto, raio, força)
    fn explode(&mut self, p1: V, p2: f64, p3: f64) {
        let mut l6 = 0;
        while l6 < self.jogo.blocks.len() {
            let l5 = self.jogo.blocks[l6];
            if self.is_body_within_circle(l5, p1, p2) {
                let l7 = p2 * p2;
                let p = self.corpos[l5 as usize].p;
                let l8 = distance2(p1.x, p1.y, p.x, p.y);
                let mut l9 = l8 / l7;
                if l8 <= l7 {
                    l9 = 1.0 - l9;
                } else {
                    l9 = 0.05;
                }
                self.blowup(l5, l9);
                self.inverse_sqr_attractor(l5, p1, -p3 * l9);
            }
            l6 += 1;
        }
    }
    /// Game.burn / freeze / electrocute / acidMelt (qual = 0, 1, 2, 3)
    fn em_volta(&mut self, p1: V, p2: f64, qual: u8) {
        let mut l6 = 0;
        while l6 < self.jogo.blocks.len() {
            let l4 = self.jogo.blocks[l6];
            if self.is_body_within_circle(l4, p1, p2) {
                match qual {
                    0 => self.burn(l4),
                    1 => self.freeze(l4),
                    2 => self.electrocute(l4),
                    _ => self.acid_melt(l4),
                }
            }
            l6 += 1;
        }
    }

    // ------------------------------------------------------------ morte e remoção

    /// GameBlock.kill
    fn bloco_kill(&mut self, c: u32) {
        let nome = self.nome_mat(c);
        let fl = self.flags(c);
        let e = &mut self.corpos[c as usize].jogo;
        if e.morto || nome == "ph" {
            return;
        }
        e.morto = true;
        let p = self.corpos[c as usize].p;
        if nome == "prx" {
            self.explode(p, 50.0, 1000000.0);
            self.remove_game_block(c);
            return;
        }
        if nome == "pbx" {
            self.explode(p, 100.0, 1500000.0);
            self.remove_game_block(c);
            return;
        }
        let e = &self.corpos[c as usize].jogo;
        if e.fogo || e.gelo || fl & PARTICULA != 0 {
            self.particulas("pedaços");
        }
        self.remove_game_block(c);
    }
    /// Character.kill
    fn pers_kill(&mut self, c: u32) {
        let e = &mut self.corpos[c as usize].jogo;
        if e.morto {
            return;
        }
        e.morto = true;
        let fem = matches!(PERSONAGENS[e.mat as usize], "queen" | "princess");
        if fem {
            self.rand_range_int(0, 1);
        } else {
            self.rand_range_int(0, 3);
        }
        let p = self.corpos[c as usize].p;
        let l1 = self.novo_bloco_lapide(p.x, p.y);
        let dx = self.rand_range_int(-2, 2);
        self.inverse_sqr_attractor(l1, v(p.x + dx as f64, p.y + 1.0), -100.0);
        self.jogo.mortes.push(self.jogo.frame);
        self.remove_game_block(c);
    }
    /// Game.createGameBlock(PROP_HEADSTONE, 1, 1, x, y, 0)
    fn novo_bloco_lapide(&mut self, x: f64, y: f64) -> u32 {
        let c = self.novo_corpo(false);
        let mat = MATERIAIS.iter().position(|m| m.0 == "ph").unwrap() as u16;
        self.corpos[c as usize].jogo = Extra { tipo: BLOCO_T, mat, max_life: i32::MAX, life: i32::MAX, prev_vel: f64::NAN, prev_ang_vel: f64::NAN, paraquedas: NIL, ..Default::default() };
        let l10 = [v(-4.0, -11.0), v(-8.0, -7.0), v(-8.0, 11.0), v(8.0, 11.0), v(8.0, -7.0), v(4.0, -11.0)];
        let id = self.next_shape_id;
        self.next_shape_id += 1;
        self.add_shape(c, Forma::poligono(id, &l10, V::default(), 0.0, 0.9, 1.0));
        self.add_body(c, px(twips(x)), px(twips(y)), 0.0);
        if self.corpos[c as usize].m > 100.0 {
            self.set_mass(c, 100.0);
        }
        self.jogo.blocks.push(c);
        c
    }
    /// Game.removeGameBlock
    fn remove_game_block(&mut self, c: u32) {
        if self.corpos[c as usize].jogo.tipo == PERSONAGEM {
            self.jogo.mortos += 1;
        }
        let Some(l3) = self.jogo.blocks.iter().position(|&x| x == c) else { return };
        self.remove_rigid_body(c);
        self.jogo.blocks.remove(l3);
    }
    /// Game.removeProjectile
    fn remove_projectile(&mut self, c: u32) {
        let Some(l2) = self.jogo.projectiles.iter().position(|&x| x == c) else { return };
        self.remove_rigid_body(c);
        self.jogo.projectiles.remove(l2);
    }

    // ------------------------------------------------------------ projétil

    /// Game.createProjectile(material, x, y) + Projectile.create
    fn novo_projetil(&mut self, mat: u16, x: f64, y: f64) -> u32 {
        let c = self.novo_corpo(false);
        let id = self.next_shape_id;
        self.next_shape_id += 1;
        let (r, a, d) = (0.1, 0.9, 1.0);
        let z = V::default();
        let (forma, massa) = match mat {
            P_WOOD => (Forma::poligono(id, &retangulo(25.0, 16.0), z, r, a, d), 20.0),
            P_WOOD_C | P_STONE_C | P_IRON_C | P_BOMB_C => (Forma::poligono(id, &bolha(6, 15.0), z, r, a, d), 20.0),
            P_STONE => (Forma::poligono(id, &bolha(8, 10.0), z, r, a, d), 30.0),
            P_IRON => (Forma::poligono(id, &bolha(10, 10.0), z, r, a, d), 50.0),
            P_FUSE | P_REMOTE => (Forma::poligono(id, &bolha(10, 10.0), z, r, a, d), 20.0),
            P_FREEZE => (Forma::circulo(id, 13.0, z, r, a, d), 20.0),
            P_ACID => (Forma::circulo(id, 12.0, z, r, a, d), 20.0),
            _ => (Forma::circulo(id, 10.0, z, r, a, d), 20.0),
        };
        self.corpos[c as usize].jogo =
            Extra { tipo: PROJETIL, mat, massa, prev_vel: f64::NAN, prev_ang_vel: f64::NAN, paraquedas: NIL, ..Default::default() };
        self.add_shape(c, forma);
        self.set_mass(c, massa);
        self.add_body(c, px(twips(x)), px(twips(y)), 0.0);
        c
    }
    /// performLaunchAction
    fn launch_action(&mut self, c: u32) {
        let e = &mut self.corpos[c as usize].jogo;
        if e.lancado {
            return;
        }
        if e.mat == P_FUSE {
            e.cntr = 0;
        }
        e.lancado = true;
        if matches!(e.mat, P_WOOD | P_BOMB | P_FUSE | P_PARA | P_REMOTE | P_FIRE | P_LIGHT | P_FREEZE | P_ACID | P_PORTAL) {
            self.set_mass(c, 10.0);
        }
    }
    /// Projectile.explode
    fn proj_explode(&mut self, c: u32) {
        let p = self.corpos[c as usize].p;
        match self.corpos[c as usize].jogo.mat {
            P_BOMB | P_FUSE | P_REMOTE => self.explode(p, 100.0, 1500000.0),
            P_PARA => {
                let j = self.corpos[c as usize].jogo.paraquedas;
                if j != NIL {
                    self.remove_joint(j);
                    self.corpos[c as usize].jogo.paraquedas = NIL;
                }
                self.explode(p, 100.0, 1500000.0);
            }
            P_FIRE => self.em_volta(p, 25.0, 0),
            P_FREEZE => self.em_volta(p, 150.0, 1),
            P_LIGHT => self.em_volta(p, 25.0, 2),
            P_ACID => self.em_volta(p, 25.0, 3),
            P_PORTAL => self.jogo.inexato = true, // poção secreta: não copiada
            _ => {}
        }
        self.remove_projectile(c);
    }
    /// Projectile.performClickAction
    fn click_action(&mut self, c: u32) -> bool {
        let b = &self.corpos[c as usize];
        if b.jogo.clicou {
            return false;
        }
        if b.jogo.mat == P_PARA {
            // Vec2D(v).reversed com comprimento 45
            let (vx, vy) = (-b.v.x, -b.v.y);
            let ang = vy.atan2(vx);
            let l2 = v(ang.cos() * 45.0, ang.sin() * 45.0);
            let j = self.nova_junta(self.default_static, c, v(b.p.x + l2.x, b.p.y + l2.y), V::default());
            self.juntas[j as usize].dist = 45.0;
            self.add_joint(j);
            self.corpos[c as usize].jogo.paraquedas = j;
        } else {
            if b.jogo.mat != P_REMOTE {
                return false;
            }
            if self.jogo.carregado != c {
                self.proj_explode(c);
            }
        }
        self.corpos[c as usize].jogo.clicou = true;
        true
    }

    // ------------------------------------------------------------ trabuco

    fn treb_change(&mut self, novo: u8) {
        if self.jogo.testado == novo {
            return;
        }
        self.jogo.tprev = self.jogo.testado;
        self.jogo.testado = novo;
        match novo {
            LOADED => self.start_loaded(),
            LAUNCHING => {
                // startLaunching
                for c in [self.jogo.braco, self.jogo.peso] {
                    self.wake(c, self.stamp);
                    if self.rotation_locked(c) {
                        self.set_rotation_locked(c, false);
                    }
                }
                if self.jogo.carregado != NIL {
                    self.wake(self.jogo.carregado, self.stamp);
                }
            }
            _ => self.start_released(),
        }
    }
    /// Trebuchet.reload(material)
    pub fn reload(&mut self, mat: u16) {
        self.jogo.proj_mat = mat;
        if self.jogo.testado == LOADED {
            self.jogo.tprev = LOADED;
            self.start_loaded();
        } else {
            self.treb_change(LOADED);
        }
    }
    fn start_loaded(&mut self) {
        if self.jogo.junta_proj != NIL {
            self.remove_joint(self.jogo.junta_proj);
            self.jogo.junta_proj = NIL;
        }
        if self.jogo.carregado != NIL {
            self.remove_projectile(self.jogo.carregado);
            self.jogo.carregado = NIL;
        }
        let (ax, ay) = (px(self.jogo.braco_tx), px(self.jogo.braco_ty));
        let c = self.novo_projetil(self.jogo.proj_mat, ax - 50.0, ay + 130.0);
        self.jogo.carregado = c;
        self.jogo.projectiles.push(c);
        self.corpos[c as usize].ao_acordar = 3;
        self.sleep(c);
        let j = self.nova_junta(self.jogo.braco, c, v(-200.0, 0.0), V::default());
        self.juntas[j as usize].dist = 90.0;
        self.add_joint(j);
        self.jogo.junta_proj = j;
        let massa = self.corpos[c as usize].jogo.massa;
        let l1 = 45.0 - massa / 5.0;
        self.set_mass(self.jogo.peso, massa * l1);
        if self.jogo.tprev == LOADED {
            return;
        }
        let l2 = -45.0 * DEG2RAD;
        let (br, pe) = (self.jogo.braco, self.jogo.peso);
        self.corpos[br as usize].p = v(self.jogo.tx, self.jogo.ty - 163.0);
        self.set_angle(br, l2);
        if !self.rotation_locked(br) {
            self.set_rotation_locked(br, true);
        }
        self.sleep(br);
        self.corpos[pe as usize].p = v(ax + l2.cos() * 42.0, ay + l2.sin() * 42.0);
        self.set_angle(pe, 0.0);
        if !self.rotation_locked(pe) {
            self.set_rotation_locked(pe, true);
        }
        self.sleep(pe);
        self.jogo.braco_tx = twips(self.corpos[br as usize].p.x);
        self.jogo.braco_ty = twips(self.corpos[br as usize].p.y);
    }
    fn start_released(&mut self) {
        if self.jogo.junta_proj != NIL {
            self.remove_joint(self.jogo.junta_proj);
            self.jogo.junta_proj = NIL;
        }
        let c = self.jogo.carregado;
        if c == NIL {
            return;
        }
        let mat = self.corpos[c as usize].jogo.mat;
        if matches!(mat, P_WOOD_C | P_STONE_C | P_IRON_C | P_BOMB_C) {
            let l1 = mat - 1;
            for l4 in 0..3 {
                let (p, vel) = (self.corpos[c as usize].p, self.corpos[c as usize].v);
                let l2 = self.novo_projetil(l1, p.x, p.y);
                // V2.rotate(graus)
                let ang = (-5.0 + l4 as f64 * 5.0) * 0.017453277;
                let (co, si) = (ang.cos(), ang.sin());
                self.corpos[l2 as usize].v = v(co * vel.x - si * vel.y, co * vel.y + si * vel.x);
                self.launch_action(l2);
                self.jogo.projectiles.push(l2);
            }
            self.remove_projectile(c);
        }
        self.launch_action(c);
        self.corpos[c as usize].ao_acordar = 0;
        self.jogo.carregado = NIL;
    }

    // ------------------------------------------------------------ câmera

    /// Game.moveCameraTo(x, y, segundos, atraso, zoom) → TweenMax com useFrames e Quad.easeInOut
    fn move_camera(&mut self, x: f64, y: f64, seg: f64, atraso: f64, zoom: f64) {
        self.jogo.tween = Tween {
            ativo: true,
            espera: (atraso * 40.0) as i32,
            t: 0,
            dur: (seg * 40.0) as i32,
            de: self.jogo.cam,
            para: [x, y, if zoom >= 0.75 { zoom } else { self.jogo.cam[2] }],
            com_zoom: zoom >= 0.75,
        };
    }
    fn pan_trabuco(&mut self, seg: f64, atraso: f64) {
        self.move_camera(800.0 * 0.5 / 0.9, self.jogo.ty - 200.0, seg, atraso, 0.9);
    }
    fn pan_castelo(&mut self, seg: f64) {
        self.move_camera(self.jogo.terreno + 800.0 * 0.5 / 0.75, self.jogo.altura - 550.0 * 0.5, seg, 0.0, 0.75);
    }
    /// CameraSprite.updateCamera: prende a câmera dentro do mundo.
    fn prender_camera(&mut self) {
        let [x, y, z] = &mut self.jogo.cam;
        let (l3, l4) = (400.0 / *z, 275.0 / *z);
        if *x + l3 > self.jogo.largura {
            *x = self.jogo.largura - l3;
        }
        if *x - l3 < 0.0 {
            *x = l3;
        }
        if *y - l4 < 0.0 {
            *y = l4;
        }
        if *y + l4 > self.jogo.altura {
            *y = self.jogo.altura - l4;
        }
    }
    /// Um quadro do TweenMax.
    pub fn passo_camera(&mut self) {
        let cam0 = self.jogo.cam;
        let tw = &mut self.jogo.tween;
        if !tw.ativo {
            return;
        }
        if tw.espera > 0 {
            tw.espera -= 1;
            return;
        }
        tw.t += 1;
        if tw.t == 1 {
            // o TweenLite lê o valor de partida só quando o movimento começa
            tw.de = cam0;
        }
        let d = tw.dur as f64;
        let k = if tw.t >= tw.dur {
            tw.ativo = false;
            1.0
        } else {
            // Quad.easeInOut(t, 0, 1, d)
            let mut p1 = tw.t as f64 / (d * 0.5);
            if p1 < 1.0 {
                1.0 * 0.5 * p1 * p1 + 0.0
            } else {
                p1 -= 1.0;
                -1.0 * 0.5 * (p1 * (p1 - 2.0) - 1.0) + 0.0
            }
        };
        let (de, para, z) = (tw.de, tw.para, tw.com_zoom);
        for i in 0..(if z { 3 } else { 2 }) {
            self.jogo.cam[i] = de[i] + k * (para[i] - de[i]);
        }
        self.prender_camera();
    }
    /// Chamar logo depois de carregar um despejo tirado no quadro em que o castelo foi criado:
    /// o jogo já mandou a câmera andar até o trabuco (Game.startStarting).
    pub fn entrada(&mut self) {
        if self.jogo.estado == STARTING && self.jogo.frame == 1 {
            self.jogo.cam = [self.jogo.terreno + 800.0 * 0.5 / 0.75, self.jogo.altura - 550.0 * 0.5, 0.75];
            self.prender_camera();
            self.pan_trabuco(2.0, self.jogo.atraso);
            self.passo_camera();
        }
    }
    /// Game.isTrebuchetVisible (conta aproximada: o Flash faz em precisão menor)
    pub fn trabuco_visivel(&self) -> bool {
        let [cx, cy, z] = self.jogo.cam;
        let gx = 400.0 - cx * z + self.jogo.tx * z;
        let gy = 275.0 - cy * z + self.jogo.ty * z;
        (0.0..800.0).contains(&gx) && (0.0..550.0).contains(&gy)
    }

    // ------------------------------------------------------------ Game

    /// Tecla espaço ou clique fora do painel: Game.nextTrebuchetState
    pub fn next_trebuchet_state(&mut self) {
        if self.jogo.testado == LOADED && self.trabuco_visivel() {
            self.treb_change(LAUNCHING);
        } else if self.jogo.testado == LAUNCHING {
            self.jogo.shots += 1;
            self.treb_change(RELEASED);
            self.pan_castelo(2.0);
        } else if self.jogo.testado == RELEASED && !self.trabuco_visivel() {
            let mut l1 = false;
            if self.jogo.cur_proj == P_PARA {
                let mut l2 = 0;
                while l2 < self.jogo.projectiles.len() {
                    let c = self.jogo.projectiles[l2];
                    if self.click_action(c) {
                        l1 = true;
                    }
                    l2 += 1;
                }
            }
            if !l1 {
                self.reload(self.jogo.cur_proj);
                self.pan_trabuco(0.5, 0.0);
            }
        }
    }
    /// Game.setLoadedProjectile(índice): troca o projétil carregado
    pub fn escolher(&mut self, idx: u16) {
        if self.jogo.testado != LOADED {
            return;
        }
        self.jogo.cur_proj = idx;
        self.reload(idx);
    }
    /// Game.play(): a partida passa a valer (o jogo chama sozinho um tempo depois de entrar no castelo)
    pub fn play(&mut self) {
        if self.jogo.estado == STARTING {
            self.jogo.estado = PLAYING;
        }
    }
    /// Botão de detonar (bomba remota): explode os projéteis soltos
    pub fn detonar(&mut self) {
        let mut l2 = 0;
        while l2 < self.jogo.projectiles.len() {
            let c = self.jogo.projectiles[l2];
            self.click_action(c);
            l2 += 1;
        }
    }

    fn cull_out_of_bounds(&mut self) {
        let (w, h) = (self.jogo.largura, self.jogo.altura);
        let mut l3: Vec<u32> = vec![];
        let mut l1 = 0;
        while l1 < self.jogo.blocks.len() {
            let l2 = self.jogo.blocks[l1];
            let p = self.corpos[l2 as usize].p;
            if (p.x < 0.0 || p.x > w || p.y > h) && self.corpos[l2 as usize].jogo.tipo == PERSONAGEM {
                self.pers_kill(l2);
            }
            if p.x < 0.0 || p.x > w + 500.0 || p.y > h {
                l3.push(l2);
            }
            l1 += 1;
        }
        for c in l3 {
            self.remove_game_block(c);
        }
        let mut l5: Vec<u32> = vec![];
        for &c in &self.jogo.projectiles {
            let p = self.corpos[c as usize].p;
            if p.x < 0.0 || p.x > w + 100.0 || p.y > h {
                l5.push(c);
            }
        }
        for c in l5 {
            self.remove_projectile(c);
        }
        if !self.trabuco_visivel() {
            self.sleep(self.jogo.braco);
            self.sleep(self.jogo.peso);
        }
    }

    /// Game.update(): um quadro inteiro do jogo.
    pub fn quadro(&mut self) {
        self.jogo.frame += 1;
        self.step();
        if self.jogo.estado == PLAYING {
            // updatePlaying → trebuchet.update()
            let p = self.corpos[self.jogo.braco as usize].p;
            self.jogo.braco_tx = twips(p.x);
            self.jogo.braco_ty = twips(p.y);
            if self.jogo.frame % 100 == 0 {
                self.cull_out_of_bounds();
            }
        }
        // ParticleEngine.update()
        self.jogo.seed_cntr = self.jogo.seed_cntr.wrapping_add(1);
        if self.jogo.seed_cntr % 30 == 0 {
            if !self.jogo.random_ini {
                self.random();
                self.jogo.random_ini = true;
            }
            self.jogo.pseed = (self.random() * 4294967295.0) as u32;
        }
        if self.jogo.total != 0 && self.jogo.mortos >= self.jogo.total && self.jogo.estado == PLAYING {
            self.jogo.estado = END;
            self.jogo.fim = self.jogo.frame;
            self.pan_castelo(2.0);
        }
        // Caller.addFrameCall(60 + startDelay*40, GAME_STARTED) → Main chama game.play().
        // Medido no motor: acontece depois do Game.update desse quadro.
        if self.jogo.estado == STARTING && self.jogo.frame as f64 == 60.0 + self.jogo.atraso * 40.0 {
            self.play();
        }
    }
}
