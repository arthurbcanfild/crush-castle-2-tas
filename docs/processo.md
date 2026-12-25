# O processo: como foi feito

A história do projeto, do "será que dá?" até o castelo 50: o que foi feito, o que deu errado e o que ficou em aberto.

## O desafio
Crush the Castle 2 é um jogo em Flash: você derruba castelos com um trabuco. O recorde humano do Any% (terminar os
50 castelos o mais rápido possível) é 9:31, do DieselR8. A ideia era fazer um **TAS**: uma partida planejada quadro a
quadro por programa, em vez de jogada ao vivo, para ficar abaixo desse tempo.

O que foi combinado:
- Any% da versão em Flash, abaixo de 9:31.
- Tudo na nuvem, nada no PC.
- A run não será postada em lugar nenhum.
- O arquivo do jogo não vai para o git.

## Linha do tempo (25/12/2026, horário UTC)
| Hora | O que aconteceu |
|---|---|
| 01:36 | Estudo de viabilidade: dá para rodar o jogo no Ruffle e ler o código dele. |
| 01:43 a 02:11 | **Etapa 1.** Jogo rodando sem tela, um quadro por vez, com repetição exata. |
| 02:43 | **Etapa 2.** A cópia da física dá o mesmo resultado que o jogo, bit a bit, no castelo 1. |
| 02:54 | O piloto começa a encadear os castelos sozinho. |
| 03:23 | 22 castelos. |
| 04:01 | Abertura curta e gravação de vídeo. |
| 04:12 a 06:16 | Paradas em castelos difíceis. |
| 07:53 | Castelo 50 e tela de fim de jogo. |
| 08:03 | Filme inteiro conferido do zero: 50 castelos, 0 diferenças. |
| 08:22 | Vídeo gravado. |

## Etapa 1: controlar o jogo
O Ruffle é um programa que roda jogos em Flash. Ele foi compilado sem tela e modificado para que o relógio e o sorteio
fossem nossos. Com isso, o mesmo filme de teclas dá sempre a mesma partida.

O castelo 1 saiu em 233 quadros (5,83 s). O problema: só dava para testar **57 tiros por minuto**, e uma busca séria
precisa de milhares por castelo.

## Etapa 2: copiar a física
A saída foi reescrever em Rust a física e as regras do jogo, e usar o Ruffle como juiz. A cópia só valeria se desse
**exatamente** o mesmo resultado: posição, ângulo e velocidade de cada peça, em cada quadro, até o último bit. No
castelo 1 isso passou a dar mais de 15 mil tiros por minuto.

Não bateu de primeira. Cada diferença apareceu num quadro exato, e isso mostrou onde procurar:

| Quadro da diferença | Causa |
|---|---|
| 489 | O jogo troca a semente das partículas a cada 30 quadros e gasta um sorteio nisso, mesmo sem partícula na tela. |
| 660 | Faltava o momento em que a partida "começa a valer", 60 quadros depois do reinício. |
| câmera | Diferença só no último bit. Bateu ao copiar a fórmula exata da animação. Importa porque o trabuco só aceita comando quando está na tela. |

Houve também um erro curioso: só de **olhar** o estado do jogo, o leitor acordava uma parte do código que ainda não
tinha sido usada, e isso gastava um sorteio. O teste mudava o próprio resultado.

## O piloto
Com a cópia pronta, um piloto automático passou a fazer a rota sozinho: entra no castelo, procura o melhor plano na
cópia, confere no Ruffle, sai pelo caminho mais curto e entra no próximo. Nenhum plano entrou no filme sem confirmação.

Três castelos o fizeram parar:

| Castelo | Problema | Solução |
|---|---|---|
| 26, Chain Reaction | Entra com a bomba de paraquedas, que a busca não sabe usar. | Trocar para 3 ferros na roda de projéteis. |
| 34, Remove Tab Before Use | Nem ferro, nem bomba, nem pedra matavam a única moradora. | Poção de fogo, como diz o guia. É o castelo mais lento: 512 quadros. |
| 43, Deep Within | Nenhum plano de até 2 tiros com um projétil só. | Gelo no 1º tiro e 3 bombas no 2º. A ideia do gelo veio do guia. |

![Deep Within](imagens/43-deep-within.jpg)
*Deep Within: a parte congelada pelo 1º tiro, à esquerda.*

Gelo e depois 3 ferros também resolveu os castelos 45, 46, 48 e 49. A busca dos planos aceitos somou 3 h 38 min de
máquina, em 4 núcleos, sem contar as tentativas que falharam.

## Truques que economizam tempo
- **Tecla R ao entrar no castelo:** pula o atraso da câmera; o lançamento passa a valer 38 quadros antes.
- **Sair pelo botão do mapa** no quadro da última morte, em vez de esperar a janela de vitória: 1 quadro em vez de 41.
- **Abertura curta:** do "New Game" ao primeiro castelo em 7 quadros, em vez dos 200 do piloto.

## De onde vieram as dicas
O YouTube não abre na nuvem. As estratégias vieram da análise do vídeo do guia do DieselR8, da transcrição e dos
prints enviados pelo dono do projeto, que também corrigiu um engano: um dos vídeos de referência era do jogo 1. O guia
decidiu justamente os castelos em que a busca travou.

## Lições
- Copiar a física só compensa com um juiz. Comparar quadro a quadro mostra o erro no lugar em que ele nasce.
- Conferir cada plano no jogo permite usar a cópia mesmo onde ela ainda não foi comparada a fundo.
- O sorteio passa de um castelo para o outro: mudar o castelo 5 obriga a refazer os seguintes.
- O conhecimento de um bom jogador valeu mais que força bruta nos castelos difíceis.

## O que está em aberto
- **Castelos 1 a 25 sem troca de projétil.** Deve haver tempo a ganhar aí, mas não foi medido.
- **Mais lentos, bons alvos:** 34 (512 quadros), 43 (468), 23 (460), 6 (430), 47 (405) e 24 (401).
- **Flash Player de verdade:** não foi testado. Se o sorteio cair diferente lá, o filme perde a sincronia.
- **Fogo, raio, gelo e bombas:** confirmados pelo quadro em que o castelo termina, não bit a bit.
- **Ácido, detonador, paraquedas e portal:** nunca usados num plano, então a cópia deles nunca foi comparada.
- **Uma falha sem causa conhecida:** ao retomar no castelo 43, o piloto uma vez não achou o botão no mapa. Repetindo, achou.

## O que não está no git
- O jogo: `baixar.sh` baixa e confere o arquivo.
- O código do Ruffle: `preparar.sh` baixa a versão 0.8.0 e aplica o nosso remendo.
- O código decompilado do jogo: `ferramentas/decompilar.sh`.
- O vídeo (56 MB): o comando para gravar de novo está na [parte técnica](tecnico.md).
