//! Simulador rápido do Crush the Castle 2: cópia da física e das regras do jogo em Rust.
//! Parte de um estado gravado pelo motor (Ruffle) e tem de dar o mesmo resultado, bit a bit.
//!
//! uso:
//!   rapido comparar <despejo> <traço> <filme>
//!       roda a partir do despejo aplicando o filme e confere cada quadro com o traço do motor.
mod busca;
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
            // rapido buscar <despejo> q0=<quadro do despejo> [tiros=N] [feixe=N] [l=N] [rmin=N] [rmax=N]
            //        [horizonte=N] [limite=N] [mostrar=N] [troca=P:Q]
            let mut base = carga::carregar(&std::fs::read_to_string(&a[2]).unwrap());
            base.entrada();
            let q0 = op("q0", 0) as u32;
            let cfg = busca::Config {
                nl: op("l", 4) as u32,
                rmin: op("rmin", 10) as u32,
                rmax: op("rmax", 110) as u32,
                horizonte: op("horizonte", 400) as u32,
                tiros: op("tiros", 1) as u32,
                feixe: op("feixe", 8) as usize,
                guardar: op("mostrar", 15) as usize,
                // corte=Q: só interessam soluções que terminem antes do quadro Q
                limite: (q0 + op("limite", 1500) as u32).min(op("corte", i64::MAX >> 33) as u32),
                // seq=P@A,P@A: antes do tiro 2, 3... troca para o projétil P, A quadros depois da recarga ("-" = não troca)
                seq: a.iter().find_map(|x| x.strip_prefix("seq=")).map_or(vec![], |t| {
                    t.split(',').map(|x| x.split_once('@').map(|(p, d)| (p.parse().unwrap(), d.parse().unwrap()))).collect()
                }),
            };
            let t0 = std::time::Instant::now();
            // troca=P:Q — no quadro Q (do motor) o projétil P é escolhido na roda (o piloto põe os cliques no filme)
            let mut q = q0 + 1;
            if let Some(t) = a.iter().find_map(|x| x.strip_prefix("troca=")) {
                let (p, f) = t.split_once(':').unwrap();
                let (p, f): (u16, u32) = (p.parse().unwrap(), f.parse().unwrap());
                while q < f {
                    base.quadro();
                    base.passo_camera();
                    q += 1;
                }
                assert!(base.jogo.estado == jogo::PLAYING, "a roda só abre com a partida valendo");
                base.escolher(p);
            }
            let r = busca::buscar(base, q, &cfg);
            let dt = t0.elapsed().as_secs_f64();
            println!("primeiro quadro com trabuco à vista: {}", r.primeiro);
            println!("{} tiros em {dt:.2}s = {:.0} tiros/min; {} quadros = {:.0} quadros/s; {} soluções guardadas", r.tiros, r.tiros as f64 / dt * 60.0, r.quadros, r.quadros as f64 / dt, r.solucoes.len());
            for s in &r.solucoes {
                let ac: Vec<String> = s.acoes.iter().map(|(q, a)| format!("{q} {a}")).collect();
                println!("CAND fim={} tiros={} | {}", s.fim, s.acoes.iter().filter(|x| x.1 == "espaco").count() / 2, ac.join("; "));
            }
        }
        _ => eprintln!("modo desconhecido"),
    }
}
