# Crush the Castle 2 — 50-castle TAS

**All 50 castles in 5:52.975.** The human Any% record in Flash is 9:31.020 (DieselR8), so this is 3 min 38 s faster.

![Ballroom Dance, the last castle](docs/images/50-ballroom-dance.jpg)

A TAS (tool-assisted speedrun) is planned frame by frame by a program instead of being played live. It does not compete
with human records; it shows how far the game can be pushed. This one was made and verified in Ruffle, a Flash emulator.

## Result
| | |
|---|---|
| Time | **352.975 s**, from the "New Game" click to the OK on the last castle's victory window |
| Castles | 50 of 50: 21 with one shot, 29 with two |
| Fastest / slowest | Scenic View, 4.0 s / Remove Tab Before Use, 12.8 s |
| Verification | Whole movie replayed from scratch: all 50 castles end on the predicted frame, 0 differences |

Time for each castle: [resultados/castle-times.md](resultados/castle-times.md). The input movie, with every key press and
click: [filmes/rota-completa.txt](filmes/rota-completa.txt).

| | |
|---|---|
| ![](docs/images/16-gunpowder-storage.jpg) Gunpowder Storage: the bomb sets off the powder | ![](docs/images/34-remove-tab-before-use.jpg) Remove Tab Before Use: fire takes out the support |
| ![](docs/images/38-power-station.jpg) Power Station: 8 people with one lightning potion | ![](docs/images/end-screen.jpg) The end: "Crush all castles" |

## How it works
```mermaid
flowchart LR
  A[Headless Ruffle<br/>enters the castle] -->|physics snapshot| B[Rust copy of the physics<br/>tries thousands of shots]
  B -->|best plan| C{Ruffle checks:<br/>ends on the predicted frame?}
  C -->|yes| D[Added to the movie,<br/>on to the next castle]
  C -->|no| B
  D --> A
```

## Documentation
- **[The process](docs/process.md)**: the story of the project, what went wrong, how it was solved and the lessons.
- **[Technical notes](docs/technical.md)**: measurements, how the game works inside, commands and files.
- **[Guide notes](docs/guide-notes.md)**: tips from DieselR8's guide used in the route.

The code, folder names and command options are in Portuguese; the technical notes have a small glossary.

## Verify it yourself
On Linux, with Rust, Node and Python:
```
./baixar.sh       # downloads the game (not stored in git)
./preparar.sh     # downloads Ruffle 0.8.0, applies the patch and builds it
python3 ferramentas/final.py rota=resultados/rota-completa-piloto.json
```
Tested on a clean copy of the code: same time, 50 castles, 0 differences.

## What is not proven
- That the real Flash Player gives the same result as Ruffle.
- That this is the fastest possible time. The search only looked at 1 or 2 shots, and did not try switching projectiles
  in castles 1 to 25.
- Exactly where the human record starts and stops the clock. The number comes from an analysis of the video.
