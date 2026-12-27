# Interface: one light from the menu to the finish

This is the brief for everything the player reads: menu, ride, finish. It is written so that the in-ride texts can be redrawn without guessing. Look and mood come from [DESIGN.md](DESIGN.md); colours, fonts and shapes come from `crates/ui`.

The pictures are mock-ups over real frames of the game. They were drawn with a port of `paint.rs` and `ui.metal`, so everything in them is within reach of the current renderer. Letters are Source Serif 4 and Inter from `crates/ui/fonts`; on a Mac the system faces are used and widths differ a little, so always measure.

## What works in the menu, and what fails in the ride

The menu is good because:

- **Text lies in dusk, not on a plate.** The shade starts at the edge of the frame and has no outline.
- **One motif carries meaning.** Bulbs on a sagging cord show loading, focus, volume and the chosen hero.
- **There is one axis.** The cord, bulbs and words hang on the left; the picture stays free on the right.
- **Two voices.** Serif names things, the sans-serif explains. Cream is text, amber is what is lit.

The ride breaks each of these rules:

| Today | Why it looks wrong |
| --- | --- |
| Place board on ropes, 62u high, at the top | A card with a border and shadow over the best part of the picture. Its fall from the top edge pulls the eye away from the way down |
| Trick text in a blurred brown cloud | On sunlit snow it is a dirty stain; at dusk it is a brown smear on violet snow |
| Hint in a rounded dark capsule | An app notification: hard outline, no relation to snow or light |
| Trick and hint stacked, with a place board above | Up to four separate things at once: top, centre, bottom, top right corner |
| Lights counter in the top right | A second style, far from the rider, and it does not say "of how many" |
| "Checkpoint" in 30u serif for 2.8 s | The largest text of the ride for the least important news |
| Chase glow at the bottom edge | Orange light added to bright snow is almost invisible |

## The direction: a quiet line on the snow

![Now, first version, new](images/ui/comparison.jpg)

The same frames with the current texts, with the first version of this brief, and with this one. In the second row the new version shows nothing: a camp needs no words, and the flip was already taught by a key hint.

The first version put texts on a violet band across the frame. It read well and took a quarter of the picture. **It is withdrawn**: no band, no spot of shade, no corner. The player looks at the snow ahead, so a text has to be small, rare and slow, and most news is better told by the world itself.

Five rules follow:

1. **One line, one place.** Centred at the bottom edge, never two at once. The rest of the frame is always empty.
2. **No backing of any kind.** Letters carry their own thin shadow.
3. **What is seen in the world is not repeated in words.** Details wait for the finish and the journal.
4. **Texts wait for a calm moment**, and if it does not come they are dropped. Only danger does not wait.
5. **A known level is almost silent.** Under 5% of the ride has a text on it.

No points, multipliers, exclamation effects or shaking.

## Units and look

`v` is the ride unit in pixels; `scale` is the display density.

```text
v = scale * max(0.82, min(width_pt / 1280, height_pt / 800)) * text
text = 1.0, or 1.35 with "Large text"
```

At 16:9 and 16:10, `1v` is about 0.125% of the height. Unlike the menu's `unit`, there is no upper limit of 1.5.

| Name | Face | Size | At 720 / 1080 | Used for |
| --- | --- | --- | --- | --- |
| `line` | Strong | 18v, at least 17 px | 17 / 24 px | hints, advice, goals, garland number |
| `warn` | Strong | 20v, at least 18 px | 18 / 27 px | danger |
| `said` | Serif | 23v, at least 20 px | 21 / 31 px | names: trick, place, find |
| `key` | Strong | 13.5v, at least 12 px | 12 / 18 px | inside key caps |

The mock-ups were drawn with a `line` of 16v. In the game it read weakly on bright snow in motion, so it is one eighth larger here.

- **Position:** centred on `W/2`, baseline `H - 34v`. Parts are 7v apart.
- **Colour:** all letters are `CREAM` (255,243,226). Only the bulb is warm. Amber letters with a dark edge look like old film subtitles.
- **Letter shadow:** the same glyphs in `INK` (40,30,74) under the text: 8 copies on a circle of 2.7v with alpha 0.18 and 8 on a circle of 1.1v with alpha 0.42. No blur and no new shader.
- **Bulb:** radius 3v, `BULB`, glow 15v at 0.6. Under it three `INK` dots, 3.6v, 2.2v and 1v wider, alpha 0.12, 0.18, 0.30.
- **Garland:** 9v per bulb, up to 12, sag 3.5v. Lit bulbs 2.8v, dark ones 2.1v, cord 1.2v with `INK` cords of 4v (0.16) and 2.2v (0.30) under it.
- **Key cap:** 23v high, radius 5v, the dark fill of the Controls screen. A gamepad button is the same cap with its letter; a stick is `L` or `R` in a ring of 23v.

### Measured

Share of a 1920x1080 frame whose brightness changes by 8 of 255 or more:

| | Now | First version | New | Limit |
| --- | --- | --- | --- | --- |
| Row 1 of the picture | 5.7% | 24.5% | 0.14% | 5% |
| Row 2 | 6.8% | 23.1% | 0% | 5% |
| Row 3 | 1.8% | 6.4% | 0.25% | 5% |
| Widest line, 32 characters | | | 0.32% | 5% |
| Its text box | | | 0.52% (0.89% with large text) | 1.5% |

These are the mock-ups. In the game, on the sunlit snow of level 1, counting pixels that change by more than 10 of 255 (text box in brackets):

| | 1280x720 | 1280x800 | 2560x1080 |
| --- | --- | --- | --- |
| Longest advice, Russian | 0.41% (0.61%) | 0.44% (0.67%) | 0.28% (0.43%) |
| The same with large text | 0.67% (1.05%) | 0.76% (1.15%) | 0.50% (0.80%) |
| Longest trick name | 0.44% (0.70%) | 0.48% (0.77%) | 0.32% (0.53%) |
| Key lesson | 0.40% (0.64%) | 0.44% (0.67%) | 0.28% (0.43%) |
| Half garland | 0.16% (0.29%) | 0.18% (0.34%) | 0.12% (0.22%) |

Nothing is drawn above 0.93 H, or 0.91 H with large text.

Contrast of cream against the middle value of the shadow around the letters: sunlit snow 4.5:1 to 7:1, up to 8:1 on a wide screen, dusk 11:1 to 13:1. Without the shadow the same snow gives 1.9:1. Below 15 px the shadow eats thin strokes, so this is the smallest size.

## Every message

![Notices on sunlit snow and at dusk](images/ui/notices.jpg)

| Message | Decision | What the player gets |
| --- | --- | --- |
| **Danger** | Keep | `Logs! Keep to the right`. On a level already finished, one word: `Logs!` |
| **Light picked up** | Without words | The light flies into the lantern, see below |
| **Half of the lights goal** | Keep, once | Garland and `6 of 12` |
| **Goal done** (lights, rails, air) | Keep, once each | Bulb and `12 lights gathered` |
| Goals known only at the end (no falls, time, lead) | Remove | Finish |
| **Rail metres, seconds of air** | Remove | The goal line when it is done, the number at the finish |
| **Trick** | Only a kind that is new for the journal | Its name, once ever. A grab or a plain 180 never |
| **Combo** | Only from three linked tricks | On landing: a bulb for each trick and the name of the last one. Not on finished levels |
| **Checkpoint** | Without words | The beacon flares up, the sound stays |
| **Pace against the record** | Remove | Finish |
| **Place name** | First visit only | Name in `said`. Then only in the journal |
| **Journal find** | First time only | Its name |
| **Key lesson** | First ride only | Turn, jump, flip, grab on level 1, balance on level 6. The rest is in Controls |
| **Level advice** | First ride only | One short line |
| **Mood phrases, "it fell behind", "it caught up"** | Remove | The world and the music say it |
| **Fall** | First two falls of a session, or after 3 s on the snow | Key and `hold to rewind` |
| **Rewind** | Keep while held | Garland of 8 bulbs going out from the right |
| **Ghost nearby** | Remove | The ghost is in the world |
| **Photo saved** | Only in photo mode | As now |

### A light goes into the lantern

The rider already carries a lantern, so the count lives there:

1. The picked light flies to the lantern in 0.35 s along a low arc (up to 40v), with a short fading trail.
2. The lantern warms up on arrival and calms down in about 1 s. This is the one answer to every light, and it is where the player already looks.
3. Its steady glow grows with the share of lights gathered, from 0.7 to 1.3 of today's. The exact number is on the pause screen and at the finish.

Only half and the whole goal are shown as a line. The first light needs no garland, because the flight explains itself, and "one left" is not shown because it would send the player looking around at speed.

### Times

Appear / hold / leave, in seconds. Everything only fades, with a smooth curve; nothing moves, grows or blinks.

| Message | Time |
| --- | --- |
| Danger | 0.25 / 1.65 / 0.5; one word 0.25 / 0.85 / 0.5 |
| Goal done | 0.4 / 1.7 / 0.5 |
| Half, trick, combo | 0.4 / 1.1 to 1.3 / 0.5 |
| Place, find | 0.4 / 1.5 / 0.5 |
| Advice | 0.4 / 0.3 + 0.045 per character / 0.5 |
| Key lesson | 0.4 / until done, 1.5 to 2.5 / 0.5 |
| Fall, rewind | 0.3 / while it lasts, up to 5 for the fall / 0.3 |

## When a text may appear

![Six moments](images/ui/ride.jpg)

**Danger** appears at once and replaces what is on screen. The event has to come early enough to act: the logs in level 6 are called about 3 s ahead. Rewind also appears at once, because the player holds the key.

**Everything else** waits until all of this is true:

- the board is on snow: not in the air, not on a rail, not fallen, at least 0.5 s after landing;
- no jump, rail or obstacle within the next 2.6 s of the way;
- `threat` is below 0.35, and at least 4 s have passed since a chase began;
- more than 2 s after the start, more than 6 s before the finish;
- at least 4 s since the last text (6 s on a finished level);
- no more than 8 s of text in the last 40 s (4 s on a finished level).

If the rider takes off while a text is shown, it leaves in 0.3 s. It does not come back.

**Order:** danger, rewind, fall, goal done, key lesson, trick, find or advice, half, place.

**How long a message waits:** trick, combo and advice 4-5 s, place 5 s, half 6 s, find 8 s; goals and lessons until a calm moment. A dropped message is not lost: goals, tricks, finds and places are at the finish and in the journal.

Pause freezes the clocks. Restart and rewind clear the queue.

### How much of the ride it takes

Share of the ride with any text on screen. Limits: 25% on a first ride, 15% on a finished level.

| Level | Ride | Now | First version | **New, first ride** | **New, finished level** |
| --- | --- | --- | --- | --- | --- |
| 1 | 126 s | 59% | 65% | **16.2%**, 7 messages | **3.8%**, 2 |
| 2 | 139 s | 59% | 57% | **8.8%**, 5 | **4.2%**, 3 |
| 3 | 128 s | 56% | 53% | **7.8%**, 4 | **4.5%**, 3 |
| 4 | 138 s | 57% | 51% | **16.3%**, 9 | **4.6%**, 3 |
| 5 | 140 s | 54% | 47% | **10.3%**, 6 | **3.4%**, 2 |

The first three number columns are for a first ride. Today two or more texts are on screen together for 13-23% of it; in the new version never.

In the game, `./play --words` rides every level with the autopilot and writes down each line:

| Level | First ride | Finished level | First ride, `Important` |
| --- | --- | --- | --- |
| 1 | 16.4% | 0% | 9.7% |
| 2 | 7.2% | 2.4% | 3.6% |
| 3 | 6.0% | 2.7% | 4.0% |
| 4 | 11.8% | 1.2% | 4.4% |
| 5 | 6.2% | 0% | 2.6% |

It is quieter than the simulation, because the autopilot takes few lights, and goals, finds and combos are not counted yet.

The table above is a simulation of the rules over logged autopilot rides (60 records a second) with the real events, places and lights of each level. Assumptions:

- the pace and the line are the autopilot's; a person will differ;
- the look ahead checks jumps only, not rails and obstacles, so the real queue will drop a little more;
- every light passed is taken. Without this the measured share of the current game is 51, 45, 37, 33 and 33%;
- goals are reached: rails at 70% of the ride, air after two thirds of the flights;
- one find at 45% and one combo at 62% of a first ride;
- lessons last 3 to 3.4 s, as for a slow reader;
- the autopilot hardly uses rails, so "now" and "first version" are lower than for a person;
- the chase edge, falls and rewinds are not counted.

## The chase

The sign lives on the very edge of the frame. It is not a gauge and has no words after the warning. `k` is today's `threat`, eased over at least 0.6 s.

- **Bear.** Three layers of shade `(54,44,138)` centred on `W * (0.5 + 0.40 * side)`, 1.0, 0.7 and 0.4 of 0.13 W wide, each narrower one 3v higher, round corners, soft `0.045 H * (1 + 0.4k)`, strength `0.55k` each. Together they are a low blue mound, like the shadow of the animal; one flat layer looked like a plate. At dusk strength `0.25k` and five `GLOW` lights of 30v along it, alpha up to `0.8k`. Visible area 0.5% by day, 0.3% at dusk.
- **Avalanche.** The same shade over the full width, top at `H - 2v`, soft `0.027 H * (0.7 + 0.5k)`, strength `0.8k`, with nine pale glows (196,190,255), radius 0.075 W, alpha `0.3k`, centres at `H + 14v`. Visible area 2.4%, nothing above 0.97 H.

It does not breathe. It is meant to be felt rather than looked at: the bear, the snow cloud, the camera and the sound carry the chase.

## Screens around the ride

![Finish, map, journal, outfits](images/ui/screens.jpg)

They all keep the menu's column, side shade, 46u serif heading and bulbs. Sizes here are in the menu's `unit` (`u`). Names and frames in the pictures are examples.

- **Finish.** Under the heading hangs a garland of all lights of the level, 400u wide, sag 13u; the gathered ones are lit from left to right in 0.6 s. Then `14 of 23 lights`, the goals with their bulbs, the time (amber if it is a record), and finds of this ride in one line. What the ride no longer says is told here: rail metres and seconds of air stand in the row of their goal (`84 of 120 m`), the pace is one line, `1.4 s faster than your best`, new tricks and places join the line of finds. Rows are 32u apart, the menu follows after 54u. No totals, grades or stars. If there is no room (below 700u), the line of finds goes first.
- **Map, up to 12 levels.** Modes stand in one row under the heading; the garland hangs under the chosen one, as under the hero's name. Left and right change the mode, up and down the level. Levels are 41u apart, letters 21u. The hour of the day moves from the list to the details on the right. Passed: lit bulb. Open: dim bulb, ring when chosen. Closed: small dark dot, 72% text. The slope grows with the list. With less than 700u of height the list shows 7 rows around the focus and the cord runs on beyond the edges.
- **Modes without levels** (long descent, ride of the day) use the same place: a single lamp on the slope and their details. The days are a row of bulbs, one a day.
- **Journal.** Places, Tricks, Encounters in the same row of tabs. Found things are lit rows, 38u apart, with details on the right (name in 30u serif, where, one sentence). Everything not found is one row: dark bulbs and `four more out there`. No question marks, no percentages, no thumbnails.
- **Outfits** are on the hero screen, because the hero is standing there wearing them. One row for the whole set, jacket to board; a set is a disc of radius 8u, a `gradient` from the yoke at the top to the jacket at the bottom; the chosen one has a ring of 12u. Closed ones are small dark dots, and the condition is shown in place of the name when focused, with the hero as a dark silhouette. The finish names a new one in a quiet line after the journal; a low window leaves that line out.
- **Pause** shows the lights and goals of this ride under the heading, for those who want the count.
- **Settings** get "Large text", "Reduce motion", "Language" and "Captions": `All`, `Important`, `None`.
  - *All* is the default. It is already quiet, and the lines of a first ride are useful exactly once; after that the game goes silent by itself, without a trip to Settings.
  - *Important* keeps danger, key lessons, goals done, fall and rewind. A first ride then has 4-15% with a text, a finished level 2-5%.
  - *None* removes every line and garland, danger included. The lantern, the beacons and the chase edge stay, because they are light, and so does the sound.
- `MAX_ROWS` of the settings grows with the lists; from 12 rows the step is 38u instead of 42u.

## Sizes, languages, comfort

![720p, large text, 16:10, 21:9](images/ui/sizes.jpg)

Top: 1280×720, the same with large text. Bottom: 16:10 and 21:9 in English.

- **Large text** multiplies `v` by 1.35. The longest line is then 0.6% of the frame.
- **Reduced motion:** the light does not fly, it goes out and the lantern warms up. Rewind bulbs still go out one by one: this is information. Texts only fade in any case. Until the player chooses, the setting follows the system.
- Text never carries meaning by colour alone.
- Russian is usually 10-25% longer. Test both languages with the longest strings, not with the average ones.
- Decimal separator follows the language: `6,4 с` and `6.4 s`.

### Words

Short, calm, on one line. Up to 34 characters, and better under 25. No long dashes.

| Where | Russian | English |
| --- | --- | --- |
| Pace, at the finish | на 1,4 с быстрее лучшего / на 0,8 с медленнее лучшего | 1.4 s faster than your best / 0.8 s slower than your best |
| Half of the lights | 6 из 12 | 6 of 12 |
| Captions | Надписи: все / важные / нет | Captions: All / Important / None |
| Goals done | 12 огоньков собрано / 120 м по перилам / 9 секунд в полёте | 12 lights gathered / 120 m on rails / 9 seconds in the air |
| Jump | удержать и отпустить | hold and release |
| Turn | поворот | turn |
| Flip, grab | в полёте: сальто / в полёте: грэб | in the air: flip / in the air: grab |
| Rail | на перилах: баланс | on rails: balance |
| Fall | удержать: отмотать | hold to rewind |

Level phrases. The short form is for danger on a finished level; advice is not shown there at all.

| Now | Russian | English |
| --- | --- | --- |
| Медведь! Не тормози, он не любит быстрых | Медведь! Не тормози / Медведь! | A bear! Do not slow down / A bear! |
| Сосны падают. Уходи туда, где просвет | Сосны падают! Ищи просвет / Сосны падают! | Falling pines! Find the gap / Falling pines! |
| Лавина! Вниз, и не оглядывайся | Лавина! Только вниз / Лавина! | Avalanche! Straight down / Avalanche! |
| Трещина впереди: прыгай с края | Трещина: прыгай с края / Трещина! | Crevasse: jump at the edge / Crevasse! |
| Брёвна! Держись правее | Брёвна! Держись правее / Брёвна! | Logs! Keep to the right / Logs! |
| Впереди карниз. Держись прямо, внизу мягко | Карниз. Внизу мягко | A ledge. Soft below |
| По бревну можно проскользить: заезжай с сугроба | На бревно можно с сугроба | The drift leads onto the log |
| Левее скалы круче и быстрее | Левее круче и быстрее | Left is steeper and faster |
| Лесопилка. Заезжай на перила с сугроба и держи баланс | На перила можно с сугроба | The drift leads onto the rail |
| С перил на перила: прыгай у самого конца | С перил на перила: прыжок в конце | Rail to rail: jump at the end |
| Сугроб слева ведёт прямо на конёк крыши | Сугроб слева ведёт на крышу | The left drift leads to the roof |
| Слева верёвочный мост. Справа спокойнее | Слева мост, справа спокойнее | Bridge on the left, calm right |

Removed because a key lesson says the same: "Наклоняйся влево и вправо", "Зажми прыжок перед кромкой", "В воздухе держи грэб", "Главный трамплин". Removed because the picture says it: "Просека узкая", "Отстал", "Тихо", "Гребень", "Ворота цеха открыты", "Огни деревни", "Перила вдоль улицы ждут".

## Notes for the build

- Everything the ride says goes through `Hud::post(Notice)`; the queue in `crates/ui/src/hud.rs` decides when. `./play --say NAME` holds a sample of any notice on screen.
- The beacon flares about a second before the rider passes it, while it is still in the frame.

- The line is `text`, `dot`, `glow`, `cord`, `rect` and `border`; `scrim` is left only for the chase edge. Letter shadows cost 16 extra instances per glyph: about 600 for the longest line, of the 4096 available, on a very small area. Check with `--bench` with the longest line held on screen.
- **No running counters are left**, so nothing needs to be shaped during a ride. `warm` prepares at the start of the level: danger, advice, lessons, goals, places, finds, trick names, `6 of 12`. A combined trick that is new is shaped once, on landing, as now.
- The queue is a fixed array of 8 entries with a kind, a time and a prepared line. No allocation per frame.
- "Next 2.6 s" needs a look ahead: speed times 2.6 s against the jumps, rails and obstacles of the level, sorted by distance. A fixed cursor is enough.
- The lantern is work in `crates/gfx/src/actors.rs`: picked lights now rise by 1.2 m and fade, they have to go to the lantern instead; its brightness gets a pulse and a base from the share gathered. The brightness must not change what the snow around shows at dusk too much: check that gathered lights do not wash out the shadows.
- `tod` has to reach `draw::hud` for the chase edge at dusk; it does not today.
- "Finished level", seen places, tricks and finds come from the save file.
- Remove the place board, `plate`, the capsule in `line`, the lights counter in the top right and the text "Контрольная точка".

### Done when

- [ ] `--film --ui ride` on every level: one line at most, nothing above 0.91 H, never in the air or on a rail except danger
- [x] measured by pixels: a text changes less than 1% of the frame, the chase edge less than 2.5%
- [ ] a log of a real ride on each level: 25% or less with a text on a first ride, 15% or less on a finished one
- [ ] each message looked at on sunlit snow, against the sun, in spray and at dusk, at full size and at a quarter of it, contrast at least 4.5:1
- [ ] all three values of Captions; with `None` a level can still be finished without surprises
- [ ] both languages, keyboard and gamepad, 1280x720, 16:10, 21:9, large text, reduced motion
- [ ] no allocations per frame during a ride
