#!/bin/bash
# Confere o simulador rápido contra o motor, quadro a quadro, num trecho de castelo.
# uso: ./ferramentas/conferir.sh <filme até o R do castelo> <quadro do R> "<ações; ações>" <último quadro>
# ex.: ./ferramentas/conferir.sh filmes/castelo1-melhor.txt 461 "514 espaco; 564 espaco" 692
cd "$(dirname "$0")/.."
PRE=$1; Q0=$2; AC=$3; ATE=$4; D=saida/conf; mkdir -p $D
N=$D/$$
awk -v q=$Q0 '$1<=q' $PRE > $N.f
echo "$AC" | tr ';' '\n' | sed 's/^ *//' >> $N.f
./motor/target/release/motor swf/a.swf rodar $N.f ate=$ATE despejo=$Q0:$N.d traco=$N.t > /dev/null 2>&1
./rapido/target/release/rapido comparar $N.d $N.t $N.f de=$Q0 | head -${5:-3} | cut -c1-230
rm -f $N.t $N.d $N.f
