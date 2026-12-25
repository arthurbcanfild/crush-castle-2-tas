#!/usr/bin/env python3
"""Gera rapido/src/materiais.rs a partir do código decompilado (enums/BlockMaterial.as).
uso: python3 ferramentas/materiais.py /home/user/ctc2-src/scripts > rapido/src/materiais.rs"""
import re, sys
s = open(sys.argv[1] + '/enums/BlockMaterial.as', encoding='utf8').read()
const = dict(re.findall(r'static const (\w+):String = "(\w+)";', s))
def lista(nome):
    return [const[x.strip()] for x in re.search(nome + r':Array = \[([^\]]*)\]', s).group(1).split(',')]
blocos, props = lista('blockMaterials'), lista('propMaterials')
def casos(func):
    """Materiais (props) listados no switch da função antes do primeiro 'return true'."""
    corpo = s[s.index('function ' + func + '('):]
    corpo = corpo[:corpo.index('return true')]
    return {const[x] for x in re.findall(r'case (\w+):', corpo)}
mad, ped, fer = casos('isWoodBlock'), casos('isStoneBlock'), casos('isIronBlock')
# getParticleName: vazio para ferro e para props fora do switch.
corpo = s[s.index('function getParticleName('):]
corpo = corpo[:corpo.index('default:')]
part = {const[x] for x in re.findall(r'case (\w+):', corpo)}
print('// Gerado por ferramentas/materiais.py a partir do jogo. Não editar à mão.')
print('pub const MADEIRA: u16 = 1; pub const PEDRA: u16 = 2; pub const FERRO: u16 = 4; pub const BLOCO: u16 = 8;')
print('pub const PROP: u16 = 16; pub const PARTICULA: u16 = 32;')
print('pub const MATERIAIS: &[(&str, u16)] = &[')
for m in blocos + props + ['ph']:
    f = 0
    if m in blocos:
        f |= 8 | {'w': 1, 's': 2, 'i': 4}[m[1]]
        if m[1] != 'i': f |= 32
    else:
        f |= 16 | (1 if m in mad else 0) | (2 if m in ped else 0) | (4 if m in fer else 0)
        if m in part and m not in fer: f |= 32
    print(f'    ("{m}", {f}),')
print('];')
