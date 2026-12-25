"""Lista os 50 castelos a partir do código decompilado: python3 fases.py <Levels.as> [saida.json]"""
import re, json, sys
t = open(sys.argv[1], encoding='utf8').read()
nomes = {(int(a), int(b)): n for a, b, n in re.findall(r'names\[(\d+)\]\[(\d+)\] = "((?:[^"\\]|\\.)*)";', t)}
cods = {(int(a), int(b)): json.loads(json.loads('"' + c + '"')) for a, b, c in re.findall(r'codes\[(\d+)\]\[(\d+)\] = "((?:[^"\\]|\\.)*)";', t)}
PESSOAS = None
out = []
for k in sorted(cods):
    c = cods[k]; pecas = [p.split(',') for p in c['c']]
    gente = [p[0] for p in pecas if not re.fullmatch(r'[bp][a-z]{1,4}', p[0])]
    out.append(dict(provincia=k[0], castelo=k[1], nome=nomes[k], pecas=len(pecas), gente=len(gente), ouro=c.get('o'), proj=c.get('r', [])))
    print(f"{k[0]:2d}.{k[1]} {nomes[k]:28s} peças={len(pecas):3d} gente={len(gente):2d} ouro={c.get('o')} proj={c.get('r','')}")
n = [o['pecas'] for o in out]
print('castelos', len(out), 'peças: média', sum(n)//len(n), 'máx', max(n), 'soma dos quadrados/25²:', round(sum(x*x for x in n)/625, 1))
if len(sys.argv) > 2: json.dump(out, open(sys.argv[2], 'w'), ensure_ascii=False, indent=0)
