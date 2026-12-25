#!/usr/bin/env python3
"""Monta o filme final a partir de saida/rota/rota.json, com a abertura curta, e confere TUDO no motor.

  python3 ferramentas/final.py [rota=saida/rota/rota.json] [saida=filmes/rota-completa.txt]

Abertura curta (medida no motor): New Game no quadro 260, dois cliques na história (261, 262), região (263),
castelo (267). O piloto usava 200 quadros para isso; aqui são 7, e o resto do filme é adiantado em 193 quadros.
A conferência roda o filme inteiro do zero no motor e compara o quadro do fim de cada castelo com o previsto.
"""
import json, subprocess, sys

OP = dict(a.split("=", 1) for a in sys.argv[1:])
ROTA = OP.get("rota", "saida/rota/rota.json")
SAIDA = OP.get("saida", "filmes/rota-completa.txt")
MOTOR = "motor/target/release/motor"
ADIANTA = 193
ABERTURA = ["221 espaco", "260 clique 150 256", "261 clique 700 510", "262 clique 700 510", "263 clique 360 400", "267 clique 334 314"]

d = json.load(open(ROTA))
filme = list(ABERTURA)
for l in d["filme"]:
    q, r = l.split(" ", 1)
    if int(q) > 460:
        filme.append(f"{int(q) - ADIANTA} {r}")
ultimo = max(int(l.split()[0]) for l in filme)
open(SAIDA, "w").write("\n".join(filme) + "\n")

r = subprocess.run([MOTOR, "swf/a.swf", "rodar", SAIDA, f"ate={ultimo + 2}"], capture_output=True, text=True).stdout
fins, antes = [], ""
for l in r.splitlines():
    p = l.split()
    if len(p) < 3 or not p[0].isdigit():
        continue
    if "|ended|" in p[2] and "|ended|" not in antes:
        fins.append(int(p[0]))
    antes = p[2]
tela_final = antes
feitos = [c for c in d["rota"] if "fim" in c]
erros = 0
for k, c in enumerate(feitos):
    previsto = c["fim"] - ADIANTA
    medido = fins[k] if k < len(fins) else None
    if medido != previsto:
        erros += 1
        print(f"castelo {c['i']} ({c['nome']}): previsto {previsto}, motor {medido}  <-- DIFERENTE")
print(f"{len(feitos)} castelos no filme; {len(fins)} fins medidos no motor; {erros} diferença(s)")
print(f"último quadro do filme: {ultimo}; tela depois dele: {tela_final}")
print(f"tempo desde o clique em New Game (quadro 260): {(ultimo - 260) / 40:.3f} s  ({ultimo - 260} quadros a 40/s)")
json.dump(dict(castelos=len(feitos), fins=fins, diferencas=erros, ultimo_quadro=ultimo, tela_final=tela_final, segundos=(ultimo - 260) / 40,
               por_castelo=[dict(i=c["i"], nome=c["nome"], quadros=c["quadros"], fim=c["fim"] - ADIANTA, projetil=c.get("proj"), acoes=c["acoes"]) for c in feitos]),
          open("resultados/rota-conferida.json", "w"), indent=1)
