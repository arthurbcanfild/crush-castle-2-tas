# The process: how it was made

The story of the project, from "is this even possible?" to castle 50: what was done, what went wrong and what is still open.

## The challenge
Crush the Castle 2 is a Flash game where you knock down castles with a trebuchet. The human Any% record (finish all 50
castles as fast as possible) is 9:31, by DieselR8. The idea was to make a **TAS**, a run planned frame by frame by a
program instead of played live, and get below that time.

The ground rules:
- Any% of the Flash version, below 9:31.
- Everything runs in the cloud, nothing on the PC.
- The game file does not go into git.

## Timeline (December 25, 2026, UTC)
| Time | What happened |
|---|---|
| 01:36 | Feasibility study: the game runs in Ruffle and its code can be read. |
| 01:43 to 02:11 | **Stage 1.** Game running without a screen, one frame at a time, with exact repetition. |
| 02:43 | **Stage 2.** The copy of the physics gives the same result as the game, bit for bit, on castle 1. |
| 02:54 | The pilot starts chaining castles on its own. |
| 03:23 | 22 castles. |
| 04:01 | Short opening and video recording. |
| 04:12 to 06:16 | Stuck on hard castles. |
| 07:53 | Castle 50 and the end screen. |
| 08:03 | Whole movie verified from scratch: 50 castles, 0 differences. |
| 08:22 | Video recorded. |

## Stage 1: controlling the game
Ruffle is a program that runs Flash games. It was built without a screen and modified so that we control the clock and
the random numbers. That way, the same input movie always produces the same game.

Castle 1 came out at 233 frames (5.83 s). The problem: only **57 shots per minute** could be tested, and a serious
search needs thousands per castle.

## Stage 2: copying the physics
The way out was to rewrite the game's physics and rules in Rust and use Ruffle as the judge. The copy was only worth
something if it gave **exactly** the same result: position, angle and speed of every piece, on every frame, down to the
last bit. On castle 1 this made it possible to test more than 15,000 shots per minute.

It did not match at first. Each difference showed up on an exact frame, which showed where to look:

| Frame of the difference | Cause |
|---|---|
| 489 | The game changes its particle seed every 30 frames and uses up a random number for it, even with no particles on screen. |
| 660 | The moment when the match "goes live", 60 frames after the restart, was missing. |
| camera | Off only in the last bit. It matched once the exact animation formula was copied. It matters because the trebuchet only takes commands while it is on screen. |

There was also a curious bug: just by **looking** at the game state, the reader woke up a part of the code that had not
been used yet, and that used up a random number. The test was changing its own result.

## The pilot
With the copy ready, an automatic pilot started doing the route by itself: enter the castle, search for the best plan in
the copy, check it in Ruffle, leave by the shortest path and enter the next one. No plan went into the movie without
being confirmed.

Three castles made it stop:

| Castle | Problem | Solution |
|---|---|---|
| 26, Chain Reaction | Starts with the parachute bomb, which the search cannot use. | Switch to the triple iron balls on the projectile wheel. |
| 34, Remove Tab Before Use | Neither iron, bombs nor stone could kill the only person inside. | Fire potion, as the guide says. It is the slowest castle: 512 frames. |
| 43, Deep Within | No plan of up to 2 shots worked with a single projectile. | Freeze potion first, triple bombs second. The freeze idea came from the guide. |

![Deep Within](images/43-deep-within.jpg)
*Deep Within: the part frozen by the first shot, on the left.*

Freeze followed by triple iron balls also solved castles 45, 46, 48 and 49. The searches behind the accepted plans added
up to 3 h 38 min of machine time on 4 cores, not counting failed attempts.

## Tricks that save time
- **R key when entering a castle:** skips the camera delay, so the launch is accepted 38 frames earlier.
- **Leaving with the map button** on the frame of the last kill, instead of waiting for the victory window: 1 frame
  instead of 41.
- **Short opening:** from "New Game" to the first castle in 7 frames, instead of the pilot's 200.

## Where the tips came from
YouTube cannot be opened from the cloud machine. The strategies came from an analysis of DieselR8's guide video, its
transcript and screenshots, all sent by the project owner, who also caught a mistake: one of the reference videos was of
the first game. The guide decided precisely the castles where the search got stuck.

## Lessons
- Copying the physics only pays off with a judge. Comparing frame by frame shows an error where it starts.
- Checking every plan in the game lets you use the copy even where it has not been compared in depth.
- The random state carries over from one castle to the next: changing castle 5 means redoing all the following ones.
- A good player's knowledge was worth more than brute force on the hard castles.

## Still open
- **Castles 1 to 25 without switching projectiles.** There is probably time to gain there, but it was not measured.
- **Slowest castles, good targets:** 34 (512 frames), 43 (468), 23 (460), 6 (430), 47 (405) and 24 (401).
- **Real Flash Player:** not tested. If the random numbers fall differently there, the movie loses sync.
- **Fire, lightning, freeze and bombs:** confirmed by the frame on which the castle ends, not bit for bit.
- **Acid, remote bomb, parachute and portal:** never used in a plan, so their copy was never compared.
- **One failure with no known cause:** when resuming at castle 43, the pilot once failed to find the button on the map.
  On a retry, it did.

## What is not in git
- The game: `baixar.sh` downloads and checks the file.
- Ruffle's source code: `preparar.sh` downloads version 0.8.0 and applies our patch.
- The game's decompiled code: `ferramentas/decompilar.sh`.
- The video (56 MB): the command to record it again is in the [technical notes](technical.md).
