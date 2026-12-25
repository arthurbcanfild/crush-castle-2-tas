# TAS de Crush the Castle 2 (Flash)

Meta: ficar abaixo do recorde humano do Any% em Flash, **9:31** (DieselR8, 25/05/2025, speedrun.com).
O tempo vai do clique em "New Game" até o OK depois do último castelo.
A run **não será postada** (decisão do usuário). Não foi achado TAS deste jogo no TASVideos nem na busca geral.

## Visto e conferido em 25/12/2026
- O jogo roda no Ruffle 0.8.0 com `wgpu-webgl`: castelo 1 aberto e trabuco disparado (o tiro errou).
- Os renderizadores `canvas` e `webgl` não servem: a fase falha com "Render backend does not support BitmapData.draw".
- O aviso de aceleração do Ruffle engole os cliques. Remova com `/nomodal`.
- 800x550, 40 quadros/s, ActionScript 3, 2 cliques por tiro: um lança, outro solta (`Game.nextTrebuchetState`).
- Física: `createSpace(BRUTE_FORCE, 40, 200, 300)`, `speed` 1.1, `stepOnFrameRate` verdadeiro por padrão: anda por quadro, sem `getTimer`. Os nomes de classe lembram a biblioteca Motor2 (não confirmado).
- `Levels.init` tem 100 textos, nome e código JSON de cada fase: 50 castelos.
- `Game.update` termina a fase quando `peopleKilled >= totalPeople`.

## Ainda não sabido
- Se o mesmo clique no mesmo quadro dá sempre o mesmo resultado.
- `Character.kill` usa `randRangeInt` 3 vezes; falta ver se afeta a física ou só som e imagem. Nos blocos e projéteis lidos, o sorteio só escolhe som e textura.
- `TweenLite`, `Caller` e as partículas usam `getTimer`: menus e câmera podem depender do relógio.
- Quantos tiros por minuto a nuvem testa.

## Usar
```
./baixar.sh
node ferramentas/jogo.js "$PWD" a.swf X x &     # deixa o jogo aberto na porta 8799
curl --retry 9 --retry-connrefused localhost:8799/16                            # espera 16 s e salva telas/X0.png
curl localhost:8799/nomodal
curl "localhost:8799/4,150,256_3,700,510"       # espera,x,y separados por _ : clica, espera, fotografa
curl localhost:8799/quit
python3 ferramentas/abc.py swf/a.swf              # classes, sorteio e relógio; dis('Classe.metodo') desmonta
```
Até o castelo 1: New Game (150,256), Continue (700,510) duas vezes, Continue (640,425), ilha (360,400), castelo (331,318), OK (615,328).
`a.swf` é a versão da Armor Games; `b.swf`, a da Newgrounds (1.3.2).

## Vídeos indicados pelo usuário (YouTube bloqueado na nuvem)
- Guia: https://youtu.be/6woGQaAKlgE
- Run: https://youtu.be/ojgAh4JM7Oo (não é o vídeo registrado no 9:31; falta saber o tempo dela)
