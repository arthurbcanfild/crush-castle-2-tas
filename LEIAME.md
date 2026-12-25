# TAS de Crush the Castle 2 (Flash)

Meta: ficar abaixo do recorde humano do Any% em Flash, **9:31** (DieselR8, 25/05/2025, speedrun.com).
O tempo vai do clique em "New Game" até o OK depois do último castelo.
A run **não será postada** (decisão do usuário). Tudo roda na nuvem.

## Onde estamos (25/12/2026): etapa 1 concluída

| Pergunta da etapa 1 | Resposta medida |
|---|---|
| Dá para controlar quadro a quadro? | Sim: `motor/` é o Ruffle 0.8.0 compilado sem tela, com relógio e sorteio nossos. |
| Repete exatamente? | Sim, **no motor**: 10 execuções seguidas + 4 em paralelo do filme final do castelo 1, saída idêntica em todos os 700 quadros (posição, ângulo e velocidade de cada corpo). Antes, 18/18 no filme de teste. |
| Tiros por minuto | **57** nos 4 núcleos, no castelo 1 (192 tiros em 200 s). |
| Melhor castelo 1 | **233 quadros = 5,83 s** do clique no castelo até voltar ao mapa com o castelo registrado. Filme: `filmes/castelo1-melhor.txt`. |

### O que **não** foi provado
- Que o Flash Player de verdade (ou o Ruffle do navegador) dá o mesmo resultado que o motor. A repetição exata
  vale para o motor. Pontos de risco: ordem de `for in` em `Dictionary` (usada em `Caller`), funções de `Math`.
- Que 233 quadros é o ótimo do castelo 1. É o melhor de 482 tiros (soltar entre 30 e 62 quadros após lançar,
  lançamento em até 11 quadros de atraso, 8 sementes de sorteio). Só foi testado um tiro de tronco na primeira volta do braço.
- A velocidade nos outros castelos. O castelo 1 tem 22 peças; a média dos 50 é 46 e o maior tem 96 (`fases.json`).
- O trecho de menus até o "New Game" e entre castelos não foi otimizado (cliques a cada 40 quadros).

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

## Arquivos
- `motor/` — programa em Rust; `ruffle.patch` é o remendo no Ruffle (relógio falso, leitura do estado, sorteio).
- `filmes/castelo1-entrada.txt` — do início até o clique no castelo 1 (quadro 460; "New Game" no 260).
- `filmes/castelo1-melhor.txt` — castelo 1 completo: R no 461, lança no 514, solta no 564, mapa 692, "Yes" 693.
- `resultados/` — varreduras do castelo 1. `fases.json` — os 50 castelos. `guia-notas.md` — dicas do guia do DieselR8.

## Proposta para a etapa 2
1. **Copiar a física para Rust** (como no haxball-bot). Motivo: 57 tiros/min no castelo mais leve; os outros têm em
   média o dobro de peças, vários projéteis e mais de um tiro. Uma busca séria (milhares de tiros por castelo) levaria
   dias. A cópia nativa deve render 100 vezes mais (estimativa, não medida). O motor fica como juiz: todo tiro
   achado na cópia é conferido nele, quadro a quadro, pela `digital`.
2. Buscar os 50 castelos na ordem da run, levando o estado do sorteio de um para o outro.
3. Menus e transições: mapa, ordem dos castelos, janelas de personagem novo, troca de projétil.
4. Conferir o filme final no Ruffle do navegador (ou Flash Player) e gravar o vídeo.

## Vídeos indicados pelo usuário (YouTube bloqueado na nuvem)
- Guia: https://youtu.be/6woGQaAKlgE (55:40; resumo em `guia-notas.md`)
- https://youtu.be/ojgAh4JM7Oo é uma run do Crush the Castle **1**, não do 2 (correção do usuário, repassada pela
  sessão que criou esta). Não serve de referência. O recorde a bater continua sendo 9:31 no Any% do jogo 2.
