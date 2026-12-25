# Technical notes

Measurements, how the game works inside, commands and files. All commands are run from the root of the repository.

Goal: get below the human Any% record in Flash, **9:31** (DieselR8, May 25, 2025, speedrun.com).
How the project was made, what got stuck and what is still open: [process.md](process.md).

The clock runs from the "New Game" click to the OK after the last castle. These are the same points as in the
[speedrun.com](https://www.speedrun.com/) Any% rules ("Timer start when you select new game", "Run ends when you press ok
after beating the final castle"), read on December 25, 2026.

## Glossary
The code, file names and command options are in Portuguese.

| Word | Meaning |
|---|---|
| `motor` | the engine: Ruffle built without a screen, the judge of every result |
| `rapido` | "fast": the Rust copy of the game's physics and rules |
| `rota`, `roda` | the route (pilot), the projectile wheel |
| `filme` | input movie: the list of key presses and clicks |
| `despejo`, `traço` | full dump of the physics state, per-frame trace |
| `quadro`, `castelo`, `tiro` | frame, castle, shot |
| `rodar`, `buscar`, `comparar`, `gravar`, `servir` | run, search, compare, record, stay open for commands |
| `espaco`, `clique`, `mover`, `esquerda`, `direita` | space bar, click, move, left, right |
| `de`, `ate`, `limite`, `semente` | from, until, limit, random seed |

## Where it stands (December 25, 2026): full route done and verified in the engine

**Measured result: all 50 castles in 352.975 s (5:52.975)**, from the "New Game" click (frame 260) to the click on OK in
the last castle's victory window (frame 14379), at 40 frames per second.
The human record is 9:31.020 (571.02 s; DieselR8's run: https://www.youtube.com/watch?v=uqZPZFVBy1E).
Difference: 218.0 s faster.

- Movie: `filmes/rota-completa.txt` (keys and clicks, frame by frame).
- Verification: `python3 ferramentas/final.py` replays the whole movie from scratch in the engine. Result: 50 castles,
  50 castle endings on the predicted frames, 0 differences, final screen `main_end` (`resultados/rota-conferida.json`).
- Time per castle: [resultados/castle-times.md](../resultados/castle-times.md).

### What stage 2 measured
| Item | Measured result |
|---|---|
| Rust copy of the physics (`rapido/`) | Gives the **same result as the engine, bit for bit**, on castle 1: 231 frames in a row with identical position, angle, speed, random state and camera. Also 8 other shots (hits and misses) and, on castle 2, a 2-shot plan with a reload: all identical. |
| Speed | Castle 1: 2,020 shots in 4 s on 4 cores (~30,000 shots/min) with early cut-off, against 57 shots/min in the engine. Large castles: 5,000 to 15,000 frames/s. |
| Route pilot (`ferramentas/rota.py`) | Chained all 50 castles. In every one, the first plan proposed by the copy ended in the engine on the predicted frame (0 wrong predictions in 50 castles, including bombs, fire, lightning and freeze). |
| Switching projectiles | Clicks measured in the engine (`ferramentas/roda.py` → `resultados/roda.json`): right after R, the switch takes effect after 61 to 69 frames; in the middle of a castle, the pilot measures the delay with test shots. There was a switch in 15 castles; in 5 of them it happens between shots 1 and 2 (freeze → triple iron or triple bombs). |
| Short opening | From "New Game" to castle 1 in 7 frames (the pilot used 200): clicks on frames 261, 262 (story), 263 (region) and 267 (castle). The rest of the movie was moved 193 frames earlier and verified as a whole. |
| Leaving a castle | Map button on the ending frame and "Yes" on the next one; the next castle is clicked 1 frame later (3 or 4 when a new province opens). |
| Video | `motor gravar` really draws the game (Ruffle + software Vulkan) and recorded the whole movie: 14,245 frames, 356.1 s at 40 fps, 800x550, no sound. While recording, all 50 castles ended on the same frames as in the headless engine, and the final screen was `main_end`. The video (56 MB) is **not in git** because of its size; the commands below record it again. |

### What is **not** proven
- That the real Flash Player gives the same result as Ruffle (the engine). The movie is valid for Ruffle 0.8.0 with a
  clock of 25 ms per frame and a fixed random seed. In real Flash the random numbers and timing may differ.
- That this is the fastest possible time. The search looked at plans with 1 or 2 shots, 6 launch frames per shot and few
  alternative projectiles; in castles 1 to 25 it did not even try switching projectiles. It can probably go lower.
- The human record's exact time to the millisecond. The video title says 9:31; the 9:31.020 used here comes from the
  project owner's video analysis.
- Once, when resuming at castle 43, the pilot failed to find the castle's button on the map; on a retry, it did. The
  cause was not found. The final movie does not depend on it (it was verified whole, from scratch).
- **Bit-for-bit** equality was measured on castles 1 and 2 (wooden log). On the others, with bombs, fire, lightning and
  freeze, what was checked is the frame on which the castle ends.
- Effects never used in a plan, and so never compared with the engine: parachute, remote bomb, acid, portal.

### How stage 2 works
1. The engine (headless Ruffle) enters the castle, presses R and writes a **dump**: every physics object (bodies, shapes,
   contacts, joints, reuse pools) and the state of the random number generator.
2. `rapido` loads the dump and tries thousands of shots (launch/release, 1 or 2 shots, with or without a switch).
3. The best plan runs in a copy (fork) of the engine. It only goes into the movie if it ends on the predicted frame.
4. Click the map button + "Yes", click the next castle, repeat.

## Stage 1 (done)

| Stage 1 question | Measured answer |
|---|---|
| Can it be controlled frame by frame? | Yes: `motor/` is Ruffle 0.8.0 built without a screen, with our own clock and random numbers. |
| Does it repeat exactly? | Yes, **in the engine**: 10 runs in a row + 4 in parallel of the final castle 1 movie, identical output on all 700 frames (position, angle and speed of every body). Before that, 18/18 on the test movie. |
| Shots per minute | **57** on 4 cores, on castle 1 (192 shots in 200 s). |
| Best castle 1 | **233 frames = 5.83 s** from the click on the castle until back on the map with the castle recorded. Movie: `filmes/castelo1-melhor.txt`. |

### What stage 1 did **not** prove
- That the real Flash Player (or Ruffle in a browser) gives the same result as the engine. Exact repetition holds for the
  engine. Risk points: `for in` order in `Dictionary` (used in `Caller`) and `Math` functions.
- That 233 frames is optimal for castle 1. It was the best of 482 shots (release 30 to 62 frames after launch, launch
  delayed by up to 11 frames, 8 random seeds). Only one log shot on the first swing of the arm was tested.
- The speed on the other castles. Castle 1 has 22 pieces; the average of the 50 is 46 and the largest has 96 (`fases.json`).
- The menus were not optimized in stage 1 (they were in stage 2, from "New Game" on).

## How the game works (read in the decompiled code and checked in the engine)
- 800x550, 40 frames/s, ActionScript 3. "Glaze" physics (`betz.physics.glaze`), 200 steps/s x 1.1 speed, advances per
  frame, with no clock. Brute-force collision (cost grows with the square of the number of pieces).
- A shot = 2 commands: launch and release. Either a click outside the panel or the **space bar**. Space works even before
  the level "starts", as long as the trebuchet is on screen.
- **R key on entering**: restarts the level without the 1 s camera delay and without the new-projectile window.
  Measured: the launch is accepted 53 frames after entering (without R: 91 or 92; measured in steps of 2 frames).
- The level ends when `peopleKilled >= totalPeople` with the match in "playing" (60 frames after R).
- **Quick exit**: clicking the map button (608,521) before the last kill and "Yes" (455,334) on the frame after it goes
  back to the map in 1 frame; waiting for the victory window costs 41. Confirming 1 frame too early does **not** record
  the castle.
- **Random numbers**: they only change the physics after the first kill (the push on the tombstone uses
  `randRangeInt(-2,2)`). Measured: different seeds give identical frames until the first kill and different ones after it.
  The seed comes from the clock at the first `Math.random()`; in the engine it is the `semente=` option.
- Clock (`getTimer`): used by `Caller.addCall` (victory window, 1000 ms), TweenLite and particles. In the engine it
  advances exactly 25 ms per frame.
- The physics does not read drawn pixels (only the castle editor does), and running with or without drawing gave the same
  output.
- 50 castles in 15 provinces; the next province opens when every castle in the current one has fallen.

## Usage
```
./baixar.sh        # the game (not stored in git) and Ruffle for the browser
./preparar.sh      # downloads the Ruffle 0.8.0 source, applies motor/ruffle.patch and builds it (~3 min)
M=motor/target/release/motor

# Run a movie and print the state on every change (cada=N also prints every N frames):
$M swf/a.swf rodar filmes/castelo1-melhor.txt ate=700 [cada=1] [corpos=1] [semente=S] [tempo=1] \
   [ret=game.hud.map_btn] [num=saveObject.castleThrows.0.0]

# Search: runs the prefix up to frame `ate`, then tries each continuation read from the input in a copy of the process:
for d in $(seq 44 52); do echo "d$d | 461 r; 514 espaco; $((514+d)) espaco"; done |
  $M swf/a.swf buscar filmes/castelo1-entrada.txt ate=460 limite=700 par=4
```
- **Movie**: one action per line, `frame action [x y]`. Actions: `clique x y`, `mover x y`, `espaco`, `esquerda`,
  `direita`, `r`. The action is applied before the frame runs. Rule used: at most one click per frame.
- Output of `rodar`: `frame fase=<level frame> screen|match|trebuchet mortos (kills) tiros (shots) corpos (bodies) digital`.
  `digital` is a fingerprint of every bit of position, angle and speed: if two runs give the same one, the physics was identical.
- `ret=` shows a button's rectangle on screen; `num=` reads a number from the game (path starting at `Main`).
- `python3 ferramentas/fases.py <decompiled Levels.as> fases.json` lists the castles.
- `python3 ferramentas/abc.py swf/a.swf` disassembles the code; to really read it, use JPEXS (ffdec 22.0.2):
  `java -jar ffdec.jar -export script <folder> swf/a.swf`.
- `ferramentas/jogo.js` opens the game in Ruffle in a browser (for screenshots). It is slow and has no frame control.

### Stage 2 commands
```
ferramentas/decompilar.sh                 # downloads JPEXS and decompiles the game into /home/user/ctc2-src (outside git)
(cd rapido && cargo build --release)      # fast simulator
M=motor/target/release/motor; R=rapido/target/release/rapido

# dump on the frame of the R press and a trace of every frame, from the engine:
$M swf/a.swf rodar filmes/castelo1-melhor.txt ate=692 despejo=461:saida/d.txt traco=saida/t.txt
# the copy replays that stretch and compares it bit for bit:
$R comparar saida/d.txt saida/t.txt filmes/castelo1-melhor.txt de=461
# or all at once:  ferramentas/conferir.sh <movie> <frame of R> "<actions>" <last frame>
# search: 1 or more shots, cut off by the best time so far
$R buscar saida/d.txt q0=461 l=6 tiros=2 feixe=6 [troca=P:Q] [corte=Q]
# pilot for the whole route (de=N resumes at castle N using saida/rota/rota.json):
python3 ferramentas/rota.py [de=N] [ate=N] [buscar="l=6 tiros=2 feixe=6 mostrar=6"] [trocas=7,5,6,3] [seqs=13>5,13>7] [esperar=1]
#   seqs=13>5: also tries freeze on shot 1 and triple iron on shot 2 (switch in the middle of the castle)
#   esperar=1: if a castle cannot be solved, waits for new options in saida/rota/tentar.txt instead of stopping
# how the final route was made: castles 1-25 with no switches; 26-42 with the default switches; 43-50 with seqs=13>5,13>7 trocas=7,5,3,13
# builds the final movie (short opening) and verifies everything from scratch in the engine:
python3 ferramentas/final.py rota=resultados/rota-completa-piloto.json
```
```
# video (needs Vulkan; on a machine without a GPU: apt-get install -y mesa-vulkan-drivers libvulkan1)
(cd motor && CARGO_TARGET_DIR=/home/user/alvo-video cargo build --release --features video)
mkdir -p saida/video
/home/user/alvo-video/release/motor swf/a.swf gravar filmes/rota-completa.txt de=215 ate=14459 2> saida/video/gravar.log \
  | ffmpeg -y -f rawvideo -pix_fmt rgba -s 800x550 -r 40 -i - -c:v libx264 -crf 24 -pix_fmt yuv420p -vf pad=800:552:0:0 saida/video/tas-completo.mp4
```
- `motor ... servir` stays open and takes commands (`ir`, `testar`, `filhos`, `num`, `txt`); this is what the pilot uses.
- `TAS_RASTRO=1 motor ...` shows who asked for each random number (`Math.random`).

## Files
- `docs/process.md` — story of the project, problems, lessons and open points. `docs/guide-notes.md` — tips from DieselR8's guide.
- `rapido/` — copy of the physics (`fisica.rs`) and game rules (`jogo.rs`), dump reader (`carga.rs`) and search (`busca.rs`).
- `ferramentas/rota.py`, `roda.py`, `conferir.sh`, `decompilar.sh`, `materiais.py` — pilot, wheel measurement and helpers.
- `ferramentas/final.py` — builds the final movie with the short opening and verifies it in the engine.
- `motor/` — the Rust program; `ruffle.patch` is the patch to Ruffle (fake clock, state reading, random numbers).
- `filmes/rota-completa.txt` — the final movie. `resultados/rota-conferida.json` and `castle-times.md` — verification and times.
- `resultados/roda.json` — clicks to switch projectiles; `resultados/rota-completa-piloto.json` — pilot output (plan per castle).
- `filmes/ate-castelo5.txt` — from the start to the map after castle 5; starting point of `roda.py`.
- `filmes/castelo1-entrada.txt` — from the start to the click on castle 1 (frame 460; "New Game" on 260).
- `filmes/castelo1-melhor.txt` — full castle 1: R on 461, launch on 514, release on 564, map 692, "Yes" 693.
- `resultados/castelo1-*.txt` — castle 1 sweeps. `fases.json` — the 50 castles.
- `guia-estrategias.json` — the project owner's analysis of the guide video (ideas per castle, in Portuguese).

## Possible next steps (none of this was done)
- Redo castles 1 to 25 trying projectile switches (the pilot only started trying them at castle 26).
- Wider search: more launch frames, 3 shots, more projectiles and sequences (acid → bombs, lightning → iron).
- Check the movie in a real Flash Player (outside the cloud).

## Reference videos
- Guide: https://youtu.be/6woGQaAKlgE (55:40; summary in [guide-notes.md](guide-notes.md))
- https://youtu.be/ojgAh4JM7Oo is a run of Crush the Castle **1**, not 2. It is not a reference here.
