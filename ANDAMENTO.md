# crush-castle-tas — andamento e história

O `LEIAME.md` diz o que é, como usar e o que foi medido. Este arquivo conta como o projeto foi feito, o que deu
errado no caminho e o que ficou em aberto, para quem for continuar.

## Em uma frase
Os 50 castelos de Crush the Castle 2 em **5:52,975** no Ruffle, contra 9:31,020 do recorde humano (Any% em Flash),
feito inteiro na nuvem em 25/12/2026.

## Decisões do usuário
- Meta: Any% do jogo em Flash, abaixo de 9:31.
- A run não será postada em lugar nenhum.
- Tudo roda na nuvem, não no PC.
- Depois da etapa 1, seguir copiando a física para um programa rápido, com o Ruffle como juiz.
- O arquivo do jogo (.swf) não vai para o git, e nada fora de `crush-castle-tas/` é alterado.

## Como foi, em ordem (horários UTC)
| Hora | O que aconteceu |
|---|---|
| 01:36 | Estudo de viabilidade: dá para rodar o jogo no Ruffle e ler o código dele. |
| 01:43 a 02:11 | **Etapa 1.** Ruffle sem tela, com relógio e sorteio nossos, um quadro por vez. Repetição exata provada. Castelo 1 em 233 quadros, mas só 57 tiros testados por minuto: lento demais para 50 castelos. |
| 02:43 | **Etapa 2.** A física e as regras do jogo copiadas para Rust dão o mesmo resultado que o Ruffle, bit a bit, no castelo 1. |
| 02:54 | Piloto da rota: entra no castelo, busca, confere no Ruffle, sai e entra no próximo. |
| 03:23 | 22 castelos. A roda de projéteis é medida clique por clique. |
| 04:01 | Abertura curta (4,8 s a menos) e gravação de vídeo. |
| 04:12 a 06:16 | Três paradas em castelos difíceis (ver abaixo). |
| 07:53 | Castelo 50 e tela de fim de jogo. |
| 08:03 | Filme inteiro conferido do zero: 50 castelos, 0 diferenças. |
| 08:22 | Vídeo gravado. |

A busca dos planos aceitos somou 3 h 38 min de máquina (4 núcleos), sem contar as tentativas que falharam.

## Onde o piloto travou e o que resolveu
| Castelo | Problema | Solução |
|---|---|---|
| 26, Chain Reaction | Entra com a bomba de paraquedas, que a busca não sabe usar. | Trocar de projétil na roda logo depois do R (3 ferros). |
| 34, Remove Tab Before Use | Nenhum plano com ferro, bomba ou pedra matava o único morador. | Poção de fogo, como diz o guia. É o castelo mais lento: 512 quadros, quase tudo esperando queimar. |
| 43, Deep Within | Nenhum plano de até 2 tiros com um projétil só. | Trocar no meio: gelo no 1º tiro, 3 bombas no 2º. O guia dava a ideia do gelo. A mesma ideia serviu nos castelos 45, 46, 48 e 49 (gelo e 3 ferros). |

## Erros que custaram tempo (e a lição)
- **Ler o estado mudava o sorteio.** O despejo tocava numa classe que o jogo ainda não tinha usado; isso a
  inicializava e gastava um `Math.random`. Lição: o leitor nunca pode acordar código do jogo.
- **Sorteio diferente no quadro 489.** O motor de partículas troca a própria semente a cada 30 quadros e gasta um
  sorteio nisso, mesmo sem partícula na tela.
- **Divergência no quadro 660.** Faltava o "começou a valer" automático, 60 quadros depois do R.
- **Câmera errada no último bit.** Só bateu ao copiar a fórmula exata da animação, com o início lido na hora certa.
  Importa porque o trabuco só aceita comando quando está na tela.
- **Busca travada.** Um bloqueio pedido duas vezes na mesma linha parou o programa e o piloto junto.
- **Retomar custa caro.** Voltar ao castelo N exige rodar o filme todo até lá, em minutos. Por isso existe `esperar=1`:
  o piloto fica parado no castelo esperando novas opções.

## Lições que valem para outros jogos
- Copiar a física só compensa com um juiz: comparar bit a bit, quadro a quadro, mostra o erro no quadro em que nasce.
- Conferir cada plano no jogo antes de aceitá-lo deixa a cópia ser usada mesmo onde ainda não foi comparada a fundo.
- O sorteio passa de um castelo para o outro. Mudar o castelo 5 muda os seguintes: tudo depois precisa ser refeito.
- O guia de um bom jogador valeu mais que busca bruta nos castelos que travaram.

## O que está em aberto
- **Castelos 1 a 25 sem troca de projétil.** É onde deve haver mais tempo a ganhar, mas isso não foi medido. Por causa
  do sorteio, refazer um deles obriga a refazer os seguintes.
- **Mais lentos, bons alvos:** 34 (512 quadros), 43 (468), 23 (460), 6 (430), 47 (405), 24 (401).
- **Ácido, detonador, paraquedas e portal** nunca foram usados num plano, então a cópia deles nunca foi comparada.
- **Fogo, raio, gelo e bombas** foram confirmados pelo quadro em que o castelo termina, não bit a bit.
- **Flash Player de verdade:** ninguém testou. Se o sorteio cair diferente lá, o filme perde a sincronia.
- **Falha sem causa conhecida:** uma vez, ao retomar no castelo 43, o piloto não achou o botão no mapa. Repetindo, achou.

## O que não está no git
- O jogo (`swf/`): `baixar.sh` baixa e confere o md5.
- O código do Ruffle (`ruffle/`): `preparar.sh` baixa a versão 0.8.0 e aplica o remendo.
- O código decompilado do jogo: `ferramentas/decompilar.sh`.
- O vídeo (56 MB): entregue na conversa; o LEIAME tem o comando para gravar de novo.
- `saida/` (despejos, registros e tentativas): some com a máquina da nuvem.
