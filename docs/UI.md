# Interface: one light from the menu to the finish

This is the brief for everything the player reads: menu, ride, finish. It is written so that the in-ride texts can be redrawn without guessing. Look and mood come from [DESIGN.md](DESIGN.md); colours, fonts and shapes come from `crates/ui`.

![Six moments of a ride](images/ui/ride.jpg)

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

## The direction: shadow on the snow

![Three directions](images/ui/directions.jpg)

From top to bottom: **shadow and garland**, a scrap of a **paper map**, a **knitted ribbon**.

The first one is chosen. The paper is charming but it is a card again: too bright at dusk and pale on sunlit snow. The ribbon is readable but takes a strip of the frame for good and looks like a frame around the game. The shadow uses what is already in every picture: violet shadows on snow and warm bulbs. It has no outline to notice, and it is the menu's own idea carried into the ride. **Paper and knitting are not to be mixed in.**

Five rules follow:

1. No text or bulb sits above 0.80 of the frame height. Only the soft end of a shade goes higher, and it is gone by 0.61. The top of the frame is always empty.
2. No plates, capsules, outlines, blur, badges or icons. Only the key caps from the Controls screen keep an outline.
3. Two places only: **the corner** (what you have) and **the trail** (what you do now). One element in each.
4. If nothing changed, nothing is shown. An ordinary minute of riding has an empty screen.
5. No points, multipliers, exclamation effects or shaking. Success means that one more bulb is lit.

## Units

`v` is the ride unit in pixels; `scale` is the display density.

```text
v = scale * max(0.82, min(width_pt / 1280, height_pt / 800)) * text
text = 1.0, or 1.35 with "Large text"
```

At 16:9 and 16:10, `800v` or slightly more is the height of the frame, so `1v = 0.125% H`. Unlike the menu's `unit`, there is no upper limit of 1.5: on a big monitor at density 1 the text would become too small for a glance. The menu keeps its own `unit`.

| Name | Face | Size | Share of H | At 720 / 1080 | Used for |
| --- | --- | --- | --- | --- | --- |
| `said` | Serif | 27v | 3.4% | 24 / 36 px | place, trick, find |
| `line` | Text | 19v | 2.4% | 17 / 26 px | everything else |
| `count` | Strong | 19v | 2.4% | 17 / 26 px | the number that changes |
| `key` | Strong | 15v | 1.9% | 14 / 20 px | inside key caps |

Colours are the existing ones: `CREAM` (255,243,226) text, `MUTED` (238,223,208) secondary, `AMBER` (255,216,146) what has just lit up, `BULB`, `DARK_BULB`, `GLOW`, `WIRE`. One new colour: `SHADE` = (70,60,126), the violet of real shadows in the frame.

### Anchors

| Anchor | Position |
| --- | --- |
| Bottom baseline | `H - 50v` (0.94 H) |
| Corner bulb | `x = max(menu_axis, W/2 - 0.8H)`, `menu_axis = (clamp(0.085 * W/v, 36, 150) + 6) * v` |
| Corner text | corner bulb + 24v |
| Trail | centred on `W/2` |

At 16:9 and 16:10 the corner is on the same vertical as the bulbs of the menu, so pause and finish seem to grow out of it. On wide screens it moves towards the rider, so the eye does not travel.

### Shade

This is the existing `SCRIM` shape with another colour and tint. `scrim` needs these two as parameters (both are already fields of the instance); **the shader does not change**.

| | Rect (x, y, w, h) | Radius | Soft | Strength |
| --- | --- | --- | --- | --- |
| Corner | from `-700v` to `right - 10v`, from `top + 4v` to `H + 700v` | 150v | 240v | 0.96 |
| Trail | from `-900v` to `W + 900v`, from `top + 6v` to `H + 500v` | 10v | 150v | 0.96 |

`right` is the right end of the corner text; `top` is the baseline minus 24v (26v for hints and serif lines). In other words, the solid part of the corner shade ends 10v before the text does, and its soft edge covers the rest.

- Colour `SHADE`, brightness limit 28/255 as in `PLUM`.
- Tint 0.62 in daylight, 0.30 at dusk: `mix(0.62, 0.30, smooth((tod - 0.45) / 0.25))`. Strength is never lowered: spray lit by a lantern is bright at dusk too.
- **One shade for the texts.** The trail band already covers the corner. When both places are busy draw only the band; corner strength is `0.96 * corner_alpha * (1 - trail_alpha)`. The chase may add its own shade, so two is the limit.
- Draw the shade first, then glows, then text.

The limit guarantees contrast without knowing what is underneath. Over pure white, the worst case: cream 5.7:1, muted 4.8:1, amber 4.6:1. Measured in the mock-ups on sunlit snow, against the sun, in spray and at dusk: 4.9:1 at the lowest.

## Every notice

![Notices on sunlit snow and at dusk](images/ui/notices.jpg)

Each one on sunlit snow (left) and at dusk (right).

Times are appear / hold / leave, in seconds. All of them only fade, except where "motion" says otherwise.

### Corner

| Notice | What is drawn | Time | Motion |
| --- | --- | --- | --- |
| **Light picked up**, goal in progress | Cord with as many bulbs as the goal needs (up to 12), then `7` amber and `of 12` cream | 0.15 / 2.2 / 0.5 | The new bulb swells from 3.4v to 4.6v and gives a 34v glow, back in 0.5 s |
| Light, goal done or no such goal | One bulb and `14 of 23` | same | same |
| **Rail metres** | Cord of 10 bulbs, each a tenth of the goal, `84` and `of 120 m`. Shown after 5 m on a rail | 0.25 / while on the rail + 1.6 / 0.5 | Bulbs fill smoothly; the number changes at most 5 times a second |
| **Seconds of air** | Cord with one bulb per second (up to 12), `6.4` and `of 9 s` | after landing, 0.15 / 2.0 / 0.5 | Bulbs fill in 0.4 s |
| **Goal done** | Bulb, amber text in the past tense: `12 lights gathered` | 0.2 / 2.6 / 0.6 | The full garland glows for 0.3 s, then turns into this line |
| **Place name** | Bulb, `said`, cream | 0.5 / 2.4 / 0.8 | none |
| **Checkpoint** | Bulb in a ring (radius 9v, 1.4v), `Camp` | 0.2 / 1.4 / 0.5 | none |
| **Record pace** | On the camp line, 14v further: amber `1.4 s ahead`, or muted `0.8 s behind`. Never red. Only if there is a best ride | with the camp, hold 2.0 | none |
| **Ghost nearby** | Nothing on the screen: the ghost itself is in the world. Its name and time are never shown over it | | |
| **Journal find** | Bulb, `said` with the name, 14v, muted `in the journal` | 0.3 / 2.6 / 0.6 | none |

Garland: the cord goes from corner bulb `- 4v` at `baseline - 10v`; width `max(96, 13n)v`, sag 5v, line 1.5v in `WIRE` mixed 25% to `MUTED`. Bulbs have radius 3.4v and hang 2.4v below the cord. The number begins 16v after the cord, the rest 6v after the number. A single corner bulb has radius 4.6v and is centred 0.27 of the letter size above the baseline.

Fractional goals fill the last bulb partly (`lit` from 0 to 1), as loading does today. With several goals only the one that has just changed is shown. Total width stays under 0.22 W at 16:9.

### Trail

| Notice | What is drawn | Time | Motion |
| --- | --- | --- | --- |
| **Key hint** | Key caps and words, `line`, gaps 10v | 0.35 / until done, 1.6 to 7 / 0.35 | none |
| **Gamepad hint** | Face buttons: the same dark fill in a 28v circle. Sticks: an empty 28v ring with `L` or `R` and two small chevrons for the direction. Shoulders are key caps `LB`, `RB` | same | none |
| **Level phrase** | One line, cream, up to 36 characters | 0.3 / 1.0 + 0.05 per character / 0.5 | none |
| **Trick** | `said`, on landing: `Backflip + 360`; the last part amber, the others muted | 0.16 / 1.6 / 0.5 | none |
| **Combo** | The latest trick as above; 13v below the baseline a cord with one bulb per trick, 18v apart, sag 4v, radius 2.8v, up to 8. No multiplier, no sum | while the combo is alive + 1.6 / 0.6 | A new bulb lights in 0.15 s. Landed clean: all glow once. Fell: the garland goes out in 0.4 s |
| **Fall** | Key and `hold to rewind`, 0.6 s after the fall | 0.3 / while down, up to 5 / 0.3 | none |
| **Rewind** | Cord with 8 bulbs, 22v apart, sag 8v, radius 3.8v, at `H - 50v`. They go out from the right as the stored time runs out. No words, no tape noise | 0.12 / while held / 0.4 | Bulbs only; the world does the rest |
| **Photo saved** and errors | One line, cream | 0.2 / 2.2 / 0.6 | none |

A trick wider than 420v shows its last two parts; the garland still counts all of them. The rewind key is chosen by its own task; `R` in the pictures is a stand-in.

### The chase

The shadow of what is behind falls over your heels. It is not a gauge and has no words after the first phrase. `k` is today's `threat` value from 0 to 1.

- **Bear.** Shade centred on `W * (0.5 + 0.42 * side)`, width 0.22 W, top at `0.955 H`, radius 60v, soft `(0.14 + 0.16k) H`, tint 0.70, strength `min(1, 1.25k)`. On top of it at the bottom edge: `GLOW`, radius `(110 + 110k)v`, alpha `k`; `BULB`, radius `(50 + 50k)v`, alpha `0.75k`. Both breathe by 20% as today.
- **Avalanche.** The same shade over the full width, top at `0.91 H`, soft `(0.10 + 0.10k) H`, and nine pale glows (196,190,255) along the bottom edge, radius 0.10 W, alpha `0.42k`. A phrase in the trail still gets its usual band: at a small `k` the avalanche alone is too light for text.

Shade is seen on sunlit snow, light is seen at dusk; together they work in any level. This does darken the lowest part of the frame a little, which the old version avoided on purpose, and it is worth it: the old glow could not be seen on the snow where the bear actually runs.

## Who gives way

At most two elements at a time: corner and trail. The chase counts as one of them. While it shows (`k > 0.15`), there is room for one text: the trail if it is busy, otherwise a light or a goal in the corner. Places, camps and finds stay silent.

**Trail**, highest first: rewind, fall, level phrase about danger, key hint, trick or combo, other level phrase, photo.
**Corner**, highest first: goal done, rail metres, light, seconds of air, find, camp, place.

- A higher one replaces a lower one after a 0.2 s fade. Equal ones follow each other; a new light only updates the garland already on screen.
- A replaced goal, find or first key hint returns later. A trick, place, camp or counter does not. Nothing waits longer than 6 s, except goals and finds.
- In the air only the chase and counters are visible; new hints and phrases wait for the landing. Danger phrases do not wait.
- After a phrase the trail rests for at least 0.8 s, except for tricks and rewind.
- If less than 32v is left between the two places, the corner first drops the words and keeps the garland and number; if that is not enough, it waits.
- Pause freezes the clocks, as now. Restart and rewind clear both places.

## Screens around the ride

![Finish, map, journal, outfits](images/ui/screens.jpg)

They all keep the menu's column, side shade, 46u serif heading and bulbs. Sizes here are in the menu's `unit` (`u`). Names and frames in the pictures are examples.

- **Finish.** Under the heading hangs a garland of all lights of the level, 400u wide, sag 13u; the gathered ones are lit from left to right in 0.6 s. Then `14 of 23 lights`, the goals with their bulbs, the time (amber if it is a record), and finds of this ride in one line. Rows are 32u apart, the menu follows after 54u. No totals, grades or stars. If there is no room (below 700u), the line of finds goes first.
- **Map, up to 12 levels.** Modes stand in one row under the heading; the garland hangs under the chosen one, as under the hero's name. Left and right change the mode, up and down the level. Levels are 41u apart, letters 21u. The hour of the day moves from the list to the details on the right. Passed: lit bulb. Open: dim bulb, ring when chosen. Closed: small dark dot, 72% text. The slope grows with the list. With less than 700u of height the list shows 7 rows around the focus and the cord runs on beyond the edges.
- **Modes without levels** (long descent, ride of the day) use the same place: a single lamp on the slope and their details. The days are a row of bulbs, one a day.
- **Journal.** Places, Tricks, Encounters in the same row of tabs. Found things are lit rows, 38u apart, with details on the right (name in 30u serif, where, one sentence). Everything not found is one row: dark bulbs and `four more out there`. No question marks, no percentages, no thumbnails.
- **Outfits** are on the hero screen, because the hero is standing there wearing them. A row for each thing; a set is a disc of radius 8u, a `gradient` from the main colour at the top to the second one at the bottom (the picture shows a hard split, which the renderer cannot do); the chosen one has a ring of 12u. Closed ones are small dark dots, and the condition is shown in place of the name when focused.
- **Settings** get "Large text" and "Language". `MAX_ROWS` grows with the lists; from 12 rows the step is 38u instead of 42u.

## Sizes, languages, comfort

![720p, large text, 16:10, 21:9](images/ui/sizes.jpg)

Top: 1280×720, the same with large text. Bottom: 16:10 and 21:9 in English.

- **Large text** multiplies `v` by 1.35. In the top right picture the corner has dropped its words to keep the distance.
- **Reduced motion:** no swelling, no breathing, no gradual filling, no bulbs lighting one by one. Bulbs change at once; everything only fades in and out within 0.2 s. The chase holds an even light. During rewind the bulbs still go out: this is information.
- Text never carries meaning by colour alone: pace has a word, bulbs have a number next to them.
- Russian is usually 10-25% longer. Test both languages with the longest strings, not with the average ones.
- Decimal separator follows the language: `6,4 с` and `6.4 s`.

### Words

Short, calm, on one line. Up to 36 characters in a phrase, up to 24 in the corner. No long dashes.

| Where | Russian | English |
| --- | --- | --- |
| Checkpoint | Привал | Camp |
| Pace | быстрее на 1,4 с / медленнее на 0,8 с | 1.4 s ahead / 0.8 s behind |
| Counters | из 12, из 120 м, из 9 с | of 12, of 120 m, of 9 s |
| Goals done | 12 огоньков собрано / 120 м по перилам / 9 секунд в полёте / Без падений | 12 lights gathered / 120 m on rails / 9 seconds in the air / Not a single fall |
| Find | в журнале | in the journal |
| Jump | удержать и отпустить | hold and release |
| Rail | баланс, спрыгнуть | balance, hop off |
| Fall | удержать: отмотать | hold to rewind |

Current level phrases that are too long to read on the move:

| Now | Russian | English |
| --- | --- | --- |
| Наклоняйся влево и вправо, доска сама пойдёт в дугу | Наклонись, и доска пойдёт в дугу | Lean, and the board will turn |
| Зажми прыжок перед кромкой и отпусти на самом краю | Прыжок: отпусти на самом краю | Let go of the jump at the edge |
| В воздухе держи грэб: чем дольше, тем красивее | Держи грэб, пока летишь | Hold the grab while you fly |
| Впереди карниз. Держись прямо, внизу мягко | Карниз. Прямо, внизу мягко | A ledge. Straight on, soft below |
| Главный трамплин. Отпусти прыжок и сразу жми назад: это сальто | Большой прыжок. Назад: сальто | The big jump. Back for a flip |
| Просека узкая. Чем раньше начнёшь дугу, тем легче | Просека узкая, поворачивай раньше | Narrow here, turn early |
| Медведь! Не тормози, он не любит быстрых | Медведь! Не тормози | A bear! Do not slow down |
| Сосны падают. Уходи туда, где просвет | Сосны падают! Ищи просвет | Falling pines! Find the gap |
| По бревну можно проскользить: заезжай с сугроба | На бревно можно с сугроба | The drift leads onto the log |
| Лавина! Вниз, и не оглядывайся | Лавина! Только вниз | Avalanche! Straight down |
| Лесопилка. Заезжай на перила с сугроба и держи баланс | На перила можно с сугроба | The drift leads onto the rail |
| С перил на перила: прыгай у самого конца | С перил на перила: прыжок в конце | Rail to rail: jump at the end |
| Сугроб слева ведёт прямо на конёк крыши | Сугроб слева ведёт на крышу | The left drift leads to the roof |
| Слева верёвочный мост. Справа спокойнее | Слева мост, справа спокойнее | Bridge on the left, calm right |
| Огни деревни. Последний спуск на сегодня | Последний спуск на сегодня | The last ride of the day |

## Notes for the build

- Everything is `scrim`, `glow`, `dot`, `cord`, `line`, `border`, `rect` and `text`. The busiest moment, a 12 bulb garland, a combo and one shade, is under 200 instances of the 4096 available.
- **Changing numbers must not go through `shape` as whole strings.** Every new string allocates in the line cache (`metres`: 120 new strings per rail). Draw digits one by one from ten prepared strings, each centred in the width of `0`, and take `of`, unit and goal value from strings prepared at the start of the level. Tricks are assembled the same way from prepared parts.
- `warm` has to cover the new styles: `said`, `line`, `count` and `key` in both languages, digits, and ready lines for places, goals and phrases of the level.
- The shade is a full screen-width fill of about 28% of the pixels at most (16% for the corner). On the portable renderer each scrim is a separate draw that reads the frame, one more reason to keep them few. Measure with `--bench` before and after, with a trail notice held on screen.
- `tod` for the tint has to reach `draw::hud`; it does not today.
- Remove the place board, `plate`, the capsule in `line`, the lights counter in the top right and the text "Контрольная точка".

### Done when

- [ ] `--film --ui ride` on every level: no text or bulb above 0.80 H, no more than two elements, nothing over the rider or the way ahead
- [ ] each notice looked at on sunlit snow, against the sun, in spray and at dusk, at full size and at a quarter of it
- [ ] the contrast test (`backing_only`) covers the new shade: at least 4.5:1 for cream, muted and amber
- [ ] both languages, keyboard and gamepad, 1280×720, 16:10, 21:9, large text, reduced motion
- [ ] no allocations per frame on a rail with a running counter
