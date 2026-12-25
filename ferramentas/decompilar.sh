#!/bin/bash
# Decompila o jogo com o JPEXS (ffdec) para ler o código. O resultado não vai para o git.
set -e; D=${1:-/home/user/ctc2-src}; mkdir -p "$D/ffdec"; cd "$D/ffdec"
[ -f ffdec.jar ] || { curl -fsSL -o f.zip https://github.com/jindrapetrik/jpexs-decompiler/releases/download/version22.0.2/ffdec_22.0.2.zip; unzip -q f.zip; }
java -jar ffdec.jar -export script "$D" "$(dirname "$(readlink -f "$0")")/../swf/a.swf" | tail -1
echo "código em $D/scripts"
