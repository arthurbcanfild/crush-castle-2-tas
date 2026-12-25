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
MAPA, SIM = (608, 521), (455, 334)
PROJ = ["rw", "rwc", "rs", "rsc", "ri", "ric", "rb", "rbc", "rfb", "rpb", "rrb", "rf", "rl", "rr", "ra", "rp"]
SECAO = [0] * 6 + [1] * 5 + [2] * 5
# esperar=1: quando um castelo não sai, o piloto fica parado esperando novas opções em saida/rota/tentar.txt
# (uma linha, opções separadas por "|": buscar=l=6 tiros=3 feixe=8 mostrar=6|trocas=7,5|seqs=13>5)
ESPERAR = OP.get("esperar", "0") == "1"


def configurar(op):
    global BUSCAR, RUINS, TROCAS, SEQS
    BUSCAR = op.get("buscar", "l=6 tiros=2 feixe=6 mostrar=6").split()
    # projéteis que a busca não sabe usar sozinhos (pavio de 7 s, paraquedas, detonador): troca sempre
    RUINS = {int(x) for x in op.get("ruins", "8,9,10").split(",") if x}
    # para quais projéteis vale tentar trocar
    TROCAS = [int(x) for x in op.get("trocas", "7,5,6,3").split(",") if x]
    # sequências com troca de projétil entre os tiros: seqs=13>5,13>7
    SEQS = [[int(p) for p in x.split(">")] for x in op.get("seqs", "").split(",") if x]


configurar(OP)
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
        if espera == 1:
            print(f"  castelo {i} escondido no quadro {q}: {cast.get((reg, pl, prox['castelo']))}; região {reg} província {pl}", flush=True)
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


def material(linhas):
    return next((l.split("= ")[1].strip() for l in linhas if l.startswith("game.trebuchet._projectileMaterial")), None)


def troca_inicial(m, q, cur, p):
    """Cliques para trocar do projétil cur para o p logo depois do R (quadro q). Confere no motor em que
    quadro a troca pega (pode variar 1 quadro). Devolve (ações, quadro da troca) ou None."""
    cl = RODA.get(str(SECAO[cur]), {}).get(str(p))
    if not cl:
        return None
    for desl in (0, 1, 2, -1):
        ac = "; ".join(f"{q + d + desl} clique {x} {y}" for d, x, y in cl)
        qt = q + cl[-1][0] + desl
        if material(m.cmd(f"testar {qt} txt=game.trebuchet._projectileMaterial | {ac}")) == PROJ[p]:
            return ac, qt
    return None


def calibrar(m, q, cliques, qt, sq):
    """Mede no motor, com tiros de teste, quantos quadros depois da recarga pega cada troca do meio da
    sequência sq. Devolve a lista de atrasos (None onde o projétil não muda), ou None se não conseguiu."""
    base = [cliques] if cliques else []
    t0 = max(qt, q + 52) + 4
    atrasos = []
    for a, b in zip(sq, sq[1:]):
        tiro = [f"{t0} espaco", f"{t0 + 40} espaco"]
        es = estados(m.cmd(f"testar {t0 + 260} | " + "; ".join(base + tiro + [f"{t} espaco" for t in range(t0 + 41, t0 + 261)])))
        k = next((n for n, e in enumerate(es) if e["q"] > t0 + 40 and e["trabuco"] == "released"), None)
        T = next((e["q"] for e in es[k:] if e["trabuco"] == "loaded"), None) if k is not None else None
        if T is None:
            return None
        base += tiro + [f"{T} espaco"]
        if a == b:
            atrasos.append(None)
            t0 = T + 30
            continue
        cl = RODA.get(str(SECAO[a]), {}).get(str(b))
        if not cl:
            return None
        for desl in (0, 1, 2, -1, 3, 4, -2):
            ac = [f"{T - 40 + d + desl} clique {x} {y}" for d, x, y in cl]
            qt2 = T - 40 + cl[-1][0] + desl
            if material(m.cmd(f"testar {qt2} txt=game.trebuchet._projectileMaterial | " + "; ".join(base + ac))) == PROJ[b]:
                atrasos.append(qt2 - T)
                base += ac
                t0 = qt2 + 8
                break
        else:
            return None
    return atrasos


def procurar(m, q, i, fase, desp):
    """Procura o melhor plano para o castelo i (motor parado no quadro q, logo depois do R).
    Devolve (melhor, falhas, candidatos, resumo, projétil carregado)."""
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
        t = troca_inicial(m, q, cur, p)
        if t:
            opcoes.append((p, t[0], t[1]))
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
    # sequências com troca no meio (ex.: seqs=13>5 = gelo no 1º tiro, 3 ferros no 2º)
    for sq in SEQS:
        if any(p >= livres for p in sq):
            continue
        ini = ("", 0) if sq[0] == cur else next(((ac, qt) for p, ac, qt in opcoes if p == sq[0]), None) or troca_inicial(m, q, cur, sq[0])
        if ini is None:
            print(f"  castelo {i}: sequência {sq}: não consegui a troca inicial", flush=True)
            continue
        cliques, qt = ini
        atrasos = calibrar(m, q, cliques, qt, sq)
        if atrasos is None:
            print(f"  castelo {i}: sequência {sq}: não consegui medir a troca do meio", flush=True)
            continue
        extra = [f"troca={sq[0]}:{qt}"] if cliques else []
        extra.append("seq=" + ",".join("-" if a is None else f"{b}@{a}" for a, b in zip(atrasos, sq[1:])))
        if melhor:
            extra.append(f"corte={melhor[0]}")
        args = [b for b in BUSCAR if not b.startswith("tiros=")] + [f"tiros={len(sq)}"]
        r = subprocess.run([RAPIDO, "buscar", desp, f"q0={q}"] + args + extra, capture_output=True, text=True).stdout
        cs = [l for l in r.splitlines() if l.startswith("CAND")]
        resumo += [f"seq {sq} atrasos {atrasos}: " + l for l in r.splitlines() if "tiros em" in l]
        cands += cs
        for k, c in enumerate(cs[:6]):
            cab, acoes = c.split("|")
            fim = int(cab.split()[1].split("=")[1])
            if melhor and fim >= melhor[0]:
                break
            # ações do rápido: lançar, soltar, recarregar (a cada 3 "espaco" começa outro tiro), "troca"
            partes, n, esp = [cliques] if cliques else [], 0, 0
            for a in acoes.strip().split("; "):
                qa, oq = a.split()
                if oq.startswith("troca"):
                    cl = RODA[str(SECAO[sq[n - 1]])][str(sq[n])]
                    partes += [f"{int(qa) - cl[-1][0] + d} clique {x} {y}" for d, x, y in cl]
                else:
                    partes.append(a)
                    esp += 1
                    if esp % 3 == 0:
                        n += 1
            acoes = "; ".join(partes)
            es = estados(m.cmd(f"testar {fim} | {acoes}"))
            fim_motor = next((x["q"] for x in es if x["partida"] == "ended"), 0)
            if fim_motor == fim:
                melhor = (fim, acoes, k, sq[0], sq)
                break
            falhas.append(dict(previsto=fim, motor=fim_motor, acoes=acoes, seq=sq))
            print(f"  castelo {i}: sequência {sq}, candidato {k} previu fim={fim}, motor deu {fim_motor or 'nada'}: {acoes}", flush=True)
    return melhor, falhas, cands, resumo, cur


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
        while True:
            melhor, falhas, cands, resumo, cur = procurar(m, q, i, fase, desp)
            if melhor or not ESPERAR:
                break
            # nada confirmado: fica esperando novas opções em saida/rota/tentar.txt (o motor continua no lugar)
            print(f"castelo {i} ({fase['nome']}): nada confirmado com buscar={' '.join(BUSCAR)} trocas={TROCAS} seqs={SEQS}. {resumo} Esperando {PASTA}/tentar.txt", flush=True)
            while not os.path.exists(f"{PASTA}/tentar.txt"):
                time.sleep(5)
            novas = dict(a.split("=", 1) for a in open(f"{PASTA}/tentar.txt").read().strip().split("|") if "=" in a)
            os.remove(f"{PASTA}/tentar.txt")
            if "parar" in novas:
                break
            configurar({**OP, **{k.strip(): v.strip() for k, v in novas.items()}})
        configurar(OP)  # o castelo seguinte volta às opções da linha de comando
        achou = None
        if melhor:
            achou = melhor[:3]
        tb = time.time() - tb
        info = dict(i=i, nome=fase["nome"], entrada=q - 1, resumo=resumo, candidatos=len(cands), falhas=falhas, busca_s=round(tb, 1), proj_entrada=cur, proj=melhor[3] if melhor else None, seq=melhor[4] if melhor and len(melhor) > 4 else None)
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
