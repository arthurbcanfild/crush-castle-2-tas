#!/usr/bin/env python3
"""Piloto da rota: encadeia os castelos na ordem do jogo.

Para cada castelo: entra, aperta R, grava o estado (despejo), busca o tiro no simulador rápido,
confere no motor (numa cópia) e, se o fim bater, segue para o mapa e para o próximo castelo.
Guarda o filme e o resultado de cada castelo em saida/rota/rota.json.

uso: python3 ferramentas/rota.py [ate=N] [de=N] [buscar="opções do rapido buscar"]
"""
import json, os, subprocess, sys, time

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
os.chdir(RAIZ)
MOTOR, RAPIDO, SWF, PASTA = "motor/target/release/motor", "rapido/target/release/rapido", "swf/a.swf", "saida/rota"
OP = dict(a.split("=", 1) for a in sys.argv[1:] if "=" in a)
ATE = int(OP.get("ate", 50))
BUSCAR = OP.get("buscar", "l=6 tiros=2 feixe=6 mostrar=6").split()
MAPA, SIM = (608, 521), (455, 334)
PROJ = ["rw", "rwc", "rs", "rsc", "ri", "ric", "rb", "rbc", "rfb", "rpb", "rrb", "rf", "rl", "rr", "ra", "rp"]
SECAO = [0] * 6 + [1] * 5 + [2] * 5
# projéteis que a busca não sabe usar sozinhos (pavio de 7 s, paraquedas, detonador): troca sempre
RUINS = {int(x) for x in OP.get("ruins", "8,9,10").split(",") if x}
# para quais projéteis vale tentar trocar
TROCAS = [int(x) for x in OP.get("trocas", "7,5,6,3").split(",") if x]
RODA = json.load(open("resultados/roda.json")) if os.path.exists("resultados/roda.json") else {}
FASES = json.load(open("fases.json"))


class Motor:
    def __init__(self):
        self.p = subprocess.Popen([MOTOR, SWF, "servir"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)

    def cmd(self, linha):
        self.p.stdin.write(linha + "\n")
        self.p.stdin.flush()
        saida = []
        while True:
            l = self.p.stdout.readline()
            if not l:
                raise RuntimeError("motor morreu em: " + linha)
            l = l.rstrip("\n")
            if l == ".":
                return saida
            saida.append(l)


def estados(linhas):
    """Linhas 'Q fase=.. tela|partida|trabuco mortos=a/b ...' -> lista de dicionários."""
    r = []
    for l in linhas:
        p = l.split()
        if len(p) >= 4 and p[0].isdigit() and "|" in p[2]:
            tela, partida, trabuco = p[2].split("|")
            r.append(dict(q=int(p[0]), tela=tela, partida=partida, trabuco=trabuco, mortos=p[3]))
    return r


def botoes(linhas):
    """Saída de 'filhos map:3' -> {(regiao, provincia_local, castelo): (x, y, visivel)} e regiões do mundo."""
    cast, reg = {}, {}
    for l in linhas:
        nome, x0, y0, x1, y1, vis = l.rsplit(" ", 5)
        c = ((float(x0) + float(x1)) / 2, (float(y0) + float(y1)) / 2, vis == "vis=1")
        partes = [x.split(":")[1] for x in nome.split("/")[1:]]
        if len(partes) == 3 and partes[0].startswith("region") and partes[1].startswith("province"):
            ordem = int(nome.split("/")[3].split(":")[0])
            cast[(int(partes[0][6]), int(partes[1][8]), ordem)] = c
        if len(partes) == 2 and partes[0] == "world_mc" and partes[1].startswith("region"):
            reg[int(partes[1][6])] = (float(x0), float(y0), float(x1), float(y1))
    return cast, reg


PROV_REGIAO = [6, 3, 2, 3, 1]  # províncias por região


def local(prov):
    r = 0
    while prov >= PROV_REGIAO[r]:
        prov -= PROV_REGIAO[r]
        r += 1
    return r, prov


def entrar(m, filme, q, i):
    """No mapa, no quadro q: clica até entrar no castelo i. Devolve o quadro em que entrou (ou None)."""
    prox = FASES[i]
    reg, pl = local(prox["provincia"])
    for espera in range(1, 60):
        cast, regioes = botoes(m.cmd("filhos map:3"))
        x, y, vis = cast[(reg, pl, prox["castelo"])]
        if vis:
            es = estados(m.cmd(f"testar {q + 1} | {q + 1} clique {x:.0f} {y:.0f}"))
            if es and es[-1]["tela"] == "main_game":
                filme.append(f"{q + 1} clique {x:.0f} {y:.0f}")
                m.cmd(f"ir {q + 1} | {q + 1} clique {x:.0f} {y:.0f}")
                return q + 1
            m.cmd(f"ir {q + 1}")
            q += 1
            continue
        # castelo escondido: ou estamos no mapa do mundo (clicar na região) ou ele ainda vai aparecer
        x0, y0, x1, y1 = regioes[reg]
        clicou = False
        if espera == 1:
            for fx, fy in [(0.5, 0.5), (0.4, 0.5), (0.6, 0.5), (0.5, 0.4), (0.5, 0.6), (0.3, 0.3), (0.7, 0.7), (0.3, 0.7), (0.7, 0.3)]:
                cx, cy = x0 + (x1 - x0) * fx, y0 + (y1 - y0) * fy
                t = m.cmd(f"testar {q + 1} filhos=map:1 | {q + 1} clique {cx:.0f} {cy:.0f}")
                if any(f"region{reg}_mc" in l and "vis=1" in l and "world" not in l for l in t):
                    filme.append(f"{q + 1} clique {cx:.0f} {cy:.0f}")
                    m.cmd(f"ir {q + 1} | {q + 1} clique {cx:.0f} {cy:.0f}")
                    q += 1
                    clicou = True
                    print(f"  região {reg}: clique em {cx:.0f},{cy:.0f} no quadro {q}", flush=True)
                    break
        if not clicou:
            m.cmd(f"ir {q + 1}")
            q += 1
    return None


def salvar(filme, rota):
    json.dump(dict(filme=filme, rota=rota), open(f"{PASTA}/rota.json", "w"), indent=1, ensure_ascii=False)
    open(f"{PASTA}/filme.txt", "w").write("\n".join(filme) + "\n")


def main():
    t0 = time.time()
    os.makedirs(PASTA, exist_ok=True)
    m = Motor()
    de = int(OP.get("de", 0))  # de=N: aproveita os castelos 0..N-1 já feitos e refaz do N em diante
    rota, filme = [], [l.strip() for l in open("filmes/castelo1-entrada.txt") if l.strip() and not l.startswith("#")]
    if de > 0:
        ant = json.load(open(f"{PASTA}/rota.json"))
        rota = ant["rota"][:de]
        assert len(rota) == de and "fim" in rota[-1], "não há castelos feitos até aí"
        q = rota[-1]["fim"] + 1
        filme = [l for l in ant["filme"] if int(l.split()[0]) <= q]
        e = estados(m.cmd(f"ir {q} | " + "; ".join(filme)))[-1]
        assert e["tela"] == "main_map", e
        q = entrar(m, filme, q, de)
        assert q, "não entrou"
    else:
        q = max(int(l.split()[0]) for l in filme)
        e = estados(m.cmd(f"ir {q} | " + "; ".join(filme)))[-1]
        assert e["tela"] == "main_game", e
    for i in range(de, min(ATE, len(FASES))):
        fase = FASES[i]
        # estamos no quadro q, recém-entrados no castelo i
        desp = f"{PASTA}/d{i:02d}.txt"
        filme.append(f"{q + 1} r")
        m.cmd(f"ir {q + 1} despejo={desp} | {q + 1} r")
        q += 1
        tb = time.time()
        # projétil carregado e projéteis liberados
        cur = int(float(m.cmd("num game.hud._projectileIndex")[0].split("= ")[1]))
        livres = min(15, int(float(m.cmd("num saveObject.provincesUnlocked")[0].split("= ")[1])))
        opcoes = [] if cur in RUINS else [(cur, "", 0)]
        # nas províncias das poções, testa também a poção da província e a de fogo
        extras = [x for x in (fase["provincia"], 11) if 11 <= x <= 14 and x not in TROCAS]
        for p in TROCAS + list(dict.fromkeys(extras)):
            if p >= livres or p == cur:
                continue
            cl = RODA.get(str(SECAO[cur]), {}).get(str(p))
            if not cl:
                continue
            # confere no motor em que quadro a troca pega (pode variar 1 quadro)
            for desl in (0, 1, 2, -1):
                ac = "; ".join(f"{q + d + desl} clique {x} {y}" for d, x, y in cl)
                qt = q + cl[-1][0] + desl
                t = m.cmd(f"testar {qt} txt=game.trebuchet._projectileMaterial | {ac}")
                if any(l.startswith("game.trebuchet._projectileMaterial") and l.split("= ")[1].strip() == PROJ[p] for l in t):
                    opcoes.append((p, ac, qt))
                    break
        achou, falhas, cands, resumo, melhor = None, [], [], [], None
        for p, cliques, qt in opcoes:
            extra = [f"troca={p}:{qt}"] if cliques else []
            if melhor:
                extra.append(f"corte={melhor[0]}")
            r = subprocess.run([RAPIDO, "buscar", desp, f"q0={q}"] + BUSCAR + extra, capture_output=True, text=True).stdout
            cs = [l for l in r.splitlines() if l.startswith("CAND")]
            resumo += [f"proj {p}: " + l for l in r.splitlines() if "tiros em" in l]
            cands += cs
            for k, c in enumerate(cs[:6]):
                cab, acoes = c.split("|")
                fim = int(cab.split()[1].split("=")[1])
                if melhor and fim >= melhor[0]:
                    break
                acoes = (cliques + "; " if cliques else "") + acoes.strip()
                es = estados(m.cmd(f"testar {fim} | {acoes}"))
                fim_motor = next((x["q"] for x in es if x["partida"] == "ended"), 0)
                if fim_motor == fim:
                    melhor = (fim, acoes, k, p)
                    break
                falhas.append(dict(previsto=fim, motor=fim_motor, acoes=acoes, proj=p))
                print(f"  castelo {i}: projétil {p}, candidato {k} previu fim={fim}, motor deu {fim_motor or 'nada'}: {acoes}", flush=True)
        if melhor:
            achou = melhor[:3]
        tb = time.time() - tb
        info = dict(i=i, nome=fase["nome"], entrada=q - 1, resumo=resumo, candidatos=len(cands), falhas=falhas, busca_s=round(tb, 1), proj_entrada=cur, proj=melhor[3] if melhor else None)
        if not achou:
            info["erro"] = "sem tiro confirmado"
            rota.append(info)
            salvar(filme, rota)
            print(f"castelo {i} ({fase['nome']}): PAROU — {len(cands)} candidatos, nenhum confirmado. {resumo}", flush=True)
            break
        fim, acoes, k = achou
        if i == len(FASES) - 1:
            # último castelo: a run termina no OK da janela de vitória (aparece 1 s depois do fim)
            filme += [a.strip() for a in acoes.split(";")]
            m.cmd(f"ir {fim} | {acoes}")
            ok = None
            for t in range(fim + 36, fim + 90):
                linhas = m.cmd(f"testar {t} filhos=popup:4")
                bt = [l for l in linhas if l.split(" ")[0].endswith(":ok_btn")]
                if not bt:
                    continue
                x0, y0, x1, y1 = [float(v) for v in bt[0].rsplit(" ", 5)[1:5]]
                x, y = (x0 + x1) / 2, (y0 + y1) / 2
                es = estados(m.cmd(f"testar {t + 1} | {t + 1} clique {x:.0f} {y:.0f}"))
                if es and es[-1]["tela"] != "main_game":
                    ok = (t + 1, round(x), round(y), es[-1]["tela"])
                    break
            info.update(fim=fim, quadros=fim + 1 - (q - 1), acoes=acoes, candidato=k, ok=ok)
            rota.append(info)
            if ok:
                filme.append(f"{ok[0]} clique {ok[1]} {ok[2]}")
                m.cmd(f"ir {ok[0]} | {ok[0]} clique {ok[1]} {ok[2]}")
                print(f"castelo {i} ({fase['nome']}): entrou {q - 1}, fim {fim}; OK final no quadro {ok[0]} (tela {ok[3]}); TOTAL {(ok[0] - 260) / 40:.3f}s desde o New Game", flush=True)
            else:
                print(f"castelo {i}: fim {fim}, mas não achei o OK final", flush=True)
            q = ok[0] if ok else fim
            break
        filme += [a.strip() for a in acoes.split(";")] + [f"{fim} clique {MAPA[0]} {MAPA[1]}", f"{fim + 1} clique {SIM[0]} {SIM[1]}"]
        es = estados(m.cmd(f"ir {fim + 1} | {acoes}; {fim} clique {MAPA[0]} {MAPA[1]}; {fim + 1} clique {SIM[0]} {SIM[1]}"))
        info.update(fim=fim, quadros=fim + 1 - (q - 1), acoes=acoes, candidato=k, tela=es[-1]["tela"])
        rota.append(info)
        print(f"castelo {i} ({fase['nome']}): entrou {q - 1}, fim {fim}, {info['quadros']} quadros, projétil {PROJ[melhor[3]]}, {acoes.count('espaco') // 2} tiro(s), busca {tb:.0f}s; tela {es[-1]['tela']}; total {(fim + 1 - 260) / 40:.1f}s desde o New Game", flush=True)
        q = fim + 1
        salvar(filme, rota)
        if es[-1]["tela"] != "main_map" or i + 1 >= len(FASES):
            break
        q = entrar(m, filme, q, i + 1)
        if not q:
            print(f"não consegui entrar no castelo {i + 1}", flush=True)
            break
    salvar(filme, rota)
    print(f"fim: {len(rota)} castelos, quadro {q}, {time.time() - t0:.0f}s de máquina")


if __name__ == "__main__":
    main()
