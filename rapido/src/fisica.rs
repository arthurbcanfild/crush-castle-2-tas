//! Cópia fiel da física do jogo (pacote betz.physics.glaze do SWF).
//!
//! Regra de ouro: cada função repete a do jogo conta por conta e na mesma ordem, inclusive os
//! defeitos (listas que guardam ponteiros velhos, objetos reaproveitados sem limpar). Só assim o
//! resultado sai idêntico bit a bit ao do motor. Os nomes das funções do jogo estão nos comentários.
//!
//! Objetos do jogo viram posições em vetores; `NIL` faz o papel de `null`.

pub const NIL: u32 = u32::MAX;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V {
    pub x: f64,
    pub y: f64,
}
pub fn v(x: f64, y: f64) -> V {
    V { x, y }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Vert {
    pub x: f64,
    pub y: f64,
    pub flag: bool,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Eixo {
    pub nx: f64,
    pub ny: f64,
    pub d: f64,
}

pub const CIRCULO: u8 = 0;
pub const SEGMENTO: u8 = 1;
pub const POLIGONO: u8 = 2;

#[derive(Clone, Default, Debug)]
pub struct Forma {
    pub tipo: u8,
    pub id: u32,
    pub corpo: u32,
    pub next: u32,
    pub prev: u32,
    // material
    pub rest: f64,
    pub atrito: f64,
    pub dens: f64,
    pub area: f64,
    pub offset: V,
    pub surface_v: V,
    // aabb
    pub l: f64,
    pub b: f64,
    pub r: f64,
    pub t: f64,
    // polígono
    pub verts: Vec<V>,
    pub tverts: Vec<Vert>,
    pub axes: Vec<Eixo>,
    pub taxes: Vec<Eixo>,
    // círculo (c, tc, raio) e segmento (raio)
    pub c: V,
    pub tc: V,
    pub raio: f64,
    // segmento
    pub sa: V,
    pub sb: V,
    pub sn: V,
    pub ta: V,
    pub tb: V,
    pub tn: V,
    pub tnneg: V,
    pub tndotta: f64,
}

#[derive(Clone, Default, Debug)]
pub struct Corpo {
    pub id: u32,
    pub estatico: bool,
    pub fixo: bool,
    pub sensor: bool,
    pub m: f64,
    pub m_inv: f64,
    pub i: f64,
    pub i_inv: f64,
    pub p: V,
    pub v: V,
    pub f: V,
    pub massless: V,
    pub v_bias: V,
    pub rot: V,
    pub a: f64,
    pub w: f64,
    pub t: f64,
    pub w_bias: f64,
    pub vel_damp: f64,
    pub max_vel: f64,
    pub max_vel2: f64,
    pub motion: f64,
    pub ready_to_sleep: bool,
    pub dorme: bool,
    pub allow_sleep: bool,
    pub checked: u32,
    pub group: u32,
    pub layers: u32,
    pub calc_massa: bool,
    pub stored_inertia: f64,
    pub formas: Vec<u32>,
    /// Lista de árbitros do corpo, do mais novo para o mais velho (a lista ligada do jogo, sem a sentinela).
    pub arbs: Vec<u32>,
    pub next: u32,
    pub prev: u32,
    /// `space != null`
    pub no_espaco: bool,
    /// Quem escuta o "acordar": 0 ninguém, 1 braço, 2 contrapeso, 3 projétil carregado.
    pub ao_acordar: u8,
    pub jogo: crate::jogo::Extra,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Contato {
    pub p: V,
    pub n: V,
    pub r1: V,
    pub r2: V,
    pub r1n: V,
    pub r2n: V,
    pub dist: f64,
    pub n_mass: f64,
    pub t_mass: f64,
    pub bounce: f64,
    pub jn_acc: f64,
    pub jt_acc: f64,
    pub j_bias: f64,
    pub bias: f64,
    pub hash: u32,
    pub updated: bool,
    pub next: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Arbitro {
    pub a: u32,
    pub b: u32,
    pub id1: u32,
    pub id2: u32,
    pub stamp: i64,
    pub contacts: u32,
    pub next: u32,
    pub sleeping: bool,
    pub e: f64,
    pub u: f64,
    pub target_v: V,
}
impl Default for Arbitro {
    fn default() -> Self {
        Arbitro { a: NIL, b: NIL, id1: 0, id2: 0, stamp: 0, contacts: NIL, next: NIL, sleeping: false, e: 0.0, u: 0.0, target_v: V::default() }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ContatoCorpos {
    pub a: u32,
    pub b: u32,
    pub stamp: i64,
    pub count: i32,
    pub start: bool,
    pub end: bool,
    pub sentinel: bool,
    pub next: u32,
    pub prev: u32,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Junta {
    pub a: u32,
    pub b: u32,
    pub anchr1: V,
    pub anchr2: V,
    pub r1: V,
    pub r2: V,
    pub n: V,
    pub n_mass: f64,
    pub j_bias: f64,
    pub dist: f64,
    pub bias: f64,
    pub jn_acc: f64,
    pub next: u32,
    pub prev: u32,
}

#[derive(Clone, Default)]
pub struct Sim {
    pub corpos: Vec<Corpo>,
    pub formas: Vec<Forma>,
    pub arbs: Vec<Arbitro>,
    pub conts: Vec<Contato>,
    pub bcs: Vec<ContatoCorpos>,
    pub juntas: Vec<Junta>,
    // Space
    pub active_bodies: u32,
    pub static_bodies: u32,
    pub active_shapes: u32,
    pub static_shapes: u32,
    pub arbiters: u32,
    pub joints: u32,
    pub body_contacts: u32,
    /// bodyContactDict: chave (idMenor << 16 | idMaior) → posição em `bcs`.
    pub dict: Vec<(u32, u32)>,
    pub stamp: u32,
    pub sframe: u32,
    pub accumulator: u32,
    pub has_stepped: bool,
    pub massless: V,
    pub force: V,
    pub calcdamping: f64,
    pub dt: f64,
    pub pps: u32,
    pub speed: f64,
    pub delta_time: f64,
    pub iterations: u32,
    pub func_interval: u32,
    pub default_static: u32,
    // listas de objetos reaproveitados (variáveis de classe no jogo)
    pub contact_pool: u32,
    pub arbiter_pool: u32,
    pub bc_pool: u32,
    pub next_body_id: u32,
    pub next_shape_id: u32,
    pub jogo: crate::jogo::Jogo,
}

// ---------------------------------------------------------------- formas

/// Polygon.createRectangle
pub fn retangulo(w: f64, h: f64) -> Vec<V> {
    vec![v(-w / 2.0, -h / 2.0), v(-w / 2.0, h / 2.0), v(w / 2.0, h / 2.0), v(w / 2.0, -h / 2.0)]
}
/// Polygon.createBlobConvexPoly
pub fn bolha(n: u32, raio: f64) -> Vec<V> {
    (0..n)
        .map(|i| {
            let mut a = -2.0 * std::f64::consts::PI * i as f64 / n as f64;
            a += 0.0;
            v(raio * a.cos(), raio * a.sin())
        })
        .collect()
}

impl Forma {
    /// Polygon.InitShape (com o construtor de GeometricShape)
    pub fn poligono(id: u32, lista: &[V], off: V, rest: f64, atrito: f64, dens: f64) -> Forma {
        let n = lista.len();
        let mut f = Forma { tipo: POLIGONO, id, corpo: NIL, next: NIL, prev: NIL, rest, atrito, dens, offset: off, ..Default::default() };
        let mut area = 0.0;
        for i in 0..n {
            let (l5, l6, l7) = (lista[i], lista[(i + 1) % n], lista[(i + 2) % n]);
            let l8 = v(l5.x + off.x, l5.y + off.y);
            let l9 = v(l6.x + off.x, l6.y + off.y);
            // L10 = L9.minus(L8).rightHandNormal().normalize()
            let d = v(l9.x - l8.x, l9.y - l8.y);
            let rh = v(-d.y, d.x);
            let mut mag = (rh.x * rh.x + rh.y * rh.y).sqrt();
            if mag == 0.0 {
                mag = 0.0001;
            }
            let k = 1.0 / mag;
            let l10 = v(rh.x * k, rh.y * k);
            let dd = l10.x * l8.x + l10.y * l8.y;
            f.verts.push(l8);
            f.tverts.push(Vert { x: l8.x, y: l8.y, flag: false });
            f.axes.push(Eixo { nx: l10.x, ny: l10.y, d: dd });
            f.taxes.push(Eixo { nx: l10.x, ny: l10.y, d: dd });
            area += l6.x * (l7.y - l5.y);
        }
        area /= -2.0;
        f.area = area;
        f
    }
    /// Circle.InitShape
    pub fn circulo(id: u32, raio: f64, off: V, rest: f64, atrito: f64, dens: f64) -> Forma {
        Forma {
            tipo: CIRCULO,
            id,
            corpo: NIL,
            next: NIL,
            prev: NIL,
            rest,
            atrito,
            dens,
            offset: off,
            c: off,
            tc: off,
            raio,
            area: std::f64::consts::PI * (raio * raio),
            ..Default::default()
        }
    }
    /// get mass
    pub fn massa(&self) -> f64 {
        self.area * (1.0 / 100.0) * self.dens
    }
    /// CalculateInertia(massa, offset)
    pub fn inercia(&self, m: f64) -> f64 {
        let off = self.offset;
        match self.tipo {
            CIRCULO => 1.0 / 2.0 * m * (self.raio * self.raio) + m * (off.x * off.x + off.y * off.y),
            POLIGONO => {
                let l5: Vec<V> = self.verts.iter().map(|q| v(q.x + off.x, q.y + off.y)).collect();
                let n = l5.len();
                let (mut l6, mut l7) = (0.0, 0.0);
                for i in 0..n {
                    let (l3, l4) = (l5[i], l5[(i + 1) % n]);
                    let l9 = l4.x * l3.y - l4.y * l3.x;
                    let l10 = (l3.x * l3.x + l3.y * l3.y) + (l3.x * l4.x + l3.y * l4.y) + (l4.x * l4.x + l4.y * l4.y);
                    l6 += l9 * l10;
                    l7 += l9;
                }
                m * l6 / (6.0 * l7)
            }
            _ => 1.0,
        }
    }
    /// UpdateShape(p, rot)
    pub fn atualizar(&mut self, p: V, rot: V) {
        match self.tipo {
            POLIGONO => {
                self.l = 4294967296.0;
                self.t = 4294967296.0;
                self.r = -4294967296.0;
                self.b = -4294967296.0;
                for (l3, l4) in self.verts.iter().zip(self.tverts.iter_mut()) {
                    l4.x = p.x + (l3.x * rot.x - l3.y * rot.y);
                    l4.y = p.y + (l3.x * rot.y + l3.y * rot.x);
                    if l4.x < self.l {
                        self.l = l4.x;
                    }
                    if l4.x > self.r {
                        self.r = l4.x;
                    }
                    if l4.y < self.t {
                        self.t = l4.y;
                    }
                    if l4.y > self.b {
                        self.b = l4.y;
                    }
                }
                for (l5, l6) in self.axes.iter().zip(self.taxes.iter_mut()) {
                    l6.nx = l5.nx * rot.x - l5.ny * rot.y;
                    l6.ny = l5.nx * rot.y + l5.ny * rot.x;
                    l6.d = p.x * l6.nx + p.y * l6.ny + l5.d;
                }
            }
            CIRCULO => {
                self.tc.x = p.x + (self.c.x * rot.x - self.c.y * rot.y);
                self.tc.y = p.y + (self.c.x * rot.y + self.c.y * rot.x);
                self.l = self.tc.x - self.raio;
                self.r = self.tc.x + self.raio;
                self.t = self.tc.y - self.raio;
                self.b = self.tc.y + self.raio;
            }
            _ => {
                let (a, b, n, r) = (self.sa, self.sb, self.sn, self.raio);
                self.ta.x = p.x + (a.x * rot.x - a.y * rot.y);
                self.ta.y = p.y + (a.x * rot.y + a.y * rot.x);
                self.tb.x = p.x + (b.x * rot.x - b.y * rot.y);
                self.tb.y = p.y + (b.x * rot.y + b.y * rot.x);
                self.tn.x = n.x * rot.x - n.y * rot.y;
                // (sic) o jogo usa n.y duas vezes
                self.tn.y = n.y * rot.y + n.y * rot.x;
                self.tnneg.x = -self.tn.x;
                self.tnneg.y = -self.tn.y;
                self.tndotta = self.tn.x * self.ta.x + self.tn.y * self.ta.y;
                if self.ta.x < self.tb.x {
                    self.l = self.ta.x - r;
                    self.r = self.tb.x + r;
                } else {
                    self.l = self.tb.x - r;
                    self.r = self.ta.x + r;
                }
                if self.ta.y < self.tb.y {
                    self.t = self.ta.y - r;
                    self.b = self.tb.y + r;
                } else {
                    self.t = self.tb.y - r;
                    self.b = self.ta.y + r;
                }
            }
        }
    }
    /// Polygon.valueOnAxis
    fn valor_no_eixo(&self, n: V, d: f64) -> f64 {
        let mut l4 = 4294967296.0;
        for q in &self.tverts {
            let l5 = n.x * q.x + n.y * q.y;
            if l5 < l4 {
                l4 = l5;
            }
        }
        l4 - d
    }
}

impl Sim {
    // ------------------------------------------------------------ RigidBody

    /// new RigidBody(DYNAMIC_BODY ou STATIC_BODY)
    pub fn novo_corpo(&mut self, estatico: bool) -> u32 {
        let id = self.next_body_id;
        self.next_body_id += 1;
        let mut c = Corpo {
            id,
            estatico,
            calc_massa: !estatico,
            vel_damp: 1.0,
            max_vel: 1000.0,
            max_vel2: 1000000.0,
            motion: 0.0002,
            allow_sleep: true,
            layers: 65535,
            stored_inertia: -1.0,
            next: NIL,
            prev: NIL,
            rot: v(1.0, 0.0),
            ..Default::default()
        };
        if estatico {
            c.m = f64::INFINITY;
            c.m_inv = 0.0;
            c.i = f64::INFINITY;
            c.i_inv = 0.0;
        } else {
            // campos Number não inicializados valem NaN no jogo
            c.m = f64::NAN;
            c.m_inv = f64::NAN;
            c.i = f64::NAN;
            c.i_inv = f64::NAN;
        }
        self.corpos.push(c);
        (self.corpos.len() - 1) as u32
    }
    pub fn set_mass(&mut self, c: u32, m: f64) {
        let c = &mut self.corpos[c as usize];
        c.m = m;
        c.m_inv = 1.0 / m;
    }
    pub fn set_inertia(&mut self, c: u32, i: f64) {
        let c = &mut self.corpos[c as usize];
        c.i = i;
        c.i_inv = 1.0 / i;
    }
    pub fn set_angle(&mut self, c: u32, a: f64) {
        let c = &mut self.corpos[c as usize];
        c.a = a % 6.28318530717;
        c.rot.x = a.cos();
        c.rot.y = a.sin();
    }
    pub fn rotation_locked(&self, c: u32) -> bool {
        self.corpos[c as usize].stored_inertia != -1.0
    }
    pub fn set_rotation_locked(&mut self, c: u32, trava: bool) {
        if trava {
            self.corpos[c as usize].stored_inertia = self.corpos[c as usize].i;
            self.set_inertia(c, f64::INFINITY);
        } else {
            let s = self.corpos[c as usize].stored_inertia;
            self.set_inertia(c, s);
            self.corpos[c as usize].stored_inertia = -1.0;
        }
    }
    /// calculateMassInertia
    fn calcular_massa(&mut self, c: u32) {
        let (mut l1, mut l2) = (0.0, 0.0);
        for &f in &self.corpos[c as usize].formas {
            let f = &self.formas[f as usize];
            l1 += f.massa();
            l2 += f.inercia(f.massa());
        }
        self.set_mass(c, l1);
        self.set_inertia(c, l2);
    }
    /// addShape (só para corpo ainda fora do espaço, que é como o jogo usa)
    pub fn add_shape(&mut self, c: u32, f: Forma) -> u32 {
        assert!(!self.corpos[c as usize].no_espaco);
        let fi = self.formas.len() as u32;
        self.formas.push(Forma { corpo: c, ..f });
        self.corpos[c as usize].formas.push(fi);
        if self.corpos[c as usize].calc_massa {
            self.calcular_massa(c);
        }
        fi
    }
    /// Physics.addBody: posição, ângulo em graus e entrada no espaço
    pub fn add_body(&mut self, c: u32, x: f64, y: f64, graus: f64) {
        self.corpos[c as usize].p = v(x, y);
        self.set_angle(c, graus * crate::jogo::DEG2RAD);
        self.add_rigid_body(c);
    }
    /// wake(stamp)
    pub fn wake(&mut self, c: u32, stamp: u32) {
        let b = &mut self.corpos[c as usize];
        b.motion = 10.0 * 0.001;
        b.ready_to_sleep = false;
        b.dorme = false;
        for k in 0..b.arbs.len() {
            let a = self.corpos[c as usize].arbs[k] as usize;
            self.arbs[a].sleeping = false;
            // o jogo converte o carimbo para int
            self.arbs[a].stamp = stamp as i32 as i64;
        }
        self.on_wake(c);
    }
    /// sleep()
    pub fn sleep(&mut self, c: u32) {
        let b = &mut self.corpos[c as usize];
        if !b.allow_sleep {
            return;
        }
        b.v = V::default();
        b.w = 0.0;
        b.dorme = true;
        for k in 0..b.arbs.len() {
            let a = self.corpos[c as usize].arbs[k] as usize;
            self.arbs[a].sleeping = true;
        }
        self.on_sleep(c);
    }
    /// applyForces(força, braço)
    pub fn apply_forces(&mut self, c: u32, f: V, r: V) {
        if self.corpos[c as usize].fixo {
            return;
        }
        if self.corpos[c as usize].dorme {
            self.wake(c, self.stamp);
        }
        let b = &mut self.corpos[c as usize];
        b.f.x += f.x;
        b.f.y += f.y;
        b.t = r.x * f.y - r.y * f.x;
    }
    /// getArbiter(id1, id2)
    fn get_arbiter(&self, c: u32, p1: u32, p2: u32) -> u32 {
        for &a in &self.corpos[c as usize].arbs {
            let x = &self.arbs[a as usize];
            if x.id1 == p1 && x.id2 == p2 {
                return a;
            }
            if x.id1 == p2 && x.id2 == p1 {
                return a;
            }
        }
        NIL
    }
    fn remove_arbiter(&mut self, c: u32, a: u32) {
        let l = &mut self.corpos[c as usize].arbs;
        if let Some(k) = l.iter().position(|&x| x == a) {
            l.remove(k);
        }
    }

    // ------------------------------------------------------------ Space

    /// addRigidBody
    pub fn add_rigid_body(&mut self, c: u32) {
        let est = self.corpos[c as usize].estatico;
        let mut l2 = if est { self.static_bodies } else { self.active_bodies };
        let mut l3 = if est { self.static_shapes } else { self.active_shapes };
        let mut l4 = l2;
        while l4 != NIL {
            if l4 == c {
                return;
            }
            l4 = self.corpos[l4 as usize].next;
        }
        if l2 == NIL {
            l2 = c;
            self.corpos[c as usize].next = NIL;
            self.corpos[c as usize].prev = NIL;
        } else {
            self.corpos[c as usize].next = l2;
            self.corpos[c as usize].prev = NIL;
            self.corpos[l2 as usize].prev = c;
            l2 = c;
        }
        let (p, rot) = (self.corpos[c as usize].p, self.corpos[c as usize].rot);
        for k in 0..self.corpos[c as usize].formas.len() {
            let l5 = self.corpos[c as usize].formas[k];
            if l3 == NIL {
                l3 = l5;
                self.formas[l5 as usize].next = NIL;
                self.formas[l5 as usize].prev = NIL;
            } else {
                // (sic) o jogo não limpa o `prev` da forma que entra
                self.formas[l5 as usize].next = l3;
                self.formas[l3 as usize].prev = l5;
                l3 = l5;
            }
            self.formas[l5 as usize].atualizar(p, rot);
        }
        if est {
            self.static_bodies = l2;
            self.static_shapes = l3;
        } else {
            self.active_bodies = l2;
            self.active_shapes = l3;
        }
        self.corpos[c as usize].no_espaco = true;
    }

    /// removeRigidBody
    pub fn remove_rigid_body(&mut self, c: u32) {
        let est = self.corpos[c as usize].estatico;
        let mut l2 = if est { self.static_bodies } else { self.active_bodies };
        let mut l3 = if est { self.static_shapes } else { self.active_shapes };
        let mut l4 = l2;
        let mut l5 = false;
        while l4 != NIL {
            if l4 == c {
                l5 = true;
            }
            l4 = self.corpos[l4 as usize].next;
        }
        if !l5 {
            return;
        }
        self.wake(c, self.stamp);
        let (prev, next) = (self.corpos[c as usize].prev, self.corpos[c as usize].next);
        if prev == NIL {
            l2 = next;
        } else {
            self.corpos[prev as usize].next = next;
        }
        if next != NIL {
            self.corpos[next as usize].prev = prev;
        }
        for k in 0..self.corpos[c as usize].formas.len() {
            let l6 = self.corpos[c as usize].formas[k];
            let (fp, fnx) = (self.formas[l6 as usize].prev, self.formas[l6 as usize].next);
            if fp == NIL {
                l3 = fnx;
            } else {
                self.formas[fp as usize].next = fnx;
            }
            if fnx != NIL {
                self.formas[fnx as usize].prev = fp;
            }
        }
        if est {
            self.static_bodies = l2;
            self.static_shapes = l3;
        } else {
            self.active_bodies = l2;
            self.active_shapes = l3;
        }
    }

    /// addJoint
    pub fn add_joint(&mut self, j: u32) {
        if self.joints == NIL {
            self.joints = j;
            self.juntas[j as usize].next = NIL;
            self.juntas[j as usize].prev = NIL;
        } else {
            self.juntas[j as usize].next = self.joints;
            self.juntas[j as usize].prev = NIL;
            self.juntas[self.joints as usize].prev = j;
            self.joints = j;
        }
    }
    /// removeJoint — (sic) o jogo nunca acerta o `prev` do vizinho
    pub fn remove_joint(&mut self, j: u32) {
        let (prev, next) = (self.juntas[j as usize].prev, self.juntas[j as usize].next);
        if prev == NIL {
            self.joints = next;
        } else {
            self.juntas[prev as usize].next = next;
        }
    }
    /// new PinJoint(a, b, âncora1, âncora2)
    pub fn nova_junta(&mut self, a: u32, b: u32, p3: V, p4: V) -> u32 {
        let (ca, cb) = (&self.corpos[a as usize], &self.corpos[b as usize]);
        let mut l5 = v(p3.x * ca.rot.x - p3.y * ca.rot.y, p3.x * ca.rot.y + p3.y * ca.rot.x);
        let mut l6 = v(p4.x * cb.rot.x - p4.y * cb.rot.y, p4.x * cb.rot.y + p4.y * cb.rot.x);
        l5.x += ca.p.x;
        l5.y += ca.p.y;
        l6.x += cb.p.x;
        l6.y += cb.p.y;
        let d = v(l6.x - l5.x, l6.y - l5.y);
        let dist = (d.x * d.x + d.y * d.y).sqrt();
        self.juntas.push(Junta { a, b, anchr1: p3, anchr2: p4, dist, next: NIL, prev: NIL, ..Default::default() });
        (self.juntas.len() - 1) as u32
    }

    fn dict_get(&self, k: u32) -> u32 {
        self.dict.iter().find(|x| x.0 == k).map_or(NIL, |x| x.1)
    }
    fn dict_del(&mut self, k: u32) {
        if let Some(i) = self.dict.iter().position(|x| x.0 == k) {
            self.dict.swap_remove(i);
        }
    }
    fn chave(&self, a: u32, b: u32) -> u32 {
        let (ia, ib) = (self.corpos[a as usize].id, self.corpos[b as usize].id);
        if ia < ib { ia << 16 | ib } else { ib << 16 | ia }
    }

    /// wakeBody
    pub fn wake_body(&mut self, p1: u32) {
        let mut l3: Vec<u32> = vec![p1];
        while let Some(l7) = l3.pop() {
            if self.corpos[l7 as usize].checked != 9999999 {
                self.corpos[l7 as usize].checked = 9999999;
                self.wake(l7, self.stamp);
                for k in 0..self.corpos[l7 as usize].arbs.len() {
                    let a = &self.arbs[self.corpos[l7 as usize].arbs[k] as usize];
                    let (ba, bb) = (self.formas[a.a as usize].corpo, self.formas[a.b as usize].corpo);
                    let l8 = if ba == l7 { bb } else { ba };
                    if !self.corpos[l8 as usize].estatico && self.corpos[l8 as usize].checked != 9999999 {
                        l3.push(l8);
                    }
                }
            }
        }
    }

    /// sleepBodys
    fn sleep_bodys(&mut self) {
        let mut l4: Vec<u32> = vec![NIL];
        let mut l6: Vec<u32> = vec![];
        let mut l1 = self.active_bodies;
        while l1 != NIL {
            if !self.corpos[l1 as usize].dorme {
                l4[0] = l1;
                let mut l5 = 1usize;
                let mut l7 = 0usize;
                let l9 = self.corpos[l1 as usize].id;
                while l5 > 0 {
                    l5 -= 1;
                    let l8 = l4[l5];
                    if !self.corpos[l8 as usize].ready_to_sleep {
                        l7 = 0;
                        self.corpos[l8 as usize].checked = l9;
                        break;
                    }
                    if self.corpos[l8 as usize].checked > 0 {
                        if self.corpos[l8 as usize].checked != l9 {
                            l7 = 0;
                            self.corpos[l8 as usize].checked = l9;
                            break;
                        }
                    } else {
                        self.corpos[l8 as usize].checked = l9;
                        if l7 == l6.len() {
                            l6.push(l8);
                        } else {
                            l6[l7] = l8;
                        }
                        l7 += 1;
                        for k in 0..self.corpos[l8 as usize].arbs.len() {
                            let a = &self.arbs[self.corpos[l8 as usize].arbs[k] as usize];
                            let (ba, bb) = (self.formas[a.a as usize].corpo, self.formas[a.b as usize].corpo);
                            let l11 = if ba == l8 { bb } else { ba };
                            if !self.corpos[l11 as usize].estatico {
                                if l5 == l4.len() {
                                    l4.push(l11);
                                } else {
                                    l4[l5] = l11;
                                }
                                l5 += 1;
                            }
                        }
                    }
                }
                for k in 0..l7 {
                    self.sleep(l6[k]);
                }
            }
            l1 = self.corpos[l1 as usize].next;
        }
    }

    /// processBodyContacts
    fn process_body_contacts(&mut self) {
        let mut l1 = self.bcs[self.body_contacts as usize].next;
        while !self.bcs[l1 as usize].sentinel {
            let bc = self.bcs[l1 as usize];
            // updateStaticBodyListeners é sempre falso no jogo
            if !self.corpos[bc.a as usize].estatico {
                if bc.start {
                    self.on_start_collision(bc.a, bc.b);
                }
                self.on_collision(bc.a, bc.b);
                if self.bcs[l1 as usize].end {
                    self.on_end_collision(bc.a, bc.b);
                }
            }
            if !self.corpos[bc.b as usize].estatico {
                if self.bcs[l1 as usize].start {
                    self.on_start_collision(bc.b, bc.a);
                }
                self.on_collision(bc.b, bc.a);
                if self.bcs[l1 as usize].end {
                    self.on_end_collision(bc.b, bc.a);
                }
            }
            self.bcs[l1 as usize].start = false;
            if self.bcs[l1 as usize].end {
                let (prev, next) = (self.bcs[l1 as usize].prev, self.bcs[l1 as usize].next);
                self.bcs[prev as usize].next = next;
                self.bcs[next as usize].prev = prev;
                let l2 = prev;
                self.bcs[l1 as usize].next = self.bc_pool;
                self.bc_pool = l1;
                l1 = l2;
            }
            l1 = self.bcs[l1 as usize].next;
        }
    }

    /// stepEx(deltaTime) — um quadro do jogo
    pub fn step(&mut self) {
        let ticks = (1000.0 / (self.pps as f64 * self.speed)) as u32;
        self.has_stepped = false;
        self.accumulator = (self.accumulator as f64 + self.delta_time) as u32;
        while self.accumulator >= ticks {
            self.accumulator -= ticks;
            self.physics_step();
        }
        self.sframe += 1;
        self.process_body_contacts();
        if self.sframe % self.func_interval == 0 {
            // cullOutOfBounds não faz nada: o jogo não define o limite do mundo
            self.sleep_bodys();
        }
    }

    /// physicsStep
    fn physics_step(&mut self) {
        let dt = self.dt;
        let mut l2 = self.active_bodies;
        while l2 != NIL {
            if !self.has_stepped {
                self.on_pre_step(l2);
            }
            let b = &mut self.corpos[l2 as usize];
            if !b.dorme && !b.fixo {
                // updateVelocity(masslessForce, force, calcdamping, dt)
                let (p1, p2, p3, p4) = (self.massless, self.force, self.calcdamping, dt);
                b.v.x = b.v.x * p3 * b.vel_damp + (p1.x + b.massless.x + (p2.x + b.f.x) * b.m_inv) * p4;
                b.v.y = b.v.y * p3 * b.vel_damp + (p1.y + b.massless.y + (p2.y + b.f.y) * b.m_inv) * p4;
                b.w = b.w * p3 * b.vel_damp + b.t * b.i_inv * p4;
                b.checked = 0;
            }
            l2 = self.corpos[l2 as usize].next;
        }
        let mut l1 = self.active_shapes;
        while l1 != NIL {
            let c = &self.corpos[self.formas[l1 as usize].corpo as usize];
            if !c.dorme {
                let (p, rot) = (c.p, c.rot);
                self.formas[l1 as usize].atualizar(p, rot);
            }
            l1 = self.formas[l1 as usize].next;
        }
        self.broad_phase();

        let mut l3 = self.arbiters;
        let mut l8 = NIL;
        while l3 != NIL {
            if !self.arbs[l3 as usize].sleeping {
                if self.stamp as i64 - self.arbs[l3 as usize].stamp > 3 {
                    let (sa, sb) = (self.arbs[l3 as usize].a, self.arbs[l3 as usize].b);
                    let (ba, bb) = (self.formas[sa as usize].corpo, self.formas[sb as usize].corpo);
                    self.remove_arbiter(ba, l3);
                    self.remove_arbiter(bb, l3);
                    if self.corpos[ba as usize].dorme {
                        self.wake_body(ba);
                    }
                    if self.corpos[bb as usize].dorme {
                        self.wake_body(bb);
                    }
                    let l9 = self.chave(ba, bb);
                    let l10 = self.dict_get(l9);
                    if l10 != NIL {
                        self.bcs[l10 as usize].count -= 1;
                        if self.bcs[l10 as usize].count == 0 {
                            self.dict_del(l9);
                            self.bcs[l10 as usize].end = true;
                        }
                    }
                    let mut l11 = self.arbs[l3 as usize].contacts;
                    while l11 != NIL {
                        let l12 = self.conts[l11 as usize].next;
                        self.conts[l11 as usize].next = self.contact_pool;
                        self.contact_pool = l11;
                        l11 = l12;
                    }
                    let l13 = l3;
                    if l3 == self.arbiters {
                        self.arbiters = self.arbs[l3 as usize].next;
                        l3 = self.arbiters;
                    } else if self.arbs[l3 as usize].next == NIL {
                        self.arbs[l8 as usize].next = NIL;
                        l3 = NIL;
                    } else {
                        let nx = self.arbs[l3 as usize].next;
                        self.arbs[l8 as usize].next = nx;
                        l3 = nx;
                    }
                    self.arbs[l13 as usize].next = self.arbiter_pool;
                    self.arbiter_pool = l13;
                    continue;
                }
                self.pre_step(l3);
            }
            l8 = l3;
            l3 = self.arbs[l3 as usize].next;
        }
        let mut l5 = self.joints;
        while l5 != NIL {
            self.junta_pre_step(l5);
            l5 = self.juntas[l5 as usize].next;
        }
        for _ in 0..self.iterations {
            let mut l3 = self.arbiters;
            while l3 != NIL {
                let a = &self.arbs[l3 as usize];
                if !a.sleeping
                    && !self.corpos[self.formas[a.a as usize].corpo as usize].sensor
                    && !self.corpos[self.formas[a.b as usize].corpo as usize].sensor
                {
                    self.apply_impulse(l3);
                }
                l3 = self.arbs[l3 as usize].next;
            }
            let mut l5 = self.joints;
            while l5 != NIL {
                self.junta_apply_impulse(l5);
                l5 = self.juntas[l5 as usize].next;
            }
        }
        let mut l2 = self.active_bodies;
        while l2 != NIL {
            if !self.corpos[l2 as usize].dorme {
                self.update_position(l2, dt);
                let b = &mut self.corpos[l2 as usize];
                b.f = V::default();
                b.t = 0.0;
            }
            if !self.has_stepped {
                self.on_post_step(l2);
            }
            self.on_post_physics_step(l2);
            l2 = self.corpos[l2 as usize].next;
        }
        self.force = V::default();
        self.stamp = self.stamp.wrapping_add(1);
        self.has_stepped = true;
    }

    /// RigidBody.updatePosition
    fn update_position(&mut self, c: u32, p1: f64) {
        const BIAS: f64 = 0.99332805041467;
        const SLEEP_EPS: f64 = 0.001;
        let b = &mut self.corpos[c as usize];
        b.p.x += (b.v.x + b.v_bias.x) * p1;
        b.p.y += (b.v.y + b.v_bias.y) * p1;
        if b.max_vel2 > 0.0 {
            let l2 = b.v.x * b.v.x + b.v.y * b.v.y;
            if l2 > b.max_vel2 {
                let l3 = b.max_vel / l2.sqrt();
                b.v.x *= l3;
                b.v.y *= l3;
            }
        }
        b.motion = BIAS * b.motion + (1.0 - BIAS) * (b.v.x * b.v.x + b.v.y * b.v.y + b.w * b.w);
        if b.motion > 10.0 * SLEEP_EPS {
            b.motion = 10.0 * SLEEP_EPS;
        }
        b.ready_to_sleep = b.motion < SLEEP_EPS;
        if !b.ready_to_sleep {
            b.dorme = false;
        }
        let a = b.a + (b.w + b.w_bias) * p1;
        b.a = a % 6.28318530717;
        b.rot.x = a.cos();
        b.rot.y = a.sin();
        b.v_bias = V::default();
        b.w_bias = 0.0;
    }

    /// BruteForceSpace.broadPhase
    fn broad_phase(&mut self) {
        let mut l1 = self.active_shapes;
        while l1 != NIL {
            let (al, ab, ar, at) = {
                let f = &self.formas[l1 as usize];
                (f.l, f.b, f.r, f.t)
            };
            let mut l2 = self.formas[l1 as usize].next;
            while l2 != NIL {
                let f = &self.formas[l2 as usize];
                let nx = f.next;
                if f.l <= ar && al <= f.r && f.t <= ab && at <= f.b {
                    self.narrow_phase(l1, l2);
                }
                l2 = nx;
            }
            let mut l3 = self.static_shapes;
            while l3 != NIL {
                let f = &self.formas[l3 as usize];
                let nx = f.next;
                if f.l <= ar && al <= f.r && f.t <= ab && at <= f.b {
                    self.narrow_phase(l1, l3);
                }
                l3 = nx;
            }
            l1 = self.formas[l1 as usize].next;
        }
    }

    /// Pega o árbitro livre da vez, criando um se a lista estiver vazia (sem tirá-lo da lista).
    fn arbitro_livre(&mut self) -> u32 {
        if self.arbiter_pool == NIL {
            self.arbs.push(Arbitro::default());
            self.arbiter_pool = (self.arbs.len() - 1) as u32;
        }
        self.arbiter_pool
    }

    /// narrowPhase
    fn narrow_phase(&mut self, mut p1: u32, mut p2: u32) -> bool {
        let (b1, b2) = (self.formas[p1 as usize].corpo, self.formas[p2 as usize].corpo);
        if b1 == b2 {
            return false;
        }
        let (c1, c2) = (&self.corpos[b1 as usize], &self.corpos[b2 as usize]);
        if c1.layers & c2.layers == 0 {
            return false;
        }
        if c1.group != 0 && c2.group != 0 && c1.group == c2.group {
            return false;
        }
        let l3 = if c1.id > c2.id { b1 } else { b2 };
        let (s1, s2) = (self.formas[p1 as usize].id, self.formas[p2 as usize].id);
        let mut l4 = self.get_arbiter(l3, s1, s2);
        let l5 = l4 != NIL;
        if l5 {
            if self.arbs[l4 as usize].stamp == self.stamp as i64 {
                return true;
            }
            if self.arbs[l4 as usize].sleeping {
                return true;
            }
        } else {
            l4 = self.arbitro_livre();
        }
        if self.formas[p1 as usize].tipo > self.formas[p2 as usize].tipo {
            std::mem::swap(&mut p1, &mut p2);
        }
        let (t1, t2) = (self.formas[p1 as usize].tipo, self.formas[p2 as usize].tipo);
        let l6 = if t1 == POLIGONO && t2 == POLIGONO {
            self.poly2poly(p1, p2, l4)
        } else if t1 == CIRCULO {
            match t2 {
                POLIGONO => self.circle2poly_formas(p1, p2, l4),
                CIRCULO => {
                    let (a, b) = (&self.formas[p1 as usize], &self.formas[p2 as usize]);
                    let (tc1, tc2, r1, r2) = (a.tc, b.tc, a.raio, b.raio);
                    self.circle2circle_query(l4, tc1, tc2, r1, r2)
                }
                _ => self.circle2segment(p1, p2, l4),
            }
        } else if t1 == SEGMENTO && t2 == POLIGONO {
            self.segment2poly(p1, p2, l4)
        } else {
            false
        };
        if l6 {
            self.arbs[l4 as usize].stamp = self.stamp as i32 as i64;
            self.arbs[l4 as usize].a = p1;
            self.arbs[l4 as usize].b = p2;
            let (ba, bb) = (self.formas[p1 as usize].corpo, self.formas[p2 as usize].corpo);
            if !l5 {
                self.arbs[l4 as usize].id1 = self.formas[p1 as usize].id;
                self.arbs[l4 as usize].id2 = self.formas[p2 as usize].id;
                self.arbiter_pool = self.arbs[self.arbiter_pool as usize].next;
                self.arbs[l4 as usize].next = self.arbiters;
                self.arbiters = l4;
                self.corpos[ba as usize].arbs.insert(0, l4);
                self.corpos[bb as usize].arbs.insert(0, l4);
                if self.corpos[ba as usize].dorme {
                    self.wake_body(ba);
                }
                if self.corpos[bb as usize].dorme {
                    self.wake_body(bb);
                }
            }
            let l8 = self.chave(ba, bb);
            let mut l9 = self.dict_get(l8);
            if l9 != NIL {
                let bc = &mut self.bcs[l9 as usize];
                if bc.stamp < self.stamp as i64 {
                    bc.count = 0;
                    bc.stamp = self.stamp as i32 as i64;
                }
                bc.count += 1;
            } else {
                if self.bc_pool != NIL {
                    l9 = self.bc_pool;
                    self.bc_pool = self.bcs[l9 as usize].next;
                } else {
                    self.bcs.push(ContatoCorpos { a: NIL, b: NIL, stamp: 0, count: 0, start: true, end: false, sentinel: false, next: NIL, prev: NIL });
                    l9 = (self.bcs.len() - 1) as u32;
                }
                let sent = self.body_contacts;
                let depois = self.bcs[sent as usize].next;
                let bc = &mut self.bcs[l9 as usize];
                bc.stamp = self.stamp as i32 as i64;
                bc.count = 1;
                bc.start = true;
                bc.end = false;
                bc.a = ba;
                bc.b = bb;
                bc.prev = sent;
                bc.next = depois;
                self.dict.push((l8, l9));
                self.bcs[sent as usize].next = l9;
                self.bcs[depois as usize].prev = l9;
            }
        }
        l6
    }

    /// isBodyWithinCircle(corpo, centro, raio): usada por explosão, fogo, gelo, raio e ácido.
    /// Cria um círculo novo a cada chamada (gasta um número de forma) e suja o árbitro livre.
    pub fn is_body_within_circle(&mut self, p1: u32, p2: V, p3: f64) -> bool {
        let sid = self.next_shape_id;
        self.next_shape_id += 1;
        for k in 0..self.corpos[p1 as usize].formas.len() {
            let l6 = self.corpos[p1 as usize].formas[k];
            let mut l8 = self.get_arbiter(p1, sid, self.formas[l6 as usize].id);
            if l8 != NIL {
                if self.arbs[l8 as usize].stamp == self.stamp as i64 {
                    return true;
                }
                if self.arbs[l8 as usize].sleeping {
                    return true;
                }
            } else {
                l8 = self.arbitro_livre();
            }
            let f = &self.formas[l6 as usize];
            let l5 = match f.tipo {
                POLIGONO => self.circle2poly(p2, p3, l6, l8),
                CIRCULO => {
                    let (tc, r) = (f.tc, f.raio);
                    self.circle2circle_query(l8, p2, tc, p3, r)
                }
                _ => self.circle2segment_c(p2, p3, l6, l8),
            };
            if l5 {
                return true;
            }
        }
        false
    }

    // ------------------------------------------------------------ Arbiter

    /// injectContact
    #[allow(clippy::too_many_arguments)]
    fn inject(&mut self, arb: u32, p1: f64, p2: f64, p3: f64, p4: f64, p5: f64, p6: f64, p7: u32) {
        let mut l8 = self.arbs[arb as usize].contacts;
        while l8 != NIL {
            if p7 == self.conts[l8 as usize].hash {
                break;
            }
            l8 = self.conts[l8 as usize].next;
        }
        if l8 == NIL {
            if self.contact_pool == NIL {
                self.conts.push(Contato { next: NIL, ..Default::default() });
                l8 = (self.conts.len() - 1) as u32;
            } else {
                l8 = self.contact_pool;
                self.contact_pool = self.conts[l8 as usize].next;
            }
            let c = &mut self.conts[l8 as usize];
            c.next = self.arbs[arb as usize].contacts;
            self.arbs[arb as usize].contacts = l8;
            c.hash = p7;
            c.jn_acc = 0.0;
            c.jt_acc = 0.0;
        }
        let c = &mut self.conts[l8 as usize];
        c.p = v(p1, p2);
        c.n = v(p3 * p5, p4 * p5);
        c.dist = p6;
        c.r1 = V::default();
        c.r2 = V::default();
        c.r1n = V::default();
        c.r2n = V::default();
        c.n_mass = 0.0;
        c.t_mass = 0.0;
        c.bounce = 0.0;
        c.j_bias = 0.0;
        c.bias = 0.0;
        c.updated = true;
    }

    /// Arbiter.PreStep(pps)
    fn pre_step(&mut self, arb: u32) {
        let p1 = self.pps as f64;
        let (sa, sb) = (self.arbs[arb as usize].a, self.arbs[arb as usize].b);
        let (fa, fb) = (&self.formas[sa as usize], &self.formas[sb as usize]);
        let (ia, ib) = (fa.corpo as usize, fb.corpo as usize);
        let e = fa.rest * fb.rest;
        {
            let a = &mut self.arbs[arb as usize];
            a.e = e;
            a.u = fa.atrito * fb.atrito;
            a.target_v.x = fb.surface_v.x - fa.surface_v.x;
            a.target_v.y = fb.surface_v.y - fa.surface_v.y;
        }
        let l4 = self.corpos[ia].m_inv + self.corpos[ib].m_inv;
        let sens = self.corpos[ia].sensor || self.corpos[ib].sensor;
        let mut l5 = self.arbs[arb as usize].contacts;
        let mut l6 = NIL;
        while l5 != NIL {
            if !self.conts[l5 as usize].updated {
                let l21 = l5;
                if l5 == self.arbs[arb as usize].contacts {
                    self.arbs[arb as usize].contacts = self.conts[l5 as usize].next;
                    l5 = self.arbs[arb as usize].contacts;
                } else if self.conts[l5 as usize].next == NIL {
                    self.conts[l6 as usize].next = NIL;
                    l5 = NIL;
                } else {
                    let nx = self.conts[l5 as usize].next;
                    self.conts[l6 as usize].next = nx;
                    l5 = nx;
                }
                self.conts[l21 as usize].next = self.contact_pool;
                self.contact_pool = l21;
            } else {
                let (l2, l3) = (self.corpos[ia].clone_dyn(), self.corpos[ib].clone_dyn());
                let c = &mut self.conts[l5 as usize];
                c.updated = false;
                c.r1.x = c.p.x - l2.p.x;
                c.r1.y = c.p.y - l2.p.y;
                c.r2.x = c.p.x - l3.p.x;
                c.r2.y = c.p.y - l3.p.y;
                c.r1n.x = -c.r1.y;
                c.r1n.y = c.r1.x;
                c.r2n.x = -c.r2.y;
                c.r2n.y = c.r2.x;
                let l7 = c.r1.x * c.n.y - c.r1.y * c.n.x;
                let l8 = c.r2.x * c.n.y - c.r2.y * c.n.x;
                c.n_mass = 1.0 / (l4 + l2.i_inv * l7 * l7 + l3.i_inv * l8 * l8);
                let l9 = -c.n.y;
                let l10 = c.n.x;
                let l11 = c.r1.x * l10 - c.r1.y * l9;
                let l12 = c.r2.x * l10 - c.r2.y * l9;
                let l13 = l4 + l2.i_inv * l11 * l11 + l3.i_inv * l12 * l12;
                c.t_mass = 1.0 / l13;
                let l14 = c.dist + 0.2;
                if l14 > 0.0 {
                    c.bias = 0.0;
                } else {
                    c.bias = -0.1 * p1 * l14;
                }
                c.j_bias = 0.0;
                let l15 = c.r1n.x * l2.w + l2.v.x;
                let l16 = c.r1n.y * l2.w + l2.v.y;
                let l17 = c.r2n.x * l3.w + l3.v.x;
                let l18 = c.r2n.y * l3.w + l3.v.y;
                c.bounce = (c.n.x * (l17 - l15) + c.n.y * (l18 - l16)) * e;
                let l19 = c.n.x * c.jn_acc + l9 * c.jt_acc;
                let l20 = c.n.y * c.jn_acc + l10 * c.jt_acc;
                let (r1, r2) = (c.r1, c.r2);
                if !sens {
                    let b = &mut self.corpos[ia];
                    b.v.x += -l19 * b.m_inv;
                    b.v.y += -l20 * b.m_inv;
                    b.w += b.i_inv * (r1.x * -l20 - r1.y * -l19);
                    let b = &mut self.corpos[ib];
                    b.v.x += l19 * b.m_inv;
                    b.v.y += l20 * b.m_inv;
                    b.w += b.i_inv * (r2.x * l20 - r2.y * l19);
                }
                l6 = l5;
                l5 = self.conts[l5 as usize].next;
            }
        }
    }

    /// Arbiter.ApplyImpuse
    fn apply_impulse(&mut self, arb: u32) {
        let a = self.arbs[arb as usize];
        let (ia, ib) = (self.formas[a.a as usize].corpo as usize, self.formas[a.b as usize].corpo as usize);
        if ia == ib {
            return self.apply_impulse_mesmo(arb, ia);
        }
        // dois corpos diferentes: pega os dois de uma vez
        let (l1, l2) = if ia < ib {
            let (x, y) = self.corpos.split_at_mut(ib);
            (&mut x[ia], &mut y[0])
        } else {
            let (x, y) = self.corpos.split_at_mut(ia);
            (&mut y[0], &mut x[ib])
        };
        let mut k = a.contacts;
        while k != NIL {
            let l3 = &mut self.conts[k as usize];
            let l4 = (l3.r2n.x * l2.w_bias + l2.v_bias.x - (l3.r1n.x * l1.w_bias + l1.v_bias.x)) * l3.n.x
                + (l3.r2n.y * l2.w_bias + l2.v_bias.y - (l3.r1n.y * l1.w_bias + l1.v_bias.y)) * l3.n.y;
            let mut l5 = (l3.bias - l4) * l3.n_mass;
            let l6 = l3.j_bias;
            l3.j_bias = l6 + l5;
            if l3.j_bias < 0.0 {
                l3.j_bias = 0.0;
            }
            l5 = l3.j_bias - l6;
            let mut l7 = l3.n.x * l5;
            let mut l8 = l3.n.y * l5;
            l1.v_bias.x += -l7 * l1.m_inv;
            l1.v_bias.y += -l8 * l1.m_inv;
            l1.w_bias += l1.i_inv * (l3.r1.x * -l8 - l3.r1.y * -l7);
            l2.v_bias.x += l7 * l2.m_inv;
            l2.v_bias.y += l8 * l2.m_inv;
            l2.w_bias += l2.i_inv * (l3.r2.x * l8 - l3.r2.y * l7);
            let l9 = l3.r2n.x * l2.w + l2.v.x - (l3.r1n.x * l1.w + l1.v.x);
            let l10 = l3.r2n.y * l2.w + l2.v.y - (l3.r1n.y * l1.w + l1.v.y);
            let mut l11 = -(l3.bounce + (l9 * l3.n.x + l10 * l3.n.y)) * l3.n_mass;
            let l12 = l3.jn_acc;
            l3.jn_acc = l12 + l11;
            if l3.jn_acc < 0.0 {
                l3.jn_acc = 0.0;
            }
            l11 = l3.jn_acc - l12;
            let l13 = (l9 + a.target_v.x) * -l3.n.y + (l10 + a.target_v.y) * l3.n.x;
            let l14 = a.u * l3.jn_acc;
            let mut l15 = -l13 * l3.t_mass;
            let l16 = l3.jt_acc;
            l3.jt_acc = l16 + l15;
            if l3.jt_acc < -l14 {
                l3.jt_acc = -l14;
            } else if l3.jt_acc > l14 {
                l3.jt_acc = l14;
            }
            l15 = l3.jt_acc - l16;
            l7 = l3.n.x * l11 + -l3.n.y * l15;
            l8 = l3.n.y * l11 + l3.n.x * l15;
            l1.v.x += -l7 * l1.m_inv;
            l1.v.y += -l8 * l1.m_inv;
            l1.w += l1.i_inv * (l3.r1.x * -l8 - l3.r1.y * -l7);
            l2.v.x += l7 * l2.m_inv;
            l2.v.y += l8 * l2.m_inv;
            l2.w += l2.i_inv * (l3.r2.x * l8 - l3.r2.y * l7);
            k = l3.next;
        }
    }
    /// Caso que não deveria acontecer (árbitro com as duas formas no mesmo corpo); avisa em vez de errar calado.
    fn apply_impulse_mesmo(&mut self, _arb: u32, _c: usize) {
        panic!("árbitro com as duas formas no mesmo corpo");
    }

    // ------------------------------------------------------------ PinJoint

    fn junta_pre_step(&mut self, j: u32) {
        let p1 = self.pps as f64;
        let jn = self.juntas[j as usize];
        let (a, b) = (self.corpos[jn.a as usize].clone_dyn(), self.corpos[jn.b as usize].clone_dyn());
        let mut r1 = V::default();
        let mut r2 = V::default();
        r1.x = jn.anchr1.x * a.rot.x - jn.anchr1.y * a.rot.y;
        r1.y = jn.anchr1.x * a.rot.y + jn.anchr1.y * a.rot.x;
        r2.x = jn.anchr2.x * b.rot.x - jn.anchr2.y * b.rot.y;
        r2.y = jn.anchr2.x * b.rot.y + jn.anchr2.y * b.rot.x;
        let l2 = b.p.x + r2.x - (a.p.x + r1.x);
        let l3 = b.p.y + r2.y - (a.p.y + r1.y);
        let l4 = (l2 * l2 + l3 * l3).sqrt();
        let l5 = if l4 == 0.0 { f64::INFINITY } else { l4 };
        let n = v(l2 * (1.0 / l5), l3 * (1.0 / l5));
        let l6 = a.m_inv + b.m_inv;
        let l7 = r1.x * n.y - r1.y * n.x;
        let l8 = r2.x * n.y - r2.y * n.x;
        let n_mass = 1.0 / (l6 + a.i_inv * l7 * l7 + b.i_inv * l8 * l8);
        let bias = -0.1 * p1 * (l4 - jn.dist);
        let l9 = n.x * jn.jn_acc;
        let l10 = n.y * jn.jn_acc;
        {
            let q = &mut self.juntas[j as usize];
            q.r1 = r1;
            q.r2 = r2;
            q.n = n;
            q.n_mass = n_mass;
            q.bias = bias;
            q.j_bias = 0.0;
        }
        let q = &mut self.corpos[jn.a as usize];
        q.v.x += -l9 * q.m_inv;
        q.v.y += -l10 * q.m_inv;
        q.w += q.i_inv * (r1.x * -l10 - r1.y * -l9);
        let q = &mut self.corpos[jn.b as usize];
        q.v.x += l9 * q.m_inv;
        q.v.y += l10 * q.m_inv;
        q.w += q.i_inv * (r2.x * l10 - r2.y * l9);
    }

    fn junta_apply_impulse(&mut self, j: u32) {
        let jn = self.juntas[j as usize];
        let (ia, ib) = (jn.a as usize, jn.b as usize);
        let (r1, r2, n) = (jn.r1, jn.r2, jn.n);
        let (a, b) = if ia < ib {
            let (x, y) = self.corpos.split_at_mut(ib);
            (&mut x[ia], &mut y[0])
        } else {
            let (x, y) = self.corpos.split_at_mut(ia);
            (&mut y[0], &mut x[ib])
        };
        let l1 = b.v_bias.x + -r2.y * b.w_bias - (a.v_bias.x + -r1.y * a.w_bias);
        let l2 = b.v_bias.y + r2.x * b.w_bias - (a.v_bias.y + r1.x * a.w_bias);
        let l3 = l1 * n.x + l2 * n.y;
        let mut l4 = (jn.bias - l3) * jn.n_mass;
        let l5 = jn.j_bias;
        let mut j_bias = l5 + l4;
        if j_bias > 0.0 {
            j_bias = 0.0;
        }
        l4 = j_bias - l5;
        let l6 = n.x * l4;
        let l7 = n.y * l4;
        a.v_bias.x += -l6 * a.m_inv;
        a.v_bias.y += -l7 * a.m_inv;
        a.w_bias += a.i_inv * (r1.x * -l7 - r1.y * -l6);
        b.v_bias.x += l6 * b.m_inv;
        b.v_bias.y += l7 * b.m_inv;
        b.w_bias += b.i_inv * (r2.x * l7 - r2.y * l6);
        let l8 = b.v.x + -r2.y * b.w - (a.v.x + -r1.y * a.w);
        let l9 = b.v.y + r2.x * b.w - (a.v.y + r1.x * a.w);
        let l10 = l8 * n.x + l9 * n.y;
        let l11 = -l10 * jn.n_mass;
        let l12 = n.x * l11;
        let l13 = n.y * l11;
        a.v.x += -l12 * a.m_inv;
        a.v.y += -l13 * a.m_inv;
        a.w += a.i_inv * (r1.x * -l13 - r1.y * -l12);
        b.v.x += l12 * b.m_inv;
        b.v.y += l13 * b.m_inv;
        b.w += b.i_inv * (r2.x * l13 - r2.y * l12);
        let q = &mut self.juntas[j as usize];
        q.j_bias = j_bias;
        q.jn_acc = l11;
    }

    // ------------------------------------------------------------ EnhancedCollision

    fn poly2poly(&mut self, p1: u32, p2: u32, p3: u32) -> bool {
        // L11/L14: (forma, índice do vértice); L12/L15: se o vértice é de P2
        let mut l11: Option<(u32, usize)> = None;
        let mut l14: Option<(u32, usize)> = None;
        let (mut l12, mut l15) = (false, false);
        let mut l7 = -4294967296.0;
        let mut l8 = (0u32, 0usize);
        let mut l9 = true;
        let (f1, f2) = if p1 < p2 {
            let (x, y) = self.formas.split_at_mut(p2 as usize);
            (&mut x[p1 as usize], &mut y[0])
        } else {
            let (x, y) = self.formas.split_at_mut(p1 as usize);
            (&mut y[0], &mut x[p2 as usize])
        };
        let n1 = f1.taxes.len();
        for (k, ax) in f1.taxes.iter().enumerate() {
            let l10 = k + 1 == n1;
            let mut l6 = 4294967296.0;
            for (l17, q) in f2.tverts.iter_mut().enumerate() {
                let l5 = ax.nx * q.x + ax.ny * q.y - ax.d;
                if l9 || q.flag {
                    q.flag = l5 <= 0.0;
                }
                if l10 && q.flag {
                    if l11.is_none() {
                        l11 = Some((p2, l17));
                        l12 = true;
                    } else if l14.is_none() {
                        l14 = Some((p2, l17));
                        l15 = true;
                    }
                }
                if l5 < l6 {
                    l6 = l5;
                }
            }
            if l6 > 0.0 {
                return false;
            }
            if l6 > l7 {
                l7 = l6;
                l8 = (p1, k);
            }
            l9 = false;
        }
        let mut l19 = -4294967296.0;
        let mut l20 = (0u32, 0usize);
        l9 = true;
        if l14.is_none() {
            let n2 = f2.taxes.len();
            for (k, ax) in f2.taxes.iter().enumerate() {
                let l10 = k + 1 == n2;
                let mut l6 = 4294967296.0;
                for (l17, q) in f1.tverts.iter_mut().enumerate() {
                    let l5 = ax.nx * q.x + ax.ny * q.y - ax.d;
                    if l9 || q.flag {
                        q.flag = l5 <= 0.0;
                    }
                    if l10 && q.flag {
                        if l11.is_none() {
                            l11 = Some((p1, l17));
                        } else if l14.is_none() {
                            l14 = Some((p1, l17));
                        }
                    }
                    if l5 < l6 {
                        l6 = l5;
                    }
                }
                if l6 > 0.0 {
                    return false;
                }
                if l6 > l19 {
                    l19 = l6;
                    l20 = (p2, k);
                }
                l9 = false;
            }
        }
        let (l21, l22, l23) = if l7 > l19 { (l8, 1.0, l7) } else { (l20, -1.0, l19) };
        let ax = self.formas[l21.0 as usize].taxes[l21.1];
        let (id1, id2) = (self.formas[p1 as usize].id, self.formas[p2 as usize].id);
        if let Some((f, i)) = l11 {
            let q = self.formas[f as usize].tverts[i];
            let h = (if l12 { id2 } else { id1 }) << 8 | i as u32;
            self.inject(p3, q.x, q.y, ax.nx, ax.ny, l22, l23, h);
        }
        if let Some((f, i)) = l14 {
            let q = self.formas[f as usize].tverts[i];
            let h = (if l15 { id2 } else { id1 }) << 8 | i as u32;
            self.inject(p3, q.x, q.y, ax.nx, ax.ny, l22, l23, h);
        }
        true
    }

    fn segment2poly(&mut self, p1: u32, p2: u32, p3: u32) -> bool {
        let s = self.formas[p1 as usize].clone_seg();
        let pol = &self.formas[p2 as usize];
        let l4 = pol.valor_no_eixo(s.tn, s.tndotta) - s.raio;
        if l4 > 0.0 {
            return false;
        }
        let l5 = pol.valor_no_eixo(s.tnneg, -s.tndotta) - s.raio;
        if l5 > 0.0 {
            return false;
        }
        let mut l7 = -4294967296.0;
        let mut l8 = Eixo::default();
        for l6 in &pol.taxes {
            let l12 = l6.nx * s.ta.x + l6.ny * s.ta.y - s.raio;
            let l13 = l6.nx * s.tb.x + l6.ny * s.tb.y - s.raio;
            let l14 = if l12 < l13 { l12 - l6.d } else { l13 - l6.d };
            if l14 > 0.0 {
                return false;
            }
            if l14 > l7 {
                l7 = l14;
                l8 = *l6;
            }
        }
        let (pl, pb, pr, pt) = (pol.l, pol.b, pol.r, pol.t);
        let sid = s.id;
        for (ponta, k) in [(s.ta, 0u32), (s.tb, 1u32)] {
            let l10 = ponta.x + -l8.nx * s.raio;
            let l11 = ponta.y + -l8.ny * s.raio;
            if l11 >= pt && l11 <= pb && l10 <= pr && l10 >= pl {
                let dentro = self.formas[p2 as usize].taxes.iter().all(|l9| !(l9.nx * l10 + l9.ny * l11 - l9.d > 0.0));
                if dentro {
                    self.inject(p3, l10, l11, l8.nx, l8.ny, -1.0, l7, sid << 8 | k);
                }
            }
        }
        l7 -= 0.2;
        if l4 >= l7 || l5 >= l7 {
            if l4 > l5 {
                self.find_poly_points_behind_segment(&s, p2, l4, 1.0, p3);
            } else {
                self.find_poly_points_behind_segment(&s, p2, l5, -1.0, p3);
            }
        }
        true
    }

    fn find_poly_points_behind_segment(&mut self, s: &Forma, p2: u32, p3: f64, p4: f64, p5: u32) {
        let l6 = s.tn.x * s.ta.y - s.tn.y * s.ta.x;
        let l7 = s.tn.x * s.tb.y - s.tn.y * s.tb.x;
        let l8 = if p4 < 0.0 { s.tnneg } else { s.tn };
        let pid = self.formas[p2 as usize].id;
        let mut l11 = 0u32;
        for l10 in 0..self.formas[p2 as usize].tverts.len() {
            let l9 = self.formas[p2 as usize].tverts[l10];
            let l12 = l9.x * l8.x + l9.y * l8.y;
            if l12 < s.tndotta * p4 + s.raio {
                let l13 = s.tn.x * l9.y - s.tn.y * l9.x;
                if l6 >= l13 && l13 >= l7 {
                    self.inject(p5, l9.x, l9.y, l8.x, l8.y, 1.0, p3, pid << 8 | l10 as u32);
                    l11 += 1;
                    if l11 > 1 {
                        return;
                    }
                }
            }
        }
    }

    fn circle2poly_formas(&mut self, p1: u32, p2: u32, p3: u32) -> bool {
        let (tc, r) = (self.formas[p1 as usize].tc, self.formas[p1 as usize].raio);
        self.circle2poly(tc, r, p2, p3)
    }
    /// circle2poly(círculo(tC, r), polígono, árbitro)
    fn circle2poly(&mut self, tc: V, r: f64, p2: u32, p3: u32) -> bool {
        let pol = &self.formas[p2 as usize];
        let mut l9 = -4294967296.0;
        let mut ach = usize::MAX;
        for (k, l6) in pol.taxes.iter().enumerate() {
            let l8 = l6.nx * tc.x + l6.ny * tc.y - l6.d - r;
            if l8 > 0.0 {
                return false;
            }
            if l8 > l9 {
                l9 = l8;
                ach = k;
            }
        }
        let l10 = v(pol.taxes[ach].nx, pol.taxes[ach].ny);
        let l11 = pol.tverts[ach];
        let l12 = pol.tverts[if ach + 1 < pol.tverts.len() { ach + 1 } else { 0 }];
        let l13 = l10.x * l12.y - l10.y * l12.x;
        let l14 = l10.x * tc.y - l10.y * tc.x;
        if l14 < l13 {
            return self.circle2circle_query(p3, tc, v(l12.x, l12.y), r, 0.0);
        }
        let l15 = l10.x * l11.y - l10.y * l11.x;
        if l14 < l15 {
            let l16 = r + l9 / 2.0;
            self.inject(p3, tc.x - l10.x * l16, tc.y - l10.y * l16, l10.x, l10.y, -1.0, l9, 0);
            return true;
        }
        self.circle2circle_query(p3, tc, v(l11.x, l11.y), r, 0.0)
    }

    fn circle2circle_query(&mut self, p1: u32, p2: V, p3: V, p4: f64, p5: f64) -> bool {
        let l6 = p4 + p5;
        let l7 = p3.x - p2.x;
        let l8 = p3.y - p2.y;
        let l9 = l7 * l7 + l8 * l8;
        if l9 >= l6 * l6 {
            return false;
        }
        let l10 = l9.sqrt() + 1e-7;
        let l11 = 1.0 / l10;
        let l12 = 0.5 + (p4 - 0.5 * l6) / l10;
        self.inject(p1, p2.x + l7 * l12, p2.y + l8 * l12, l7 * l11, l8 * l11, 1.0, l10 - l6, 0);
        true
    }

    fn circle2segment(&mut self, p1: u32, p2: u32, p3: u32) -> bool {
        let (tc, r) = (self.formas[p1 as usize].tc, self.formas[p1 as usize].raio);
        self.circle2segment_c(tc, r, p2, p3)
    }
    fn circle2segment_c(&mut self, tc: V, r: f64, p2: u32, p3: u32) -> bool {
        let s = self.formas[p2 as usize].clone_seg();
        let l4 = r + s.raio;
        let l5 = s.tn.x * tc.x + s.tn.y * tc.y - s.tndotta;
        let l6 = (if l5 < 0.0 { -l5 } else { l5 }) - l4;
        if l6 > 0.0 {
            return false;
        }
        let l7 = -(s.tn.x * tc.y - s.tn.y * tc.x);
        let l8 = -(s.tn.x * s.ta.y - s.tn.y * s.ta.x);
        let l9 = -(s.tn.x * s.tb.y - s.tn.y * s.tb.x);
        if l7 < l8 - l4 {
            if l7 < l8 - r {
                return false;
            }
            return self.circle2circle_query(p3, tc, s.ta, r, s.raio);
        }
        if l7 < l9 {
            let l10 = if l5 < 0.0 { s.tn } else { s.tnneg };
            let l11 = r + l6 * 0.5;
            self.inject(p3, tc.x + l10.x * l11, tc.y + l10.y * l11, l10.x, l10.y, 1.0, l6, 0);
            return true;
        }
        if l7 < l9 + l4 {
            return self.circle2circle_query(p3, tc, s.tb, r, s.raio);
        }
        false
    }
}

/// Só os campos de movimento, para ler dois corpos enquanto se escreve em outra lista.
#[derive(Clone, Copy)]
pub struct Dyn {
    pub p: V,
    pub v: V,
    pub rot: V,
    pub w: f64,
    pub m_inv: f64,
    pub i_inv: f64,
}
impl Corpo {
    pub fn clone_dyn(&self) -> Dyn {
        Dyn { p: self.p, v: self.v, rot: self.rot, w: self.w, m_inv: self.m_inv, i_inv: self.i_inv }
    }
}
impl Forma {
    /// Cópia dos campos de segmento (sem os vetores de polígono).
    fn clone_seg(&self) -> Forma {
        Forma {
            tipo: self.tipo,
            id: self.id,
            raio: self.raio,
            ta: self.ta,
            tb: self.tb,
            tn: self.tn,
            tnneg: self.tnneg,
            tndotta: self.tndotta,
            ..Default::default()
        }
    }
}
