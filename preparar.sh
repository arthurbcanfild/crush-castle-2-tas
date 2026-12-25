#!/bin/bash
# Baixa o Ruffle 0.8.0, aplica o remendo (relógio falso + leitura do estado) e compila o motor sem tela.
# Leva uns 3 minutos na primeira vez.
set -e; cd "$(dirname "$0")"
if [ ! -e ruffle/core ]; then
  git clone -q --depth 1 -b v0.8.0 https://github.com/ruffle-rs/ruffle ruffle
  (cd ruffle && git apply ../motor/ruffle.patch)
fi
(cd motor && cargo build --release)
echo "pronto: motor/target/release/motor"
# Versão ~1,5x mais rápida para buscas longas (mesmos resultados; uns 4 minutos a mais para compilar):
#   cd motor && CARGO_TARGET_DIR=../motor-lto CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 cargo build --release
