//! Lê o despejo que o motor grava (`motor rodar ... despejo=Q:arquivo`) e monta o `Sim` no mesmo estado.

use crate::fisica::*;
use crate::jogo::*;
use crate::materiais::MATERIAIS;
use std::collections::HashMap;

struct Obj<'a> {
    classe: &'a str,
    campos: HashMap<&'a str, &'a str>,
    itens: Vec<&'a str>,
}
struct Despejo<'a> {
    objs: Vec<Obj<'a>>,
    est: HashMap<&'a str, &'a str>,
}
impl<'a> Despejo<'a> {
    fn ler(t: &'a str) -> Self {
        let mut objs = vec![];
        let mut est = HashMap::new();
        for l in t.lines() {
            let mut p = l.split(' ');
            let id = p.next().unwrap();
            let classe = p.next().unwrap();
            if id == "E" {
                est = p.map(|kv| kv.split_once('=').unwrap()).collect();
                continue;
            }
            assert_eq!(id.parse::<usize>().unwrap(), objs.len());
            if classe == "[]" {
                objs.push(Obj { classe, campos: HashMap::new(), itens: p.collect() });
            } else {
                objs.push(Obj { classe, campos: p.map(|kv| kv.split_once('=').unwrap()).collect(), itens: vec![] });
            }
        }
        Despejo { objs, est }
    }
    fn bruto(&self, o: usize, c: &str) -> &'a str {
        self.objs[o].campos.get(c).copied().unwrap_or_else(|| panic!("{} sem campo {c}", self.objs[o].classe))
    }
    fn num(&self, o: usize, c: &str) -> f64 {
        valor(self.bruto(o, c))
    }
    fn bol(&self, o: usize, c: &str) -> bool {
        self.bruto(o, c) == "t"
    }
    /// Referência a outro objeto (None se nulo ou não seguido).
    fn refe(&self, o: usize, c: &str) -> Option<usize> {
        refe(self.bruto(o, c))
    }
    fn vet(&self, o: usize, c: &str) -> V {
        let p = self.refe(o, c).unwrap();
        v(self.num(p, "x"), self.num(p, "y"))
    }
    fn texto(&self, o: usize, c: &str) -> &'a str {
        self.bruto(o, c).strip_prefix('s').unwrap_or("")
    }
    fn lista(&self, o: usize, c: &str) -> Vec<&'a str> {
        self.refe(o, c).map(|p| self.objs[p].itens.clone()).unwrap_or_default()
    }
}
fn valor(s: &str) -> f64 {
    match s.as_bytes()[0] {
        b'n' => f64::from_bits(u64::from_str_radix(&s[1..], 16).unwrap()),
        b'i' => s[1..].parse::<i64>().unwrap() as f64,
        b't' => 1.0,
        b'f' => 0.0,
        _ => f64::NAN,
    }
}
fn refe(s: &str) -> Option<usize> {
    s.strip_prefix('@').map(|x| x.parse().unwrap())
}

pub fn carregar(texto: &str) -> Sim {
    let d = Despejo::ler(texto);
    let mut s = Sim::default();
    // Cada objeto do despejo ganha uma posição no vetor do seu tipo.
    let mut pos: Vec<u32> = vec![NIL; d.objs.len()];
    let (mut nc, mut nf, mut na, mut nk, mut nb, mut nj) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    for (i, o) in d.objs.iter().enumerate() {
        let n = match o.classe {
            "RigidBody" | "GameBlock" | "Character" | "Projectile" => &mut nc,
            "Polygon" | "Circle" | "Segment" => &mut nf,
            "Arbiter" => &mut na,
            "Contact" => &mut nk,
            "BodyContact" => &mut nb,
            "PinJoint" => &mut nj,
            _ => continue,
        };
        pos[i] = *n;
        *n += 1;
    }
    let r = |x: Option<usize>| x.map_or(NIL, |i| pos[i]);
    let game = 0usize;
    let treb = d.refe(game, "trebuchet").unwrap();
    let (braco, peso) = (d.refe(treb, "_armBody").unwrap(), d.refe(treb, "_ballastBody").unwrap());
    let carregado = d.refe(treb, "_loadedProjectile");

    for (i, o) in d.objs.iter().enumerate() {
        match o.classe {
            "RigidBody" | "GameBlock" | "Character" | "Projectile" => {
                let mut c = Corpo {
                    id: d.num(i, "bodyID") as u32,
                    estatico: d.bol(i, "isStatic"),
                    fixo: d.bol(i, "isFixed"),
                    sensor: d.bol(i, "isSensor"),
                    m: d.num(i, "m"),
                    m_inv: d.num(i, "m_inv"),
                    i: d.num(i, "i"),
                    i_inv: d.num(i, "i_inv"),
                    p: d.vet(i, "p"),
                    v: d.vet(i, "v"),
                    f: d.vet(i, "f"),
                    massless: d.vet(i, "masslessForce"),
                    v_bias: d.vet(i, "v_bias"),
                    rot: d.vet(i, "rot"),
                    a: d.num(i, "a"),
                    w: d.num(i, "w"),
                    t: d.num(i, "t"),
                    w_bias: d.num(i, "w_bias"),
                    vel_damp: d.num(i, "velocityDamping"),
                    max_vel: d.num(i, "maxVelocityScalar"),
                    max_vel2: d.num(i, "maxVelocityScalarSqr"),
                    motion: d.num(i, "motion"),
                    ready_to_sleep: d.bol(i, "readyToSleep"),
                    dorme: d.bol(i, "isSleeping"),
                    allow_sleep: d.bol(i, "allowToSleep"),
                    checked: d.num(i, "checked") as u32,
                    group: d.num(i, "group") as u32,
                    layers: d.num(i, "layers") as u32,
                    calc_massa: d.bol(i, "calcMassInertia"),
                    stored_inertia: d.num(i, "storedInertia"),
                    formas: d.lista(i, "memberShapes").iter().map(|x| r(refe(x))).collect(),
                    arbs: vec![],
                    next: r(d.refe(i, "next")),
                    prev: r(d.refe(i, "prev")),
                    no_espaco: d.bruto(i, "space") != "-",
                    ao_acordar: 0,
                    jogo: Extra { paraquedas: NIL, ..Default::default() },
                };
                // lista de árbitros: da sentinela em diante até voltar nela
                let sent = d.refe(i, "arbiters").unwrap();
                let mut q = d.refe(sent, "next").unwrap();
                while !d.bol(q, "sentinel") {
                    c.arbs.push(r(d.refe(q, "arbiter")));
                    q = d.refe(q, "next").unwrap();
                }
                if d.bruto(i, "onWakeCallback") != "-" {
                    c.ao_acordar = if i == braco {
                        1
                    } else if i == peso {
                        2
                    } else {
                        3
                    };
                }
                if o.classe != "RigidBody" {
                    let mat = d.texto(i, "material");
                    let e = &mut c.jogo;
                    e.prev_vel = d.num(i, "prevVel");
                    if o.classe == "Projectile" {
                        e.tipo = PROJETIL;
                        e.mat = PROJETEIS.iter().position(|m| *m == mat).unwrap() as u16;
                        e.prev_v = d.vet(i, "prevV");
                        e.lancado = d.bol(i, "hasLaunched");
                        e.colidiu = d.bol(i, "hasCollided");
                        e.clicou = d.bol(i, "hasClicked");
                        e.cntr = d.num(i, "cntr") as u32;
                        e.massa = d.num(i, "mass");
                        e.paraquedas = r(d.refe(i, "parachuteJoint"));
                    } else {
                        if o.classe == "Character" {
                            e.tipo = PERSONAGEM;
                            e.mat = PERSONAGENS.iter().position(|m| *m == mat).unwrap() as u16;
                        } else {
                            e.tipo = BLOCO_T;
                            e.mat = MATERIAIS.iter().position(|m| m.0 == mat).unwrap_or_else(|| panic!("material {mat}")) as u16;
                        }
                        e.max_life = d.num(i, "maxLife") as i32;
                        e.life = d.num(i, "life") as i32;
                        e.cracked = d.num(i, "crackedLevel") as u32;
                        e.morto = d.bol(i, "isDead");
                        e.fogo = d.bol(i, "isOnFire");
                        e.derrete = d.bol(i, "isMelting");
                        e.eletrico = d.bol(i, "isElectric");
                        e.gelo = d.bol(i, "isFrozen");
                        e.timer = d.num(i, "timer") as i32;
                        e.frame = d.num(i, "frame") as u32;
                        e.prev_ang_vel = d.num(i, "prevAngVel");
                        e.tocando = d.lista(i, "blocksTouching").iter().map(|x| r(refe(x))).collect();
                    }
                }
                s.corpos.push(c);
            }
            "Polygon" | "Circle" | "Segment" => {
                let mat = d.refe(i, "material").unwrap();
                let bb = d.refe(i, "aabb").unwrap();
                let mut f = Forma {
                    tipo: d.num(i, "shapeType") as u8,
                    id: d.num(i, "shapeID") as u32,
                    corpo: r(d.refe(i, "body")),
                    next: r(d.refe(i, "next")),
                    prev: r(d.refe(i, "prev")),
                    rest: d.num(mat, "restitution"),
                    atrito: d.num(mat, "friction"),
                    dens: d.num(mat, "density"),
                    area: d.num(i, "area"),
                    offset: d.vet(i, "offset"),
                    surface_v: d.vet(i, "surface_v"),
                    l: d.num(bb, "l"),
                    b: d.num(bb, "b"),
                    r: d.num(bb, "r"),
                    t: d.num(bb, "t"),
                    ..Default::default()
                };
                match o.classe {
                    "Polygon" => {
                        let cadeia = |campo: &str| {
                            let mut v_ = vec![];
                            let mut q = d.refe(i, campo);
                            while let Some(x) = q {
                                v_.push(x);
                                q = d.refe(x, "next");
                            }
                            v_
                        };
                        f.verts = cadeia("verts").iter().map(|&x| v(d.num(x, "x"), d.num(x, "y"))).collect();
                        f.tverts = cadeia("tVerts").iter().map(|&x| Vert { x: d.num(x, "x"), y: d.num(x, "y"), flag: d.bol(x, "flag") }).collect();
                        let eixo = |x: usize| {
                            let n = d.vet(x, "n");
                            Eixo { nx: n.x, ny: n.y, d: d.num(x, "d") }
                        };
                        f.axes = cadeia("axes").iter().map(|&x| eixo(x)).collect();
                        f.taxes = cadeia("tAxes").iter().map(|&x| eixo(x)).collect();
                    }
                    "Circle" => {
                        f.c = d.vet(i, "c");
                        f.tc = d.vet(i, "tC");
                        f.raio = d.num(i, "r");
                    }
                    _ => {
                        f.sa = d.vet(i, "a");
                        f.sb = d.vet(i, "b");
                        f.sn = d.vet(i, "n");
                        f.raio = d.num(i, "r");
                        f.ta = d.vet(i, "tA");
                        f.tb = d.vet(i, "tB");
                        f.tn = d.vet(i, "tN");
                        f.tnneg = d.vet(i, "tNneg");
                        f.tndotta = d.num(i, "tNdottA");
                    }
                }
                s.formas.push(f);
            }
            "Arbiter" => s.arbs.push(Arbitro {
                a: r(d.refe(i, "a")),
                b: r(d.refe(i, "b")),
                id1: d.num(i, "id1") as u32,
                id2: d.num(i, "id2") as u32,
                stamp: d.num(i, "stamp") as i64,
                contacts: r(d.refe(i, "contacts")),
                next: r(d.refe(i, "next")),
                sleeping: d.bol(i, "sleeping"),
                e: d.num(i, "e"),
                u: d.num(i, "u"),
                target_v: d.vet(i, "target_v"),
            }),
            "Contact" => s.conts.push(Contato {
                p: d.vet(i, "p"),
                n: d.vet(i, "n"),
                r1: d.vet(i, "r1"),
                r2: d.vet(i, "r2"),
                r1n: d.vet(i, "r1n"),
                r2n: d.vet(i, "r2n"),
                dist: d.num(i, "dist"),
                n_mass: d.num(i, "nMass"),
                t_mass: d.num(i, "tMass"),
                bounce: d.num(i, "bounce"),
                jn_acc: d.num(i, "jnAcc"),
                jt_acc: d.num(i, "jtAcc"),
                j_bias: d.num(i, "jBias"),
                bias: d.num(i, "bias"),
                hash: d.num(i, "hash") as i64 as u32,
                updated: d.bol(i, "updated"),
                next: r(d.refe(i, "next")),
            }),
            "BodyContact" => s.bcs.push(ContatoCorpos {
                a: r(d.refe(i, "bodyA")),
                b: r(d.refe(i, "bodyB")),
                stamp: d.num(i, "stamp") as i64,
                count: d.num(i, "contactCount") as i32,
                start: d.bol(i, "startContact"),
                end: d.bol(i, "endContact"),
                sentinel: d.bol(i, "sentinel"),
                next: r(d.refe(i, "next")),
                prev: r(d.refe(i, "prev")),
            }),
            "PinJoint" => s.juntas.push(Junta {
                a: r(d.refe(i, "a")),
                b: r(d.refe(i, "b")),
                anchr1: d.vet(i, "anchr1"),
                anchr2: d.vet(i, "anchr2"),
                r1: d.vet(i, "r1"),
                r2: d.vet(i, "r2"),
                n: d.vet(i, "n"),
                n_mass: d.num(i, "nMass"),
                j_bias: d.num(i, "jBias"),
                dist: d.num(i, "dist"),
                bias: d.num(i, "bias"),
                jn_acc: d.num(i, "jnAcc"),
                next: r(d.refe(i, "next")),
                prev: r(d.refe(i, "prev")),
            }),
            _ => {}
        }
    }
    // Space
    let sp = d.refe(game, "space").unwrap();
    s.active_bodies = r(d.refe(sp, "activeBodies"));
    s.static_bodies = r(d.refe(sp, "staticBodies"));
    s.active_shapes = r(d.refe(sp, "activeShapes"));
    s.static_shapes = r(d.refe(sp, "staticShapes"));
    s.arbiters = r(d.refe(sp, "arbiters"));
    s.joints = r(d.refe(sp, "joints"));
    s.body_contacts = r(d.refe(sp, "bodyContacts"));
    s.stamp = d.num(sp, "stamp") as u32;
    s.sframe = d.num(sp, "frame") as u32;
    s.accumulator = d.num(sp, "accumulator") as u32;
    s.has_stepped = d.bol(sp, "hasStepped");
    s.massless = d.vet(sp, "masslessForce");
    s.force = d.vet(sp, "force");
    s.calcdamping = d.num(sp, "calcdamping");
    s.dt = d.num(sp, "dt");
    s.pps = d.num(sp, "pps") as u32;
    s.speed = d.num(sp, "_speed");
    s.delta_time = d.num(sp, "deltaTime");
    s.iterations = d.num(sp, "iterations") as u32;
    s.func_interval = d.num(sp, "funcInterval") as u32;
    s.default_static = r(d.refe(sp, "defaultStaticBody"));
    let est = |c: &str| d.est[c];
    s.contact_pool = r(refe(est("Contact.contactPool")));
    s.arbiter_pool = r(refe(est("Arbiter.arbiterPool")));
    s.bc_pool = r(refe(est("BodyContact.bodyContactPool")));
    s.next_body_id = valor(est("RigidBody.nextBodyID")) as u32;
    s.next_shape_id = valor(est("GeometricShape.nextShapeID")) as u32;
    // bodyContactDict: todo contato de corpos que está na lista está no dicionário
    let mut q = s.bcs[s.body_contacts as usize].next;
    while !s.bcs[q as usize].sentinel {
        let (a, b) = (s.corpos[s.bcs[q as usize].a as usize].id, s.corpos[s.bcs[q as usize].b as usize].id);
        s.dict.push((if a < b { a << 16 | b } else { b << 16 | a }, q));
        q = s.bcs[q as usize].next;
    }
    // Game e Trebuchet
    let estado = |f: usize| match d.texto(f, "_curState") {
        "starting" | "loaded" => 0u8,
        "playing" | "launching" => 1,
        _ => 2,
    };
    let fsm = d.refe(game, "fsm").unwrap();
    let tfsm = d.refe(treb, "fsm").unwrap();
    let area = d.refe(game, "worldArea").unwrap();
    let world = d.refe(game, "world").unwrap();
    let cam = d.refe(world, "_cameraPos").unwrap();
    let j = &mut s.jogo;
    j.frame = d.num(game, "frame") as u32;
    j.estado = estado(fsm);
    j.shots = d.num(game, "shots") as i32;
    j.atraso = d.num(game, "startDelay");
    j.terreno = d.num(game, "terrainOffset");
    j.mortos = d.num(game, "peopleKilled") as i32;
    j.total = d.num(game, "totalPeople") as i32;
    j.blocks = d.lista(game, "blocks").iter().map(|x| r(refe(x))).collect();
    j.projectiles = d.lista(game, "projectiles").iter().map(|x| r(refe(x))).collect();
    j.largura = d.num(area, "width");
    j.altura = d.num(area, "height");
    j.cur_proj = valor(est("Game.curProjectileIndex")) as u16;
    j.tx = d.num(treb, "_x");
    j.ty = d.num(treb, "_y");
    j.braco = pos[braco];
    j.peso = pos[peso];
    j.carregado = r(carregado);
    j.junta_proj = r(d.refe(treb, "_projectileJoint"));
    j.proj_mat = PROJETEIS.iter().position(|m| *m == d.texto(treb, "_projectileMaterial")).unwrap() as u16;
    j.testado = estado(tfsm);
    j.tprev = match d.texto(tfsm, "_prevState") {
        "launching" => 1,
        "released" => 2,
        "loaded" => 0,
        _ => 255,
    };
    let pb = s.corpos[pos[braco] as usize].p;
    j.braco_tx = twips(pb.x);
    j.braco_ty = twips(pb.y);
    j.cam = [d.num(cam, "x"), d.num(cam, "y"), d.num(world, "_cameraZoom")];
    j.sorteio = valor(est("sorteio")) as u32;
    j.seed_cntr = valor(est("ParticleEngine._seedCntr")) as u32;
    j.random_ini = est("Random.seed") != "-";
    if j.random_ini {
        j.pseed = valor(est("Random.seed")) as i64 as u32;
    }
    s
}
