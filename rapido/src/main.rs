//! Simulador rápido do Crush the Castle 2: cópia da física e das regras do jogo em Rust.
//! Parte de um estado gravado pelo motor (Ruffle) e tem de dar o mesmo resultado, bit a bit.
//!
//! uso:
//!   rapido comparar <despejo> <traço> <filme>
//!       roda a partir do despejo aplicando o filme e confere cada quadro com o traço do motor.
mod carga;
mod fisica;
mod jogo;
mod materiais;

use fisica::*;

/// Ações do filme que valem dentro do castelo: (quadro, ação).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Acao {
    Espaco,
    Escolher(u16),
    Detonar,
}
fn ler_filme(arq: &str) -> Vec<(u32, Acao)> {
    let mut v = vec![];
    for l in std::fs::read_to_string(arq).unwrap().lines() {
        for parte in l.split('#').next().unwrap().split(';') {
            let p: Vec<&str> = parte.split_whitespace().collect();
            if p.len() < 2 {
                continue;
            }
            let q: u32 = p[0].parse().unwrap();
            match p[1] {
                "espaco" => v.push((q, Acao::Espaco)),
                "escolher" => v.push((q, Acao::Escolher(p[2].parse().unwrap()))),
                "detonar" => v.push((q, Acao::Detonar)),
                _ => {}
            }
        }
    }
    v
}
fn agir(s: &mut Sim, a: Acao) {
    match a {
        Acao::Espaco => s.next_trebuchet_state(),
        Acao::Escolher(i) => s.escolher(i),
        Acao::Detonar => s.detonar(),
    }
}
/// Corpos móveis na ordem interna, no formato do traço do motor.
fn linhas(s: &Sim) -> Vec<String> {
    let mut v = vec![];
    let mut b = s.active_bodies;
    while b != NIL {
        let c = &s.corpos[b as usize];
        v.push(format!(
            "{} {:016x} {:016x} {:016x} {:016x} {:016x} {:016x} {}",
            c.id, c.p.x.to_bits(), c.p.y.to_bits(), c.a.to_bits(), c.v.x.to_bits(), c.v.y.to_bits(), c.w.to_bits(), c.dorme as u8
        ));
        b = c.next;
    }
    v
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let op = |n: &str, d: i64| a.iter().find_map(|x| x.strip_prefix(&format!("{n}="))).map_or(d, |v| v.parse().unwrap());
    match a[1].as_str() {
        "comparar" => {
            let mut s = carga::carregar(&std::fs::read_to_string(&a[2]).unwrap());
            let traco = std::fs::read_to_string(&a[3]).unwrap();
            let filme = ler_filme(&a[4]);
            s.entrada();
            // blocos do traço: cabeçalho "Q n ..." + linhas dos corpos
            let mut blocos: Vec<(u32, &str, Vec<&str>)> = vec![];
            for l in traco.lines() {
                if let Some(r) = l.strip_prefix("Q ") {
                    blocos.push((r.split(' ').next().unwrap().parse().unwrap(), l, vec![]));
                } else {
                    blocos.last_mut().unwrap().2.push(l);
                }
            }
            let mut ok = 0;
            let mut cam_dif = 0;
            let t0 = std::time::Instant::now();
            for (q, cab, corpos) in &blocos {
                if *q <= op("de", 0) as u32 {
                    continue;
                }
                for (_, x) in filme.iter().filter(|(f, _)| f == q) {
                    agir(&mut s, *x);
                }
                s.quadro();
                s.passo_camera();
                let meu = linhas(&s);
                let igual = meu.len() == corpos.len() && meu.iter().zip(corpos).all(|(x, y)| x == y);
                let sort = format!("sorteio={:08x}", s.jogo.sorteio);
                let sort_ok = cab.contains(&sort);
                let cam_ok = cab.contains(&format!("cam={:?}", s.jogo.cam));
                if !cam_ok {
                    cam_dif += 1;
                    if cam_dif <= 3 {
                        println!("câmera diferente no quadro {q}: motor {} rapido {:?}", cab.split("cam=").nth(1).unwrap_or("?"), s.jogo.cam);
                    }
                }
                if op("ver", 0) == 1 {
                    println!("{cab}\n   rapido: estado={} trabuco={} mortos={} cam={:?} visivel={}", s.jogo.estado, s.jogo.testado, s.jogo.mortos, s.jogo.cam, s.trabuco_visivel());
                }
                if !igual || !sort_ok {
                    println!("DIVERGIU no quadro {q} (iguais até aqui: {ok} quadros){}", if sort_ok { "" } else { " — sorteio diferente" });
                    println!("motor : {cab}\nrapido: {sort} corpos={}", meu.len());
                    let mut n = 0;
                    for k in 0..meu.len().max(corpos.len()) {
                        let (x, y) = (meu.get(k).map_or("-", |x| x.as_str()), corpos.get(k).copied().unwrap_or("-"));
                        if x != y && n < 6 {
                            println!("  corpo {k}\n    motor  {y}\n    rapido {x}");
                            n += 1;
                        }
                    }
                    std::process::exit(1);
                }
                ok += 1;
            }
            println!("IGUAL em {ok} quadros, câmera diferente em {cam_dif} ({:.3}s) mortos={}/{} fim={} mortes={:?} inexato={}", t0.elapsed().as_secs_f64(), s.jogo.mortos, s.jogo.total, s.jogo.fim, s.jogo.mortes, s.jogo.inexato);
        }
        "buscar" => {
            // rapido buscar <despejo> q0=<quadro do despejo> [l=N] [rmin=N] [rmax=N] [limite=N]
            // Um tiro só: testa cada quadro de lançamento e de soltura e lista os que terminam antes.
            let mut base = carga::carregar(&std::fs::read_to_string(&a[2]).unwrap());
            base.entrada();
            let q0 = op("q0", 0) as u32;
            let (nl, rmin, rmax, limite) = (op("l", 12) as u32, op("rmin", 20) as u32, op("rmax", 80) as u32, op("limite", 700) as u32);
            let t0 = std::time::Instant::now();
            // anda até o primeiro quadro em que o trabuco aparece (antes disso o espaço não lança)
            let mut q = q0 + 1;
            while !base.trabuco_visivel() {
                base.quadro();
                base.passo_camera();
                q += 1;
            }
            let primeiro = q;
            let mut partidas = vec![];
            for _ in 0..nl {
                partidas.push((q, base.clone()));
                base.quadro();
                base.passo_camera();
                q += 1;
            }
            let quadros = std::sync::atomic::AtomicU64::new(0);
            let res = std::sync::Mutex::new(Vec::<(u32, u32, u32, u32)>::new());
            let fila = std::sync::Mutex::new(partidas);
            std::thread::scope(|sc| {
                for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
                    sc.spawn(|| loop {
                        let Some((l, mut s)) = fila.lock().unwrap().pop() else { break };
                        s.next_trebuchet_state();
                        let mut n = 0u64;
                        for r in l + 1..=l + rmax {
                            s.quadro();
                            s.passo_camera();
                            n += 1;
                            if r < l + rmin {
                                continue;
                            }
                            let mut t = s.clone();
                            t.next_trebuchet_state();
                            let mut qq = r;
                            while t.jogo.fim == 0 && qq < q0 + limite {
                                t.quadro();
                                t.passo_camera();
                                qq += 1;
                                n += 1;
                            }
                            // quadro do motor em que a partida acaba
                            let fim = if t.jogo.fim == 0 { 0 } else { q0 + t.jogo.fim - 1 };
                            res.lock().unwrap().push((fim, l, r, t.jogo.mortos as u32));
                        }
                        quadros.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
                    });
                }
            });
            let mut res = res.into_inner().unwrap();
            let dt = t0.elapsed().as_secs_f64();
            let n = quadros.into_inner();
            let ganhos = res.iter().filter(|x| x.0 != 0).count();
            println!("primeiro quadro com trabuco à vista: {primeiro}");
            println!("{} tiros em {dt:.2}s = {:.0} tiros/min; {n} quadros = {:.0} quadros/s; {ganhos} tiros derrubam o castelo", res.len(), res.len() as f64 / dt * 60.0, n as f64 / dt);
            res.sort_by_key(|x| (x.0 == 0, x.0, x.1, x.2));
            for (fim, l, r, m) in res.iter().take(op("mostrar", 15) as usize) {
                println!("CAND fim={fim} mortos={m} | {l} espaco; {r} espaco");
            }
        }
        _ => eprintln!("modo desconhecido"),
    }
}
