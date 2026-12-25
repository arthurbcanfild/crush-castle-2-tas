#!/bin/bash
# Baixa o jogo (não vai para o git) e o Ruffle.
set -e; cd "$(dirname "$0")"; mkdir -p swf telas
B=https://archive.org/download/crush-the-castle-flash-game-series
[ -f swf/a.swf ] || curl -fsSL --retry 3 -o swf/a.swf $B/crush-the-castle-2-6137.swf
[ -f swf/b.swf ] || curl -fsSL --retry 3 -o swf/b.swf $B/547233_CrushTheCastle2_ng.swf
printf 'f6d70eff2b69883438e99cc837b80e3a  swf/a.swf\n765838847023f0af285eba37c8cbf067  swf/b.swf\n' | md5sum -c
npm i --ignore-scripts --no-audit --no-fund
