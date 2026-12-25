# Crush the Castle 2 — TAS dos 50 castelos

**50 castelos em 5:52,975.** O recorde humano do Any% em Flash é 9:31,020 (DieselR8): são 3 min 38 s a menos.

![Ballroom Dance, o último castelo](docs/imagens/50-ballroom-dance.jpg)

Um TAS é uma partida planejada quadro a quadro por programa, em vez de jogada ao vivo. Não concorre com recorde humano;
mostra até onde o jogo pode ir. Este foi feito e conferido no Ruffle, um programa que roda jogos em Flash.

## Resultado
| | |
|---|---|
| Tempo | **352,975 s**, do clique em "New Game" ao OK da vitória no último castelo |
| Castelos | 50 de 50: 21 com um tiro, 29 com dois |
| Mais rápido / mais lento | Scenic View, 4,0 s / Remove Tab Before Use, 12,8 s |
| Conferência | Filme rodado inteiro, do zero: 50 castelos terminando no quadro previsto, 0 diferenças |

Tempo de cada castelo: [resultados/tabela-castelos.md](resultados/tabela-castelos.md). O filme, com todas as teclas e
cliques: [filmes/rota-completa.txt](filmes/rota-completa.txt).

| | |
|---|---|
| ![](docs/imagens/16-gunpowder-storage.jpg) Gunpowder Storage: a bomba acerta a pólvora | ![](docs/imagens/34-remove-tab-before-use.jpg) Remove Tab Before Use: o fogo derruba o apoio |
| ![](docs/imagens/38-power-station.jpg) Power Station: 8 moradores com um raio | ![](docs/imagens/fim-de-jogo.jpg) Fim: "Crush all castles" |

## Como funciona
```mermaid
flowchart LR
  A[Ruffle sem tela<br/>entra no castelo] -->|fotografia da física| B[Cópia da física em Rust<br/>testa milhares de tiros]
  B -->|melhor plano| C{Ruffle confere:<br/>termina no quadro previsto?}
  C -->|sim| D[Entra no filme<br/>e vai ao próximo castelo]
  C -->|não| B
  D --> A
```

## Documentação
- **[O processo](docs/processo.md)**: a história do projeto, o que deu errado, como foi resolvido e as lições.
- **[Parte técnica](docs/tecnico.md)**: medições, como o jogo funciona por dentro, comandos e arquivos.
- **[Notas do guia](docs/guia-notas.md)**: dicas do guia do DieselR8 usadas na rota.

## Refazer a conferência
Em Linux, com Rust, Node e Python:
```
./baixar.sh       # baixa o jogo (não vai para o git)
./preparar.sh     # baixa o Ruffle 0.8.0, aplica o remendo e compila
python3 ferramentas/final.py rota=resultados/rota-completa-piloto.json
```
Testado numa cópia limpa do código: o mesmo tempo, 50 castelos e 0 diferenças.

## O que não foi provado
- Que o Flash Player de verdade dá o mesmo resultado que o Ruffle.
- Que este é o menor tempo possível. A busca olhou só 1 ou 2 tiros e, nos castelos 1 a 25, não testou trocar de projétil.
- Onde o recorde humano começa e termina o cronômetro. O número veio da análise do vídeo.
