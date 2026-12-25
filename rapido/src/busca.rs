//! Busca de tiros num castelo: um ou mais tiros, em feixe.
//!
//! Cada tiro tem duas escolhas: o quadro de lançar e o de soltar. Depois de soltar, o próximo tiro só
//! pode ser carregado quando o trabuco sai da tela (a câmera vai para o castelo). A busca testa todas as
//! solturas de cada lançamento; os estados que não derrubaram o castelo viram pontos de partida do
//! tiro seguinte, e só os mais promissores (mais mortes, menos vida sobrando) continuam.

use crate::fisica::*;
use crate::jogo::*;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

#[derive(Clone)]
pub struct Config {
    /// quantos quadros de lançamento testar em cada tiro
    pub nl: u32,
    /// soltar entre rmin e rmax quadros depois de lançar
    pub rmin: u32,
    pub rmax: u32,
    /// desistir de um tiro tantos quadros depois de soltar
    pub horizonte: u32,
    /// número máximo de tiros
    pub tiros: u32,
    /// quantos estados seguem para o tiro seguinte
    pub feixe: usize,
    /// quantas soluções guardar
    pub guardar: usize,
    /// não passar deste quadro (do motor)
    pub limite: u32,
    /// troca de projétil antes do tiro 2, 3...: (projétil, quadros depois da recarga em que a troca pega)
    pub seq: Vec<Option<(u16, u32)>>,
}

/// nome da ação "trocar para o projétil P" (o piloto transforma nos cliques da roda)
pub const TROCA: [&str; 16] = [
    "troca0", "troca1", "troca2", "troca3", "troca4", "troca5", "troca6", "troca7", "troca8", "troca9", "troca10", "troca11", "troca12", "troca13",
    "troca14", "troca15",
];

#[derive(Clone)]
pub struct No {
    pub s: Sim,
    /// próximo quadro do motor a simular
    pub q: u32,
    pub acoes: Vec<(u32, &'static str)>,
}

#[derive(Clone, Debug)]
pub struct Solucao {
    pub fim: u32,
    pub acoes: Vec<(u32, &'static str)>,
}

pub struct Resultado {
    pub solucoes: Vec<Solucao>,
    pub quadros: u64,
    pub tiros: u64,
    pub primeiro: u32,
}

fn passo(s: &mut Sim, q: &mut u32) {
    s.quadro();
    s.passo_camera();
    *q += 1;
}

/// Nota de um estado que não terminou: mais mortes primeiro, depois menos vida somada das pessoas vivas.
fn nota(s: &Sim) -> (i32, i64) {
    let mut vida = 0i64;
    for &b in &s.jogo.blocks {
        let e = &s.corpos[b as usize].jogo;
        if e.tipo == PERSONAGEM {
            vida += e.life.max(0) as i64;
        }
    }
    (s.jogo.mortos, -vida)
}

/// Tudo parado? (nenhum corpo móvel acordado: nada mais muda sem outro tiro)
fn parado(s: &Sim) -> bool {
    let mut b = s.active_bodies;
    while b != NIL {
        if !s.corpos[b as usize].dorme {
            return false;
        }
        b = s.corpos[b as usize].next;
    }
    true
}

struct Comum<'a> {
    cfg: &'a Config,
    /// quadro de corte: tiros que passarem dele não interessam mais
    corte: AtomicU32,
    sol: Mutex<Vec<Solucao>>,
    quadros: AtomicU64,
    tiros: AtomicU64,
}

impl Comum<'_> {
    fn achou(&self, fim: u32, acoes: Vec<(u32, &'static str)>) {
        let mut v = self.sol.lock().unwrap();
        v.push(Solucao { fim, acoes });
        v.sort_by_key(|x| x.fim);
        v.truncate(self.cfg.guardar);
        if v.len() == self.cfg.guardar {
            self.corte.fetch_min(v.last().unwrap().fim, Ordering::Relaxed);
        }
    }
}

/// Expande um nó: carrega (se já atirou), espera o trabuco aparecer e testa lançamentos e solturas.
/// Devolve os estados que podem receber mais um tiro, com a nota.
fn expandir(no: &No, c: &Comum, continua: bool, nivel: u32) -> (Vec<((i32, i64), No)>, u32) {
    let cfg = c.cfg;
    let mut s = no.s.clone();
    let mut q = no.q;
    let mut acoes = no.acoes.clone();
    let mut n = 0u64;
    if s.jogo.testado == RELEASED {
        acoes.push((q, "espaco"));
        s.next_trebuchet_state();
        if let Some(Some((p, atraso))) = cfg.seq.get(nivel as usize - 2).copied() {
            if p != s.jogo.cur_proj {
                for _ in 0..atraso {
                    if q >= c.corte.load(Ordering::Relaxed) || s.jogo.fim != 0 {
                        return (vec![], 0);
                    }
                    passo(&mut s, &mut q);
                    n += 1;
                }
                assert!(s.jogo.testado == LOADED, "troca com o trabuco sem carga");
                s.escolher(p);
                acoes.push((q, TROCA[p as usize]));
            }
        }
    }
    while !(s.jogo.testado == LOADED && s.trabuco_visivel()) {
        if q >= c.corte.load(Ordering::Relaxed) || s.jogo.fim != 0 {
            return (vec![], 0);
        }
        passo(&mut s, &mut q);
        n += 1;
    }
    let primeiro = q;
    // estados logo antes de cada soltura possível
    let mut tarefas: Vec<(Sim, u32, u32)> = vec![];
    for _ in 0..cfg.nl {
        let l = q;
        let mut t = s.clone();
        t.next_trebuchet_state();
        let mut qq = q;
        for d in 1..=cfg.rmax {
            passo(&mut t, &mut qq);
            n += 1;
            if t.jogo.fim != 0 {
                break;
            }
            if d >= cfg.rmin {
                tarefas.push((t.clone(), l, qq));
            }
        }
        passo(&mut s, &mut q);
        n += 1;
    }
    c.quadros.fetch_add(n, Ordering::Relaxed);
    let fila = Mutex::new(tarefas);
    let saida = Mutex::new(vec![]);
    std::thread::scope(|sc| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            sc.spawn(|| {
                loop {
                    let Some((mut t, l, r)) = fila.lock().unwrap().pop() else { break };
                    let mut ac = acoes.clone();
                    ac.push((l, "espaco"));
                    ac.push((r, "espaco"));
                    t.next_trebuchet_state();
                    let mut qq = r;
                    let mut n = 0u64;
                    let mut recarga: Option<No> = None;
                    let ate = (r + cfg.horizonte).min(cfg.limite);
                    while t.jogo.fim == 0 && qq < ate && qq < c.corte.load(Ordering::Relaxed) {
                        passo(&mut t, &mut qq);
                        n += 1;
                        if continua && recarga.is_none() && t.jogo.testado == RELEASED && !t.trabuco_visivel() {
                            recarga = Some(No { s: t.clone(), q: qq, acoes: ac.clone() });
                        }
                        if n % 30 == 0 && parado(&t) {
                            break;
                        }
                    }
                    c.quadros.fetch_add(n, Ordering::Relaxed);
                    c.tiros.fetch_add(1, Ordering::Relaxed);
                    if t.jogo.fim != 0 {
                        // quadro do motor em que a partida passa a "ended": o último simulado
                        c.achou(qq - 1, ac);
                    } else if let Some(no) = recarga {
                        saida.lock().unwrap().push((nota(&t), no));
                    }
                }
            });
        }
    });
    (saida.into_inner().unwrap(), primeiro)
}

/// `q`: próximo quadro do motor a simular a partir de `base`.
pub fn buscar(base: Sim, q: u32, cfg: &Config) -> Resultado {
    let c = Comum { cfg, corte: AtomicU32::new(cfg.limite), sol: Mutex::new(vec![]), quadros: AtomicU64::new(0), tiros: AtomicU64::new(0) };
    let mut feixe = vec![No { s: base, q, acoes: vec![] }];
    let mut primeiro = 0;
    for nivel in 1..=cfg.tiros {
        let mut cands = vec![];
        for no in &feixe {
            let (mut v, p) = expandir(no, &c, nivel < cfg.tiros, nivel);
            if nivel == 1 {
                primeiro = p;
            }
            cands.append(&mut v);
        }
        // os mais promissores primeiro; entre notas iguais, o que recarrega mais cedo
        cands.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.q.cmp(&b.1.q)));
        let mut novo: Vec<No> = vec![];
        let mut vistas: Vec<((i32, i64), u32)> = vec![];
        for (nt, no) in cands {
            // variedade: no máximo 2 estados com a mesma nota
            let k = vistas.iter().filter(|x| x.0 == nt).count();
            if k >= 2 {
                continue;
            }
            vistas.push((nt, no.q));
            novo.push(no);
            if novo.len() >= cfg.feixe {
                break;
            }
        }
        let (ns, melhor) = {
            let v = c.sol.lock().unwrap();
            (v.len(), v.first().map_or(0, |x| x.fim))
        };
        eprintln!("tiro {nivel}: {ns} soluções (melhor fim={melhor}), {} estados seguem, {} tiros simulados", novo.len(), c.tiros.load(Ordering::Relaxed));
        feixe = novo;
        if feixe.is_empty() {
            break;
        }
    }
    Resultado { solucoes: c.sol.into_inner().unwrap(), quadros: c.quadros.into_inner(), tiros: c.tiros.into_inner(), primeiro }
}
