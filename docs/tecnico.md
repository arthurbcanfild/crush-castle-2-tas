# Parte técnica

Medições, como o jogo funciona por dentro, comandos e arquivos. Todos os comandos são dados na raiz do repositório.

Meta: ficar abaixo do recorde humano do Any% em Flash, **9:31** (DieselR8, 25/05/2025, speedrun.com).
Como o projeto foi feito, o que travou e o que ficou em aberto: [processo.md](processo.md).

O tempo vai do clique em "New Game" até o OK depois do último castelo.
A run **não será postada** (decisão do usuário). Tudo roda na nuvem.

## Onde estamos (25/12/2026): rota completa pronta e conferida no motor

**Resultado medido: os 50 castelos em 352,975 s (5:52,975)**, contados do clique em "New Game" (quadro 260) até o
clique no OK da janela de vitória do último castelo (quadro 14379), a 40 quadros por segundo.
O recorde humano é 9:31,020 (571,02 s; run de DieselR8: https://www.youtube.com/watch?v=uqZPZFVBy1E).
Diferença: 218,0 s a menos.

- Filme: `filmes/rota-completa.txt` (teclas e cliques, quadro a quadro).
- Conferência: `python3 ferramentas/final.py` roda o filme inteiro do zero no motor. Resultado: 50 castelos,
  50 fins de castelo nos quadros previstos, 0 diferenças, tela final `main_end` (`resultados/rota-conferida.json`).
- Tempo por castelo: [resultados/tabela-castelos.md](../resultados/tabela-castelos.md).

### O que a etapa 2 mediu
| Item | Resultado medido |
|---|---|
| Cópia da física em Rust (`rapido/`) | Dá o **mesmo resultado que o motor, bit a bit**, no castelo 1: 231 quadros seguidos com posição, ângulo, velocidade, sorteio e câmera idênticos. Mais 8 tiros variados (acertos e erros) e, no castelo 2, um plano de 2 tiros com recarga: todos iguais. |
| Velocidade | Castelo 1: 2.020 tiros em 4 s nos 4 núcleos (~30 mil tiros/min), contra 57 tiros/min no motor. Castelos grandes: de 5 a 15 mil quadros/s. |
| Piloto da rota (`ferramentas/rota.py`) | Encadeou os 50 castelos. Em todos, o primeiro plano que o rápido propôs terminou no motor no quadro previsto (0 previsões erradas em 50 castelos, incluindo bombas, fogo, raio e gelo). |
| Troca de projétil | Cliques medidos no motor (`ferramentas/roda.py` → `resultados/roda.json`): logo depois do R a troca pega entre 61 e 69 quadros; no meio do castelo, o piloto mede o atraso com tiros de teste. Houve troca em 15 castelos; em 5 deles há troca entre o 1º e o 2º tiro (gelo → 3 ferros ou 3 bombas). |
| Abertura curta | Do "New Game" ao 1º castelo em 7 quadros (o piloto usava 200): cliques nos quadros 261, 262 (história), 263 (região) e 267 (castelo). O resto do filme foi adiantado em 193 quadros e conferido inteiro. |
| Saída dos castelos | Clique no botão do mapa no quadro do fim e "Yes" no seguinte; o castelo seguinte é clicado 1 quadro depois (3 ou 4 quando abre província nova). |
| Vídeo | `motor gravar` desenha de verdade (Ruffle + Vulkan em software) e gravou o filme inteiro: 14.245 quadros, 356,1 s a 40 qps, 800x550, sem som. Durante a gravação os 50 castelos terminaram nos mesmos quadros do motor sem tela e a tela final foi `main_end`. O vídeo (56 MB) **não está no git** por causa do tamanho; foi entregue ao dono do projeto e pode ser refeito com os comandos abaixo. |

### O que **não** foi provado
- Que o Flash Player de verdade dá o mesmo resultado que o Ruffle (motor). O filme vale para o Ruffle 0.8.0 com
  relógio de 25 ms por quadro e semente de sorteio fixa. No Flash real o sorteio e os tempos podem ser outros.
- Que este é o menor tempo possível. A busca olhou planos de 1 ou 2 tiros, 6 quadros de lançamento por tiro e poucos
  projéteis alternativos; nos castelos 1 a 25 nem testou trocar de projétil. Dá para baixar mais.
- Como o recorde humano conta o tempo (onde começa e onde termina o cronômetro) não foi conferido por mim: o
  YouTube não abre daqui. A comparação usa o número do arquivo de análise do usuário (9:31,020).
- Uma vez, ao retomar o piloto no castelo 43, ele não achou o botão do castelo no mapa; repetindo, achou. Não
  descobri a causa. O filme final não depende disso (foi conferido inteiro, do zero), mas fica o registro.
- A igualdade **bit a bit** foi medida nos castelos 1 e 2 (tronco). Nos outros, com bombas, fogo, raio e gelo, o que foi
  conferido é o quadro em que o castelo termina.
- Efeitos nunca usados num plano e por isso nunca comparados com o motor: paraquedas, bomba de detonador, ácido, portal.

### Como a etapa 2 funciona
1. O motor (Ruffle sem tela) entra no castelo, aperta R e grava um **despejo**: todos os objetos da física
   (corpos, formas, contatos, juntas, listas de reaproveitamento) e o estado do sorteio.
2. O `rapido` carrega o despejo e testa milhares de tiros (lançar/soltar, 1 ou 2 tiros, com ou sem troca de projétil).
3. O melhor plano é rodado no motor numa cópia (fork). Só entra no filme se o quadro do fim for o previsto.
4. Clique no botão do mapa + "Yes", clique no castelo seguinte, e repete.

## Etapa 1 (concluída)

| Pergunta da etapa 1 | Resposta medida |
|---|---|
| Dá para controlar quadro a quadro? | Sim: `motor/` é o Ruffle 0.8.0 compilado sem tela, com relógio e sorteio nossos. |
| Repete exatamente? | Sim, **no motor**: 10 execuções seguidas + 4 em paralelo do filme final do castelo 1, saída idêntica em todos os 700 quadros (posição, ângulo e velocidade de cada corpo). Antes, 18/18 no filme de teste. |
| Tiros por minuto | **57** nos 4 núcleos, no castelo 1 (192 tiros em 200 s). |
| Melhor castelo 1 | **233 quadros = 5,83 s** do clique no castelo até voltar ao mapa com o castelo registrado. Filme: `filmes/castelo1-melhor.txt`. |

### O que **não** foi provado na etapa 1
- Que o Flash Player de verdade (ou o Ruffle do navegador) dá o mesmo resultado que o motor. A repetição exata
  vale para o motor. Pontos de risco: ordem de `for in` em `Dictionary` (usada em `Caller`), funções de `Math`.
- Que 233 quadros é o ótimo do castelo 1. É o melhor de 482 tiros (soltar entre 30 e 62 quadros após lançar,
  lançamento em até 11 quadros de atraso, 8 sementes de sorteio). Só foi testado um tiro de tronco na primeira volta do braço.
- A velocidade nos outros castelos. O castelo 1 tem 22 peças; a média dos 50 é 46 e o maior tem 96 (`fases.json`).
- O trecho de menus não foi otimizado na etapa 1 (foi na etapa 2, a partir do "New Game").

## Como o jogo funciona (lido no código decompilado e conferido no motor)
- 800x550, 40 quadros/s, ActionScript 3. Física "glaze" (`betz.physics.glaze`), 200 passos/s x 1,1 de velocidade,
  avança por quadro, sem relógio. Colisão por força bruta (custo cresce com o quadrado das peças).
- Tiro = 2 comandos: lançar e soltar. Vale clique fora do painel ou **barra de espaço**. O espaço funciona mesmo
  antes de a fase "começar", desde que o trabuco esteja na tela.
- **Tecla R ao entrar**: reinicia a fase sem o atraso de 1 s da câmera e sem a janela de projétil novo.
  Medido: o lançamento passa a ser aceito 53 quadros após entrar (sem R: 91 ou 92; medido de 2 em 2 quadros).
- A fase termina quando `peopleKilled >= totalPeople` com a partida em "playing" (60 quadros após o R).
- **Saída rápida**: clicar no botão do mapa (608,521) antes da última morte e no "Yes" (455,334) no quadro seguinte
  a ela volta ao mapa em 1 quadro; esperar a janela de vitória custa 41. Confirmar 1 quadro antes **não** registra o castelo.
- **Sorteio**: só muda a física depois da primeira morte (o empurrão da lápide usa `randRangeInt(-2,2)`).
  Medido: sementes diferentes dão quadros idênticos até a primeira morte e diferentes depois.
  A semente vem do relógio no primeiro `Math.random()`; no motor é o parâmetro `semente=`.
- Relógio (`getTimer`): usado por `Caller.addCall` (janela de vitória, 1000 ms), TweenLite e partículas.
  No motor ele anda 25 ms por quadro, exatos.
- A física não lê pixels desenhados (só o editor de castelos lê), e rodar desenhando ou não deu a mesma saída no teste.
- 50 castelos em 15 províncias; a província seguinte abre quando todos os castelos da atual caem.

## Usar
```
./baixar.sh        # jogo (não vai para o git) e Ruffle do navegador
./preparar.sh      # baixa o código do Ruffle 0.8.0, aplica motor/ruffle.patch e compila (~3 min)
M=motor/target/release/motor

# Rodar um filme e ver o estado a cada mudança (cada=N imprime também a cada N quadros):
$M swf/a.swf rodar filmes/castelo1-melhor.txt ate=700 [cada=1] [corpos=1] [semente=S] [tempo=1] \
   [ret=game.hud.map_btn] [num=saveObject.castleThrows.0.0]

# Buscar: roda o prefixo até o quadro `ate`, e testa cada continuação lida da entrada numa cópia do processo:
for d in $(seq 44 52); do echo "d$d | 461 r; 514 espaco; $((514+d)) espaco"; done |
  $M swf/a.swf buscar filmes/castelo1-entrada.txt ate=460 limite=700 par=4
```
- **Filme**: uma ação por linha, `quadro ação [x y]`. Ações: `clique x y`, `mover x y`, `espaco`, `esquerda`,
  `direita`, `r`. A ação entra antes de o quadro rodar. Regra adotada: no máximo um clique por quadro.
- Saída de `rodar`: `quadro fase=<quadro da fase> tela|partida|trabuco mortos tiros corpos digital`.
  `digital` resume todos os bits de posição, ângulo e velocidade dos corpos: se dois testes dão a mesma, a física foi idêntica.
- `ret=` mostra o retângulo de um botão na tela; `num=` lê um número do jogo (caminho a partir de `Main`).
- `python3 ferramentas/fases.py <Levels.as decompilado> fases.json` lista os castelos.
- `python3 ferramentas/abc.py swf/a.swf` desmonta o código; para ler de verdade, use o JPEXS (ffdec 22.0.2):
  `java -jar ffdec.jar -export script <pasta> swf/a.swf`.
- `ferramentas/jogo.js` abre o jogo no Ruffle do navegador (para tirar fotos da tela). É lento e sem controle de quadro.

### Comandos da etapa 2
```
ferramentas/decompilar.sh                 # baixa o JPEXS e decompila o jogo em /home/user/ctc2-src (fora do git)
(cd rapido && cargo build --release)      # simulador rápido
M=motor/target/release/motor; R=rapido/target/release/rapido

# despejo no quadro do R e traço de cada quadro, pelo motor:
$M swf/a.swf rodar filmes/castelo1-melhor.txt ate=692 despejo=461:saida/d.txt traco=saida/t.txt
# o rápido refaz o trecho e compara bit a bit:
$R comparar saida/d.txt saida/t.txt filmes/castelo1-melhor.txt de=461
# ou tudo de uma vez:  ferramentas/conferir.sh <filme> <quadro do R> "<ações>" <último quadro>
# busca: 1 ou mais tiros, com corte pelo melhor tempo
$R buscar saida/d.txt q0=461 l=6 tiros=2 feixe=6 [troca=P:Q] [corte=Q]
# piloto da rota inteira (de=N retoma do castelo N usando saida/rota/rota.json):
python3 ferramentas/rota.py [de=N] [ate=N] [buscar="l=6 tiros=2 feixe=6 mostrar=6"] [trocas=7,5,6,3] [seqs=13>5,13>7] [esperar=1]
#   seqs=13>5: testa também gelo no 1º tiro e 3 ferros no 2º (troca no meio do castelo)
#   esperar=1: se um castelo não sai, espera novas opções em saida/rota/tentar.txt em vez de parar
# a rota final foi feita assim: castelos 1-25 sem trocas; 26-42 com as trocas padrão; 43-50 com seqs=13>5,13>7 trocas=7,5,3,13
# monta o filme final (abertura curta) e confere tudo do zero no motor:
python3 ferramentas/final.py rota=resultados/rota-completa-piloto.json
```
```
# vídeo (precisa de um Vulkan; em máquina sem placa: apt-get install -y mesa-vulkan-drivers libvulkan1)
(cd motor && CARGO_TARGET_DIR=/home/user/alvo-video cargo build --release --features video)
/home/user/alvo-video/release/motor swf/a.swf gravar filmes/rota-completa.txt de=215 ate=14459 2> saida/video/gravar.log \
  | ffmpeg -y -f rawvideo -pix_fmt rgba -s 800x550 -r 40 -i - -c:v libx264 -crf 24 -pix_fmt yuv420p -vf pad=800:552:0:0 saida/video/tas-completo.mp4
```
- `motor ... servir` fica aberto recebendo comandos (`ir`, `testar`, `filhos`, `num`, `txt`); é o que o piloto usa.
- `TAS_RASTRO=1 motor ...` mostra quem pediu cada sorteio (`Math.random`).

## Arquivos
- `docs/processo.md` — história do projeto, problemas, lições e pendências. `docs/guia-notas.md` — dicas do guia do DieselR8.
- `rapido/` — cópia da física (`fisica.rs`), das regras do jogo (`jogo.rs`), leitor do despejo (`carga.rs`) e busca (`busca.rs`).
- `ferramentas/rota.py`, `roda.py`, `conferir.sh`, `decompilar.sh`, `materiais.py` — piloto, medição da roda e apoio.
- `guia-estrategias.json` — análise do vídeo do guia enviada pelo usuário (hipóteses por castelo).
- `ferramentas/final.py` — monta o filme final com a abertura curta e confere no motor.
- `filmes/rota-completa.txt` — o filme final. `resultados/rota-conferida.json` e `tabela-castelos.md` — conferência e tempos.
- `resultados/roda.json` — cliques para trocar de projétil; `resultados/rota-completa-piloto.json` — saída do piloto (planos por castelo).
- `motor/` — programa em Rust; `ruffle.patch` é o remendo no Ruffle (relógio falso, leitura do estado, sorteio).
- `filmes/ate-castelo5.txt` — do início até o mapa depois do castelo 5; ponto de partida do `roda.py`.
- `filmes/castelo1-entrada.txt` — do início até o clique no castelo 1 (quadro 460; "New Game" no 260).
- `filmes/castelo1-melhor.txt` — castelo 1 completo: R no 461, lança no 514, solta no 564, mapa 692, "Yes" 693.
- `resultados/` — varreduras do castelo 1. `fases.json` — os 50 castelos.

## Próximos passos possíveis (nada disto foi feito)
- Refazer os castelos 1 a 25 testando troca de projétil (o piloto só passou a testar do 26 em diante).
- Busca mais larga: mais quadros de lançamento, 3 tiros, mais projéteis e sequências (ácido → bombas, raio → ferro).
- Conferir o filme num Flash Player de verdade (fora da nuvem).

## Vídeos indicados pelo usuário (YouTube bloqueado na nuvem)
- Guia: https://youtu.be/6woGQaAKlgE (55:40; resumo em [guia-notas.md](guia-notas.md))
- https://youtu.be/ojgAh4JM7Oo é uma run do Crush the Castle **1**, não do 2 (correção do usuário). Não serve de referência. O recorde a bater continua sendo 9:31 no Any% do jogo 2.
