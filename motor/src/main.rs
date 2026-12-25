//! motor <swf> rodar <filme.txt> [até=N] [cada=K] [semente=S] [desenhar=1] [corpos=1]
mod jogo;
mod render;
use jogo::*;

/// Filme: uma ação por linha, "quadro ação [x y]"; # comenta. A ação vale antes de rodar aquele quadro.
fn ler_filme(f: &str) -> Vec<(u32, Acao)> {
    ler_acoes(&std::fs::read_to_string(f).expect("filme"))
}

/// Mesmo formato do filme; aceita também ';' no lugar da quebra de linha.
fn ler_acoes(s: &str) -> Vec<(u32, Acao)> {
    let mut v = vec![];
    for l in s.split(['\n', ';']) {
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
                    for c in a.iter().filter_map(|x| x.strip_prefix("ret=")) {
                        println!("  {c} = {:?} sorteio={:08x}", j.retangulo(c), j.sorteio());
                    }
                    for c in a.iter().filter_map(|x| x.strip_prefix("num=")) {
                        println!("  {c} = {}", ruffle_core::tas::numeros(&mut j.pl.lock().unwrap(), [c])[0]);
                    }
                    if op("tempo", 0) == 1 {
                        eprintln!("  quadro {} aos {:.2}s", j.quadro, t0.elapsed().as_secs_f64());
                    }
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
        // buscar <prefixo.txt> ate=F0 limite=F1 par=4 : roda o prefixo até o quadro F0 e, para cada linha
        // da entrada ("nome | q ação; q ação"), testa aquela continuação numa cópia do processo (fork).
        "buscar" => {
            use std::io::{BufRead, Write};
            let filme = ler_filme(&a[3]);
            let mut j = Jogo::abrir(&a[1], op("semente", 0));
            let (f0, limite, par) = (op("ate", 600) as u32, op("limite", 1500) as u32, op("par", 4));
            while j.quadro < f0 {
                let q1 = j.quadro + 1;
                for (_, x) in filme.iter().filter(|(q, _)| *q == q1) {
                    j.agir(*x);
                }
                j.passo();
            }
            let fios = std::fs::read_dir("/proc/self/task").unwrap().count();
            assert_eq!(fios, 1, "fork só é seguro com um fio");
            let t0 = std::time::Instant::now();
            let (mut vivos, mut n) = (0, 0);
            for l in std::io::stdin().lock().lines() {
                let l = l.unwrap();
                let Some((nome, resto)) = l.split_once('|') else { continue };
                while vivos >= par {
                    unsafe { libc::wait(std::ptr::null_mut()) };
                    vivos -= 1;
                }
                n += 1;
                vivos += 1;
                if unsafe { libc::fork() } != 0 {
                    continue;
                }
                let suf = ler_acoes(resto);
                let (mut fim, mut mortes) = (0, vec![]);
                let mut ant = 0.0;
                while j.quadro < limite && fim == 0 {
                    let q1 = j.quadro + 1;
                    for (_, x) in suf.iter().filter(|(q, _)| *q == q1) {
                        j.agir(*x);
                    }
                    j.passo();
                    let e = j.estado();
                    if e.mortos > ant {
                        mortes.push(j.quadro);
                        ant = e.mortos;
                    }
                    if e.partida == "ended" {
                        fim = j.quadro;
                    }
                }
                let e = j.estado();
                let s = format!(
                    "{} | fim={} mortos={}/{} tiros={} mortes={:?} digital={:016x}\n",
                    nome.trim(), fim, e.mortos, e.total, e.tiros, mortes, digital(&j.corpos())
                );
                std::io::stdout().write_all(s.as_bytes()).unwrap();
                unsafe { libc::_exit(0) };
            }
            while vivos > 0 {
                unsafe { libc::wait(std::ptr::null_mut()) };
                vivos -= 1;
            }
            let s = t0.elapsed().as_secs_f64();
            eprintln!("{n} tiros em {s:.1}s = {:.0} tiros/min com {par} processos", n as f64 * 60.0 / s);
        }
        o => panic!("modo desconhecido: {o}"),
    }
}
