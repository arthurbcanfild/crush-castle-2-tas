#!/usr/bin/env python3
"""Mede no motor como trocar de projétil na roda: onde clicar e em que quadro (contado a partir do R).

Só para medir: libera todos os projéteis mexendo no jogo salvo (comando `por`), o que não vale num filme.
Grava saida/roda.json: para cada seção inicial da roda (0 pedreiro, 1 técnico, 2 mago) e cada projétil,
a lista de cliques [quadro após o R, x, y] mais cedo que troca para ele.
"""
import json, os, sys
from rota import Motor, estados, entrar

PROJ = ["rw", "rwc", "rs", "rsc", "ri", "ric", "rb", "rbc", "rfb", "rpb", "rrb", "rf", "rl", "rr", "ra", "rp"]
SECAO = [0] * 6 + [1] * 5 + [2] * 5
CAST = (522, 176)
DIR = (473, 520)
ESQ = (341, 520)


def ret(linhas, nome):
    for l in linhas:
        if l.split(" ")[0].endswith(":" + nome):
            p = l.rsplit(" ", 5)
            return [float(x) for x in p[1:5]]


def material(linhas):
    for l in linhas:
        if l.startswith("game.trebuchet._projectileMaterial"):
            return l.split("= ")[1].strip()


def medir(m, r0, sec0):
    """Estamos no quadro r0+58 (o R foi no r0). Devolve {projétil: [[df, x, y], ...]}."""
    res = {}
    # quadro mais cedo em que cada botão de girar funciona
    gira = {}
    for nome, b in (("dir", DIR), ("esq", ESQ)):
        for df in range(59, 70):
            t = m.cmd(f"testar {r0 + df} num=game.hud._curWheelSection | {r0 + df} clique {b[0]} {b[1]}")
            if any(l.startswith("game.hud._curWheelSection") and int(float(l.split("= ")[1])) != sec0 for l in t):
                gira[nome] = [df, b[0], b[1]]
                break
    print(f"  seção {sec0}: girar {gira}", flush=True)
    for p in range(15):
        if SECAO[p] == sec0:
            pre = []
        else:
            pre = [gira["dir" if (SECAO[p] - sec0) % 3 == 1 else "esq"]]
        achou = None
        ini = pre[-1][0] + 1 if pre else 59
        ac = "; ".join(f"{r0 + d} clique {x} {y}" for d, x, y in pre)
        for df in range(ini, ini + 16):
            t = m.cmd(f"testar {r0 + df - 1} filhos=game.hud.shotWheel_mc:2 | {ac}")
            rt = ret(t, f"btn{p:02d}")
            if not rt:
                continue
            cx = (rt[0] + rt[2]) / 2
            pontos = [(cx, (rt[1] + rt[3]) / 2), (cx, rt[1] + 6), (cx, rt[3] - 6), (rt[0] + 6, (rt[1] + rt[3]) / 2), (rt[2] - 6, (rt[1] + rt[3]) / 2)]
            for x, y in pontos:
                if not (0 < x < 800 and 0 < y < 550):
                    continue
                t = m.cmd(f"testar {r0 + df} txt=game.trebuchet._projectileMaterial | {ac}; {r0 + df} clique {x:.0f} {y:.0f}")
                if material(t) == PROJ[p]:
                    achou = pre + [[df, round(x), round(y)]]
                    break
            if achou:
                break
        res[p] = achou
        print(f"  seção {sec0} -> projétil {p} ({PROJ[p]}): {achou}", flush=True)
    return res


def main():
    m = Motor()
    filme = [l.strip() for l in open("filmes/ate-castelo5.txt") if l.strip()]
    q = max(int(l.split()[0]) for l in filme)
    m.cmd(f"ir {q} | " + "; ".join(filme))
    print(m.cmd("por saveObject.provincesUnlocked 15"))
    # entra e sai uma vez: o jogo "descobre" as províncias novas (e escolhe sozinho o último projétil)
    q = entrar(m, [], q, 5)
    e = estados(m.cmd(f"ir {q + 3} | {q + 1} clique 608 521; {q + 2} clique 455 334"))
    assert e[-1]["tela"] == "main_map", e
    q += 3
    tudo = {}
    for alvo in (6, 0, None):
        q = entrar(m, [], q, 5)
        e = estados(m.cmd(f"ir {q + 59} | {q + 1} r"))
        r0 = q + 1
        sec0 = int(float(m.cmd("num game.hud._curWheelSection")[0].split("= ")[1]))
        print(f"R no quadro {r0}; estado no quadro {r0 + 58}: {e[-1]}; seção {sec0}", flush=True)
        tudo[sec0] = medir(m, r0, sec0)
        os.makedirs("saida", exist_ok=True)
        json.dump(tudo, open("saida/roda.json", "w"), indent=1)
        if alvo is None:
            break
        # escolhe um projétil de outra seção, volta ao mapa e entra de novo: a roda passa a abrir nela
        ac = "; ".join(f"{r0 + d} clique {x} {y}" for d, x, y in tudo[sec0][alvo])
        fim = r0 + tudo[sec0][alvo][-1][0]
        e = estados(m.cmd(f"ir {fim + 3} | {ac}; {fim + 1} clique 608 521; {fim + 2} clique 455 334"))
        assert e[-1]["tela"] == "main_map", e
        q = fim + 3


main()
