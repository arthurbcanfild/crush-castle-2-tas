//! motor <swf> rodar <filme.txt> [até=N] [cada=K] [semente=S] [desenhar=1] [corpos=1]
mod jogo;
mod render;
use jogo::*;

/// Filme: uma ação por linha, "quadro ação [x y]"; # comenta. A ação vale antes de rodar aquele quadro.
fn ler_filme(f: &str) -> Vec<(u32, Acao)> {
    let mut v = vec![];
    for l in std::fs::read_to_string(f).expect("filme").lines() {
        let p: Vec<&str> = l.split('#').next().unwrap().split_whitespace().collect();
        if p.is_empty() {
            continue;
        }
        let xy = || (p[2].parse().unwrap(), p[3].parse().unwrap());
        let a = match p[1] {
            "mover" => Acao::Mover(xy().0, xy().1),
            "clique" => Acao::Clique(xy().0, xy().1),
            "espaco" => Acao::Espaco,
            "esquerda" => Acao::Esquerda,
            "direita" => Acao::Direita,
            "r" => Acao::R,
            o => panic!("ação desconhecida: {o}"),
        };
        v.push((p[0].parse().unwrap(), a));
    }
    v
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let op = |n: &str, d: i64| {
        a.iter().find_map(|x| x.strip_prefix(&format!("{n}="))).map_or(d, |v| v.parse().unwrap())
    };
    match a[2].as_str() {
        "rodar" => {
            let filme = ler_filme(&a[3]);
            let mut j = Jogo::abrir(&a[1], op("semente", 0));
            j.desenhar = op("desenhar", 0) == 1;
            let (ate, cada) = (op("ate", 1000) as u32, op("cada", 0) as u32);
            let mut ant = Estado::default();
            let t0 = std::time::Instant::now();
            while j.quadro < ate {
                let q1 = j.quadro + 1;
                for (_, x) in filme.iter().filter(|(q, _)| *q == q1) {
                    j.agir(*x);
                }
                j.passo();
                let e = j.estado();
                let s = |e: &Estado| format!("{:?}", Estado { quadro_fase: 0.0, ..e.clone() });
                let muda = s(&e) != s(&ant);
                if muda || cada > 0 && j.quadro % cada == 0 {
                    let c = j.corpos();
                    println!(
                        "{} fase={} {}|{}|{} mortos={}/{} tiros={} corpos={} digital={:016x}",
                        j.quadro, e.quadro_fase, e.tela, e.partida, e.trabuco, e.mortos, e.total, e.tiros, c.len(), digital(&c)
                    );
                }
                ant = e;
            }
            if op("corpos", 0) == 1 {
                for c in j.corpos() {
                    println!("{c:?}");
                }
            }
            eprintln!("{} quadros em {:.2}s", j.quadro, t0.elapsed().as_secs_f64());
        }
        o => panic!("modo desconhecido: {o}"),
    }
}
