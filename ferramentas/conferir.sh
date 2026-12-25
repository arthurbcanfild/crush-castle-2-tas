#!/bin/bash
# Confere o simulador rápido contra o motor em um tiro: ./ferramentas/conferir.sh <lançar> <soltar> [ate]
# Usa a entrada do castelo 1 (filmes/castelo1-melhor.txt até o R do quadro 461).
cd "$(dirname "$0")/.."
L=$1; R=$2; ATE=${3:-760}; D=saida/conf; mkdir -p $D
F=$D/f-$L-$R.txt
awk '$1<=461' filmes/castelo1-melhor.txt > $F
echo "$L espaco" >> $F; echo "$R espaco" >> $F
./motor/target/release/motor swf/a.swf rodar $F ate=$ATE despejo=461:$D/d-$L-$R.txt traco=$D/t-$L-$R.txt > /dev/null 2>&1
echo -n "lançar=$L soltar=$R: "
./rapido/target/release/rapido comparar $D/d-$L-$R.txt $D/t-$L-$R.txt $F de=461 | head -3 | cut -c1-220
rm -f $D/t-$L-$R.txt $D/d-$L-$R.txt
