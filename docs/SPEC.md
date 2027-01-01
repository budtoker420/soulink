# Soulink: game and engine spec

Name: **Soulink**. This document is the source of truth for what
we are building and in what order. Items marked **(proposed)** were recommended
during planning and stand until overruled; everything else was decided outright.

## 1. The game in one paragraph

A real-time, first-person 3D roguelike dungeon crawler with RPG elements and a
heavy emphasis on looting gear. The player descends through procedurally
generated floors of a grim, gothic-fantasy dungeon: fighting enemies, looting
them and the rooms they guard, hunting for secret rooms, and growing their
character's power through levels and better equipment.

## 2. Pillars

1. **Loot drives everything.** Gear is the main reward and the main source of
   power. Every fight and every secret room should be able to pay out something
   worth comparing against what the player is wearing.
2. **Exploration pays.** Floors hide secret rooms. Finding them is a skill the
   player gets better at, and they hold the best rewards.
3. **Every run is different.** Floors, enemies and loot are generated from a
   seed. No hand-built levels.
4. **Grim and readable.** Gothic mood, but the player can always tell what is a
   wall, a door, an enemy and a pickup.

## 3. Minute-to-minute loop

1. Enter a floor at its entrance.
2. Explore rooms and corridors in first person, in real time.
3. Fight the enemies found there.
4. Loot drops, chests and secret rooms; compare and equip gear.
5. Rest when it is quiet: a short rest once a floor, a long one once a
   layer.
6. Gain experience, level up, grow stats.
7. Find the stairs and descend to a harder floor.
8. Beat the layer's boss on the fifth floor and take the portal to [Town].
9. Train, trade, then take the portal back down into the next layer.

## 4. Game systems

### 4.1 Dungeon generation
- Grid-based floors generated from a 64-bit seed; the same seed and parameters
  always give the same floor.
- A game started without `--seed` gets a new run seed each time. `--seed`
  picks one, to play a run again. The picture and map modes (`--screenshot`,
  `--map`) use seed 1 unless given one, so what they put out repeats.
- Rooms joined by corridors, with doors between them. Every ordinary room is
  reachable from the entrance.
- **Secret rooms**: rooms attached to the layout through a hidden door that
  looks like a wall until found. Each holds two chests, and two in five an
  elite sealed in with them. It cannot see, hear or reach anyone until the
  door is found; then it comes for whoever it sees through the doorway, or
  waits inside for them if it sees nobody.
  - The stones of a hidden door are a touch darker than the wall round
    them (about a sixth), for a careful eye to find.
  - **(proposed)** That is all that gives one away. The hidden door is set
    where the way in leaves open ground, in the wall of an ordinary room or
    the side of a corridor that runs on past it, and never in the wall of a
    boss's arena. Whatever passage is dug from there to the room lies
    behind the door, and is no more seen or mapped than the room is until
    the door is found. No passage on any floor is a dead end: each leads on
    at both ends, if only to a shut door, so one that seems to stop short
    is never the sign of a secret room.
- **Lever doors and barred doors** (section 4.1e) shut side areas and
  shorter ways round, never the way to the stairs, and a lever is never
  behind its own door. With every door on a floor still shut, the stairs,
  every lever, the side a barred door opens from and every ordinary room
  but a vault can be walked to from the entrance.
- **(proposed)** **Shorter ways round.** Once a floor is laid out, passages
  are dug through the rock between places that lie near each other and are a
  long walk apart, so that a floor can be seen whole without walking all of
  it twice.
  - Each is one tile wide and dead straight, through at most 12 tiles of
    rock, its door among them, between two places at least 10 steps further
    apart on foot than through it.
  - It is dug only if it takes 20 steps or more off the walk it takes to see
    the whole floor and leave it: from the entrance to the nearest room not
    yet seen, again and again, and at the end to the stairs. The one that
    saves the most is dug first, and the next is judged with it there.
  - One is looked for to every five ordinary rooms. Most floors have fewer,
    for want of a place where one would save so much. None opens into a
    boss's arena or a vault.
  - Each is shut at its far end, the one further from the entrance on foot,
    where it meets that room or passage. Three in five are shut by a door
    barred on that far side. The other two in five are shut by a gate whose
    lever is at most 6 steps from its far side, or by a barred door if there
    is no wall there to put a lever on. So the player who comes on one from
    the near side finds a shut door, and opens it from beyond as the way
    back.
- **(proposed)** **Vaults.** A room with one door that nothing leads through
  may be shut behind a gate as a vault.
  - A floor has at most one down to the fourth and at most two from the
    fifth down. Each is there 60 times in 100, on a floor with a room that
    will do for it.
  - It is never the room the player arrives in, nor that of the stairs, a
    sub-boss or a boss, nor a secret room.
  - It holds one chest and nothing that fights. The chest is an ordinary
    one, and one of the floor's own, not one more: for each vault another
    room that would have had a chest goes without, while there is one.
  - Its lever is on a wall outside it, 4 to 16 steps from its gate, and
    where it can be is no further from the entrance than the gate is, so
    that the player comes by the lever first.
- A lever is never in a boss's arena, in a vault, beside a doorway, or
  worked from the entrance's own tile, and nothing is placed where one is
  pulled from or where a bar is taken off.
- **Traps** (section 4.1e) are of four kinds: darts, spikes, a flame jet and
  a gas vent. **(proposed)** Where they go is the same for all of them, each
  being laid with a plate and a slit whether or not its kind has any use for
  the slit:
  - A floor is given one to every six ordinary rooms and one more for every
    three floors down, at most 8, and at most 2 on the first floor.
  - The plate is 2 to 6 tiles from the slit in a straight line over plain
    floor, all of it in one room or all of it in one passage. They are laid
    in passages and in rooms by turns, and any two plates are 4 tiles or
    more apart, north to south or east to west.
  - None is in the room the player arrives in or fewer than 6 steps from
    the entrance, in a boss's or a sub-boss's room, in a vault, or behind a
    door that is hidden or shut; nor is a plate next to the stairs or a
    doorway, where a lever is pulled or a bar taken off, or where a chest
    or an enemy starts. No chest stands between a slit and its plate: a
    dart stops at one.
- **What that comes to**, over 200 floors at each depth: the steps of a full
  clear, with the ways round walled up and the vaults standing open and then
  as the floor is, and how many of each a floor has. The walk is the one
  above, with every lever pulled and every bar taken off as each is the
  nearest thing left to do; secret rooms are not counted. The fifth floor is
  a boss's; the seventh, ninth and twelfth are sub-bosses'.

  | Floor | Without | With | Shorter by | Barred doors | Gates on ways round | Vaults | Traps |
  |---|---|---|---|---|---|---|---|
  | 1 | 620 | 508 | 18.0% | 1.12 | 0.63 | 0.57 | 2.00 |
  | 3 | 628 | 524 | 16.6% | 1.06 | 0.81 | 0.68 | 3.92 |
  | 5 | 556 | 488 | 12.2% | 0.74 | 0.53 | 1.04 | 4.48 |
  | 7 | 628 | 527 | 16.1% | 0.97 | 0.71 | 1.16 | 5.84 |
  | 9 | 604 | 514 | 15.0% | 0.87 | 0.62 | 1.19 | 5.71 |
  | 12 | 608 | 522 | 14.1% | 0.96 | 0.64 | 1.11 | 6.77 |

  It is not shorter every time: on 9 of the 200 first floors, and on 30 of
  the 200 twelfth, that walk came out longer, by 138 steps at the very worst
  of all of these. `cargo test -p dungeon what_the_ways_round_save --
  --ignored --nocapture` prints the table.
- Each floor has an entrance and stairs down. Depth raises difficulty and loot
  quality.

### 4.1a Run structure
- Floors come in **layers of five**.
- Floors 2 and 4 of a layer each hold a guaranteed **sub-boss** somewhere on
  the floor. It starts alone: no other enemy starts in its room, nor within
  8 tiles of it in a straight line in any room about, which is as far off as
  a skeleton notices the player. That goes for the rest of a pack and for an
  elite sealed in a secret room too. A chest may stand in its room.
- Floor 5 of a layer is a **boss** floor. Killing the boss opens the way down
  to the next layer and its five floors. The boss keeps to its arena, the
  room it was made in, and lets go of a player who leaves it (section 4.4).
- Killing a layer's boss opens a **portal to [Town]** (section 4.1b). It
  tears open in the boss's arena, as near the middle as leaves the stairs,
  the urns and the fallen boss clear, takes 1.2 seconds to open, and shows
  on the map. The stairs open too: the portal is a choice, and going down
  the stairs passes [Town] by. A portal in [Town] takes the player back into
  the dungeon. **(proposed)** It leads to the first floor of the next layer.
- A **waystone** (section 4.1c) opens a portal to [Town] from any floor
  that no boss holds, and the town's portal then leads back to that floor
  as it was left.
- Layers are **endless**: there is no final layer. Each one is harder than the
  last.
- **Permadeath**: death ends the run for good. The character, gear and levels
  are lost. It is on unless it is turned off when the character is made
  (section 4.6), and is theirs from then on.
- **Without permadeath** a character who dies has only fallen. They wake
  in [Town] with health, mana and stamina full and everything they
  carried, worn or in the pack, and all of their coin is gone: none of it
  passes on to anyone. The town's portal leads back to the floor they fell
  on, to somewhere safe near where they fell.
  - **(proposed)** The floor is kept as a visit by waystone keeps one
    (section 4.1c), with the fight on it over: every enemy still up has
    forgotten them and waits where it stood, as hurt as it was; the
    floor's boss is back where it waits and whole, as when a player
    leaves its room; nothing is left in the air or burning; and every
    trap is armed again. What was slain stays slain, and what lay about
    still lies there.
  - **(proposed)** Somewhere safe is a tile of open ground they had seen,
    the nearest on foot over ground they had seen to where they fell, that
    no enemy still up is within 5 tiles of, and that none within 2 tiles
    more than it notices from has in sight; never in the room of a boss
    that still stands, nor on top of a chest, a prop or a trap's plate.
    With no such place among what they had seen, it is the one furthest
    from them all.
    They come back facing the way that leads to where they fell, out of a
    portal at their back that shuts behind them as a waystone's does
    (there is none where a boss's portal stands, or where there is no
    room for one).
  - **(proposed)** The town they wake in is as on a visit by waystone:
    the merchant's goods are that visit's own, and the portal prompts
    "Portal back to floor N". They are told "You wake in town, your coin
    gone", and the coin lost shows under the minimap as coin spent does.
- **Carry-over**: 5% of the currency held at death passes to the next run
  (rounded down). Nothing else does. The death screen says how much. It is
  put by at the moment of death and waits, with whatever other deaths add
  to it, for the next new character, who starts in [Town] with all of it;
  the class screen says how much is waiting. A saved character carried on
  gets none of it, and the daily dungeon (section 4.7) neither takes any nor
  passes any on.

### 4.1b [Town]
"[Town]" is a placeholder name; the game shows it as "Town". It is the safe
hub between layers: no enemies, no combat, nothing to smash or to find.

- **The place** is a market square under the open night sky, inside the
  town's wall, laid out by hand and the same on every run. The wall and
  its great gate, shut, run along the north side, and the portal stands
  before the gate. Houses front the other three sides, some with a lit
  window. A well stands in the middle with two benches and two braziers
  by it, four lanterns hang on posts, the merchant keeps a stall on the
  west side and the trainer a practice post on the east, the jeweller sits
  behind a showcase in the north-east corner, and a lane runs
  off south to a dead end where a cart stands. Nothing of the dungeon is
  in it: no ceiling, no wall torches, no litter. It is lit by the moon,
  cool and dim (section 4.8), and by its fires; distance fades into the
  sky's horizon at 48 tiles, not into murk at 14. Over the houses the
  rest of the town is seen dark against the sky, roofs, a steeple and
  trees, and over the wall the country's trees and a far tower; none of
  it can be reached and none of it is on the map. All of the square is on
  the map from the start, with its people and its portal marked.
- **Arriving**: by portal, after completing a layer, or part way through
  one by a waystone (section 4.1c). The player arrives in
  front of the portal, facing the square, out of its reach. **(proposed)**
  Arriving rests them: health, mana and stamina are full again.
- **Dealing with the townsfolk**: the use key, facing one of them from
  within 1.75 tiles (across the merchant's stall or the jeweller's
  showcase), puts up their screen.
  While it is up nothing else moves and the mouse is free; Escape or the
  inventory key takes it down. The townsfolk and what stands on the square
  are solid.
- **Training**: the player trains their class skills and upgrades here, at a
  trainer, for currency. A skill or perk can be trained once the character
  has reached the level that makes it trainable (section 4.6).
- **Trading**: the player buys and sells consumables, weapons and armour.
  The merchant lays out fresh goods on each visit, made for the layer ahead
  (section 4.5): the deeper it is, the more there is of them and the rarer
  they are. What the player sells can be bought back until they leave.
- **(proposed)** **The jeweller** deals in jewellery and nothing else:
  buys the valuables found in the dungeon for four times what the merchant
  gives, and rings, amulets and trinkets for twice, and sells jewellery
  finer than anything on the merchant's stall (section 4.5). The prompt
  is "Sell jewellery".
- **(proposed)** **The black market.** To a Rogue with Thief (section 4.6)
  the merchant and the jeweller say one short, unfriendly thing each and
  trade nothing. A trader in an ash-grey cloak and hood stands at the dead
  end of the south lane instead, behind the cart, out of the square's
  light and out of its sight, and deals with a Thief alone: for anyone
  else nobody is there. The prompt is "Black market". What the trader asks,
  pays and lays out is in section 4.5. The trainer teaches a Thief as
  anybody. A save keeps the trader's goods, and which are unidentified.
- **Leaving**: a portal in [Town] returns the player to the dungeon. Its
  prompt says which layer it leads to, or on a visit by waystone which
  floor it leads back to.
- **A run starts in [Town]**, so the currency carried over from the last run
  can be spent before the first descent. So does the run after a death.
- The run is saved on arriving in [Town] (section 4.7).
- **(proposed)** [Town] is one small hand-laid-out area, not generated. This
  is the single exception to "no hand-built levels".
- On the command line, `--town` starts there (with `--depth`, its portal
  leads to that floor) and `--depth` alone starts on a floor of the
  dungeon. `--coins` fills the purse. `--valuables` starts with a valuable
  of every kind in the pack, every rarity among them, and `--jeweller`
  with `--screenshot` pictures the jeweller's screen.

### 4.1c The waystone
A **waystone** is a way to [Town] and back in the middle of a layer. It is a
consumable (section 4.5), found in the dungeon or bought of the merchant.

- **Finding one**: waystones drop from enemies and sit in chests, in the
  place of a piece of gear, so the potions' odds are as they were. Of a
  hundred items an ordinary enemy drops 1.5 are waystones (thinned with
  depth as its gear is), an elite's 3, a sub-boss's or a boss's 4, a
  chest's 2 and a secret chest's 6; a barrel, crate or urn never holds
  one. That comes to about one waystone every two or three floors over the
  first layer and about one every other floor deep down.
- **Buying one**: the merchant lays out one to three on every visit
  (section 4.5). One is worth 60 coin on the
  first floor, twice a sight elixir, so the merchant asks 60 for it there
  and pays 7. The jeweller sells none and neither does the black market,
  so a Thief, whom the merchant will not serve, only finds them.
- **The stone**: a small rough standing stone on a slab, of the grey of
  the portal's ring, with the rune for a journey cut in its face and lit
  in the portal's cold sea-green. It goes on the belt like a potion.

- **Setting it down**: from the belt, with its key or from the inventory
  screen, on a floor of the dungeon. The stone is used up and a portal
  tears open 1.2 tiles ahead of the player, facing them, on open ground in
  plain sight and off any trap's plate; if there is no room ahead it opens
  to one side, and behind only when there is nowhere else. Where it can it
  takes a spot with room
  to walk round it, so it does not stop up a passage it need not. It opens
  as a boss's does, over 1.2 seconds, is solid, hums, shows on the map,
  and prompts "Portal to town". Set down from the inventory screen, the
  screen closes.
- **Where it will not work**, and the stone is kept: in [Town]; where a
  portal already stands (its own, or a fallen boss's); on a boss floor
  while the boss stands, since what seals the way down seals every way
  out; and where nothing within reach is clear of the walls, the stairs
  and whatever else stands there. The player is told which.
- **The visit**: through the portal is [Town], as after a layer. The
  player is rested, and trades and trains as on any visit. The merchant's
  goods are that visit's own: of the same sorts and the same make as the
  ones laid out before the layer, but not the same goods, so what was
  bought then is not there to buy again. The same floor always gives the
  same visit's goods. The run stays at the floor it was on.
- **Coming back**: the town's portal prompts "Portal back to floor N" and
  leads to the floor the stone was set down on, **exactly as it was left**,
  the player where they stepped from and facing as they faced. Nothing
  moved while they were away and nobody followed: every enemy is where it
  stood, living, dying or in the middle of a blow, with the health it had
  and after the player if it was; every chest, prop, door, lever and trap
  is as it was; what lay on the ground lies there; the map is as it was
  drawn. The floor waits as long as the visit lasts.
- **The portal shuts** behind whoever comes back by it, over 1.2 seconds,
  and is gone, stones and all. One stone is one visit. Taking the stairs
  with the portal still open leaves it behind, and the stone is spent.
- **Saved** like anything else (section 4.7). A game saved beside the open
  portal finds it open. A game saved in [Town] on a visit keeps the floor
  it goes back to, as a save keeps any floor, and carried on comes back to
  it the same way: what is over in a moment (a blow half made, a body
  still falling) is not kept. If that floor no longer comes out as it did,
  the player comes back to its entrance and is told so.
- On the command line, `--waystone` starts with one on the belt, and with
  `--screenshot` sets one down first so its portal stands open ahead.

### 4.1d Strata **(proposed)**
Each layer of five floors is cut from one **stratum**, and the strata lie
one under another in this order, then round again from the first for as
long as the player goes down:

| Layers | Stratum | Stone | Air and fire | What its rooms were |
|---|---|---|---|---|
| 1, 5, 9... | The Cellars | Rough brown masonry, flagstones, timber beams overhead | Warm brown murk, amber torches | Stores and quarters most, then ruins, then crypts |
| 2, 6, 10... | The Crypt | Pale dressed blocks under a carved band, dark paving inlaid with pale bands | Near neutral, the palest fire | Nearly half crypts |
| 3, 7, 11... | The Caves | Living rock, gravel and trodden earth | A green cast, the dark two tiles nearer | Ruins most, then stores |
| 4, 8, 12... | The Burning Deep | Black stone split by heat, dull red in the cracks of its floor | A faint red glow in everything, redder torches | Ruins most, then crypts and stores |

- The stratum changes how a layer looks, what its rooms were (and so what
  stands in them, section 4.1c), what litter gathers (the Crypt has two
  and a half times the bones, the Caves three times the rubble, the
  Burning Deep hardly a web) and which enemies are common there (section
  4.4). It does not change how a floor is laid out or how hard it is.
- **Rooms differ from their passages**, so one floor is not all one
  stone. A crypt is dressed stone wherever it lies; somebody's quarters
  have a boarded floor; a ruin has lost its paving to bare earth. From the
  third floor of a layer its ruins have broken through and are the stone
  of the stratum below.
- An ordinary floor's banner names its stratum. A sub-boss or boss floor
  keeps its warning instead.
- Each stratum has a sub-boss and a boss of its own (section 4.4).

### 4.1c Furnishings
The dungeon is not bare. Every floor is furnished from its seed, the same
way each time, with things to smash and with the litter of a place nobody
keeps.

- **Each room has a character.** A store has barrels and crates huddled
  along its walls; somebody's quarters a table with a chair or two and
  bookshelves; a crypt rows of urns and old bones; a ruin little but rubble
  and dust. A secret room holds a few things nobody has touched in an age;
  the boss's arena keeps its middle clear, with urns along the walls.
- **Props** are the barrel, the crate, the urn, the table, the chair and
  the bookshelf, and the two troves, the coffer and the reliquary. Each is
  solid until it is smashed: the player and the enemies walk round it, and
  enemies find their way round rather than through.
- **Smashing.** A prop inside a swing's reach and arc, and in plain sight,
  is struck along with any enemies there. A barrel, a crate, an urn, a
  chair or a reliquary breaks at one blow; a table, a bookshelf or a
  coffer, banded with iron, takes two, and a finisher or a heavy counts
  as two. The player's arrows and bolts smash
  the prop they meet and stop there, and a staff bolt's blast strikes
  every prop in it. Enemies do not break props, and their shots fly over
  them. What is left is a heap of boards or shards that is in nobody's
  way. A swing that lands only on props still counts as a hit.
- **What they hold.** A barrel, a crate or an urn may hold something
  (section 4.5): most hold nothing. Furniture holds nothing. A floor has
  about fifty of the three.
- **(proposed)** **Troves.** A **coffer** is an iron-bound strongbox
  somebody hid and never came back for; a **reliquary** a gilt casket on
  a plinth, laid up among the dead. Neither is ever empty, and most of
  what they hold is valuables (section 4.5). Each stands against a wall
  with its back to it, three times in four in a corner where the room has
  one. What a room was says which it may hold and how likely: a store a
  coffer 6 times in 100, somebody's quarters 8, a ruin 3 and a secret
  room 15; a crypt a reliquary 8.5 times in 100 and the boss's arena 40.
  A floor's twenty-seven or so rooms come to about two troves between
  them, three coffers to every reliquary. They are stood after everything
  else and from random streams of their own, so the rest of a floor is
  furnished as it would be without them.
- **An altar** (section 4.1f) is no prop, and has rules of its own.
- **Litter** changes nothing in play: cobwebs across the top corners of
  rooms and corridors and under the ceiling, drifts of dust at the foot of
  walls, heaps of rubble and of old bones on the floor.
- **Where things may go.** Props stand only in rooms: never in a corridor,
  on the entrance or the stairs, where an enemy or a chest starts, beside
  a chest, right in front of a doorway open or shut, where a lever is
  pulled from, or on a trap's plate, and never where one would cut
  any walkable tile off from the rest. Nothing hangs or leans where a
  torch, a lever or a trap's slit is, and no litter lies on a plate.
  Nothing stands in front of a secret door either, on either side of it, so
  that the way is clear once it is found; a stretch of wall with nothing
  before it is too common to say where one is. Torches hang as if a secret
  door were plain wall.

### 4.1e Gates, levers, barred doors and traps
Where a floor has them is in section 4.1. This is how the player meets them.

- **A shut door** fills its doorway and blocks as a wall does, body, eye and
  shot, until its leaf has swung right open. From then on it is an open door
  like any other, for good: none shuts again. Only the player opens one; no
  enemy or ally does.
- **A gate** is opened by its lever and by nothing else. The use key on one,
  from either side, says "A lever somewhere opens this gate".
- **A lever** is pulled with the use key by a player who faces it on its
  wall, which prompts "Pull the lever". It opens its own gate, wherever on
  the floor that is, and no other. Once pulled it stays down and does
  nothing more.
- **A barred door** opens from the side its bar is on and from no other. On
  that side the use key prompts "Unbar the door". On the far side there is
  no prompt, and the use key says "Barred from the other side".
- **(proposed)** **The numbers.** The use key reaches a lever, a gate or a
  bar 1.3 tiles from the middle of the player, as it does any wall. A lever
  has to be within 50 degrees of straight ahead, and the player turned
  within 60 of square to its wall. Its arm takes 0.4 s to come down, and
  only then does the gate stir; a leaf, a gate's or a barred door's, takes
  0.8 s to swing. So a gate is open 1.2 s after its lever is pulled, and a
  barred door 0.8 s after its bar is off.
- **(proposed)** **A gate is told of wherever it is.** As it stirs the
  player is told "A gate grinds open", hears it from the way it lies
  (section 4.8), and has it and the tile either side of it on the map.
- **What the use key does first**: a thing on the floor, a chest, an altar not
  yet spent, a portal, one of the townsfolk and the stairs, each if it is in
  reach; then a lever or a bar; then a torch burning on the wall ahead
  (section 4.3a); and only then a search of that wall for a secret door.
- **A trap** is a pressure plate in the floor and what comes of stepping on
  it: darts out of a slit in a wall that looks along the floor over the
  plate, spikes up through the plate itself, fire out of a nozzle where the
  slit would be, or gas. None of it is ever hidden: a careful eye finds it.
  The plate springs under the middle of a body, whoever's it is, the
  player's, an ally's or a living enemy's, and what comes is nobody's: it
  hurts whoever is in its way. Only a Gnome (section 4.6) is too light for
  a plate. All four kinds have the same plate and the same rules for it.
- **(proposed)** **Which kind** a trap is comes of the run's seed, its floor
  and its place, and is the same each time the floor is made. How likely
  each is goes by the stratum:

  | Stratum | Darts | Spikes | Flame jet | Gas vent |
  |---|---|---|---|---|
  | The Cellars | 50 | 38 | 6 | 6 |
  | The Crypt | 40 | 40 | 0 | 20 |
  | The Caves | 15 | 45 | 0 | 40 |
  | The Burning Deep | 8 | 10 | 60 | 40 |

  The first floor has darts and spikes alone. A flame jet is only ever one
  whose nozzle is 4 tiles or less from its plate; for a trap laid longer
  than that the others share its part. Over 60 runs that makes 38 traps in
  100 of the Burning Deep's flame jets and 43 gas vents.
- **(proposed)** **The plate** is a slab 0.56 of a tile across. In a room it
  lies in the middle of its tile. In a passage it lies hard against one wall
  and leaves a lane along the other, 0.16 of a tile wide for the middle of
  the player, so it can be walked past without a dodge. Stepped on, it
  clicks and sinks, and 0.35 s after the click (0.33 for spikes) the trap
  goes off. It comes up armed once it has been clear for 4 s: stood on, it
  stays down and does nothing more. One with a body on it already as the
  floor begins lies pressed, and does nothing.
- **(proposed)** **Darts** come three to a step, 0.12 s apart.
- **(proposed)** **A dart** flies level at chest height, 11 tiles a second
  as an enemy's arrow does, along the line over the slab, and is gone after
  20 tiles. It flies over props and stops at a wall, a shut door, a chest or
  an altar.
  - It deals two thirds of what a plain skeleton archer's arrow does on the
    same floor: 11.9 on the first floor, and 55% of that more for every
    floor down, so 38 on the fifth. All three are about a third of a new
    character's health, before armour.
  - It reaches the player as an arrow does (section 4.3): armour turns its
    share, it can be dodged through, and a guard turned towards the slit
    blocks it or, just raised, parries it.
  - Against an enemy's footing it has an impact of 8, and it shoves by a
    tenth of a tile: the third to strike a skeleton leaves it reeling.
- **(proposed)** **Spikes** come up through the slab, all at once, and hurt
  everyone whose body is over any of it, once. They stand 0.7 s and go
  down. A player at a run is off the slab in time, and one who walks is not.
  They catch a skeleton at its run, and a rat, a ghoul or a spider at its
  own may be past them.
  - They deal four darts' worth: 47.6 on the first floor, about what a
    Brute's blow does, and as much more with depth as a dart.
  - They come from underfoot, so no guard or shield meets them. Armour turns
    its share, and a dodge slips them.
  - They have an impact of 90: a skeleton reels, and so does a Brute that
    was sure of its footing. Leading one over them is worth the trouble.
  - Under an enemy at a charge they come up 0.08 s after the click, or it
    would be long past them, as it may be past fire or gas; its charge ends
    there. A charge is the one way to have a Brute cross a plate it can walk
    round (section 4.4).
- **(proposed)** **A flame jet** throws fire from its nozzle along the line
  over the slab to one tile past it, for 1.2 s. A wall, a shut door, a chest
  or an altar stops it.
  - Everyone in the strip, 0.4 of a tile wide, burns every 0.2 s for half a
    dart's worth: 6 on the first floor, and three darts' worth for whoever
    stays in all of it.
  - It is fire and no blow, as a burning floor is (section 4.4): no guard
    meets it, armour turns its share, a dodge slips it, and it does nothing
    to an enemy that no fire harms.
- **(proposed)** **A gas vent** lets a cloud out of the plate that hangs 1.5
  tiles round it for 6 s, wherever there is a clear line from the vent.
  - Whoever is in it is given a dose of poison at once and another every half
    second, each worth a fifth of a dart a second: 2.4 on the first floor. It
    is the Rogue's poison (section 4.3) in all it does, and takes on the
    undead as on anyone: a dose lasts 3 s, each more adds one second up to
    7, and it grows to five doses, a whole dart a second. It goes on
    working in whoever has left the cloud. This is the one thing that
    poisons the player or their allies; no armour turns it, and only a
    dodge as a dose falls slips that dose.
  - If fire reaches the cloud it goes up, all at once, and is gone: everyone
    in it takes four darts' worth, 47.6 on the first floor, with an impact
    of 60. That is a blast like a bolt's: it can be dodged, blocked or
    parried. What sets it off is a burning floor, which an imp's or a slag
    golem's fire leaves, a cinder drake's breath, and a flame jet; but the
    plates lie too far apart (section 4.1) for one trap's jet to reach
    another's gas. A bolt does not, which is no fire.
  - A torch sets it off too, one burning on a wall the gas hangs by or in
    the player's hand, once the gas has been out for 0.8 s: time to get
    clear. One put out does not (section 4.3a), nor does a lantern, which is
    shut.
- **(proposed)** **A trap the player knows of** is marked on the map: one
  they have sprung, or that went off under somebody else within 9 tiles of
  them and in plain sight. One seen lying armed is not marked; that is for
  the player to remember.
- What enemies and allies make of a plate is in section 4.4, what a save
  keeps in 4.7, and how it all looks and sounds in 4.8.
- On the command line, `--open-doors` starts with every gate and barred door
  open, as `--reveal` does with every secret door found. `--spring`, with
  `--screenshot`, springs the trap nearest the player, laying one before them
  on a floor that has none; with `--wait 0.45` its first dart is in the air.
  `--trap <darts|spikes|flame|gas>` with it says what that trap is.
  `--map` prints a gate still shut as `G`, a barred door as `=`, the tile a
  lever is pulled from as `L`, a plate as `^` and a slit as `*`; a bookshelf,
  which was `=`, is `H`.

### 4.1f Altars and bargains
An **altar** offers whoever comes to it one **bargain**: a gift at a price,
both told in full before anything is struck. Walking away costs nothing.

- **Where they stand.** From the second floor down 45 floors in 100 have an
  altar, never more than one, and a boss's floor has none. It has its back
  to a bare stretch of wall and open floor before it, in a room anyone can
  walk into: never the one the player arrives in, that of the stairs or of
  a sub-boss, a vault or a secret room, and never between a trap's slit and
  its plate. It is stood last of all and from a random stream of its own, so
  the rest of a floor is furnished as it would be without it, but that no
  litter lies or hangs where it stands.
- **The altar** is old stone, waist high, with a low fire burning in a bowl
  on its top (art direction 2.6). It is no prop: nothing breaks it. It is
  solid, burning or spent. The player and the enemies walk round it, and it
  stops every shot as a chest does, the player's, an enemy's or a trap's.
- **Using one.** The use key, within its reach, prompts "Altar" and puts up
  a card: the bargain's name, its gift, its price and how long it lasts,
  over two plates. E, Enter or a click on "Strike it" strikes it, and Escape
  or a click on "Walk away" does not. The dungeon stands still while the
  card is up. It cannot be struck in its first 0.3 s, so that a second press
  of the key that opened it is no answer.
- **When it refuses.** With enemies about there is no card, by the rule that
  refuses a rest (section 4.2a): "You cannot bargain with enemies about". A
  bargain that cannot be paid is shown all the same, says why ("Not now")
  and cannot be struck: an Exchange with nothing in the main hand, or with
  a legendary weapon there, a relic among them; and a Purse with too little
  in it, which is under 60 coin by the first floor's measure and 20% of that
  more for every floor down.
- **Once struck** the price is taken, the gift is given and the game is
  saved, all at once, so quitting takes none of it back. A thing given lies
  on the floor before the altar. The fire goes out for good, and from then
  on the prompt is only "The altar is spent".
- **The eight**, each as likely as any other the altar could offer:

  | Bargain | Gift | Price | Lasts |
  |---|---|---|---|
  | Flesh | 10% more damage, by melee, shot or spell | 15% of maximum health | The run |
  | Breath | Skills are ready 10% sooner | 20 of maximum stamina | The run |
  | Relic | A relic (section 4.5), named on the card with its rule and its catch | 20% of maximum health | The run |
  | Mark | Twice the coin found | 20% more damage taken, of what the guard and the armour let through | The floor |
  | Lure | Twice the luck with what is found | Enemies notice the player from 50% further | The floor |
  | Exchange | The same kind of weapon, one rarity better, made for this floor or for the old one's if that is deeper | The weapon in the main hand, and whatever coats it | Done at once |
  | Purse | An epic piece of gear, never one the trait refuses | All the coin carried | Done at once |
  | Bell | The whole floor on the map, and its secret rooms found | Everything on the floor comes | Done at once |

- **What lasts the floor** ends as the floor is done with, down its stairs
  or through its boss's portal. A visit to [Town] by waystone does not end
  it. What lasts the run holds to its end.
- **They multiply** with whatever else moves the same number, outside the
  caps on modifiers. Lure's luck stops with depth's and Barter's at three
  times (section 4.6).
- **What an altar never offers**: a bargain that is still in force; a Relic
  before the third floor, or a second in the same run; a Mark or a Purse to one
  who finds no coin (Master's Disciple, Barter); an Exchange to one who may
  take up no weapon (Ironfist). It goes by the class, the trait, the
  Apprentice's weapon and what has been struck, and never by what is
  trained, worn or carried, so an altar left alone offers the same at every
  visit.
- **The bell** finds each secret room as a sight elixir does, experience and
  coin with it, and those sealed inside come too. Left where they are: a
  Mimic still passing for a chest, whoever is lost in a smoke bomb's smoke,
  and whoever is shut in with neither a way to the player nor sight of them.
- What is in force shows on the HUD and the character screen, and an altar
  on the map once its tile has been seen (section 4.8). A save keeps both
  (section 4.7).
- On the command line, `--altar` stands an altar before the player on a
  floor that has none, and `--bargain <name>`, with `--screenshot`, pictures
  the card of one that offers that bargain. `--map` prints an altar as `A`.

### 4.2 Player
- First-person camera, mouse look, keyboard movement, collision against the
  floor grid. The eyes are at a man's eye level, 0.82 of a tile up: a
  skeleton or a townsman is met nearly eye to eye, a ghoul is looked down
  on, and the sub-bosses and bosses loom (all but the
  broodmother, who is all length). Arrows and spells fly at chest
  height, 0.62 up, for the player and the enemies alike.
  - A race (section 4.6) has eyes of its own: a Gnome's are at 0.62, a
    Goblin's at 0.66, an Elf's at 0.86 and an Orc's at 0.88, as high as
    clears a lintel, and a Human's and a Skeleton's at 0.82. Only the view
    differs, with the hand and the light in it: every race takes up the
    same room, and strikes and is struck as any other.
- Health, and the stats that gear and levels modify.
- **(proposed)** **Armour** is the sum of the armour on everything worn
  (section 4.5). It turns aside a share of each blow that lands or is
  blocked, more of a light blow than of a heavy one (section 4.3).
- **Health comes back by itself**, slowly: 0.2 a second at Vitality 10,
  3% more or less for each point of Vitality either way (section 4.6), so
  a Barbarian sets out mending about 0.22 a second, a Ranger 0.2 and a
  Mage 0.17. It comes back only while the player lives, stops at death,
  and never takes health past full. Filling the bar this way takes ten
  minutes and more: it is for the walk between fights, and does not
  replace potions, which are what mends wounds in a fight. Both are worth
  half to a Skeleton (section 4.6), and to whoever wears the Crown of the
  Unburied (section 4.5). **(proposed)**
  Vigil worn (section 4.5) makes it come back faster while nothing has
  noticed the player.
- **Pace**: the player walks at 1.6 tiles a second and sprints at 2.6, before
  Agility (section 4.6). A walk gets away from nothing that has seen the
  player: everything runs faster than that (section 4.4). A sprint gets
  clear of everything, a ghoul only just, for as long as the stamina
  lasts, and out of the path of a charge.
- **Stamina**, 80 at full, before Agility. It comes back at 19 a second,
  before Agility, once 0.6 s have passed since it was last spent, at half
  that rate while guarding, and not at all while a melee swing is under
  way: the 0.6 s are counted through the swing, but nothing comes back
  until the weapon is free again, so a slow weapon gets none back in the
  tail of its own swing. Agility gives one point of stamina and 1% of
  the rate for each point either side of 10 (section 4.6), so a Ranger
  sets out with 84 and a Barbarian or a Mage with 78.
  Sprinting costs 12 a second (it takes 10 to start; once going it runs to
  empty and then stops); a dodge 25; a heavy swing 28; a light melee swing
  6; the chain's finisher 12 (in place of the light's 6); a blocked blow
  1.35 times its damage, at least 9; an arrow 7, as the draw starts.
  Staves and wands cost none: they cost mana.
  Without the stamina a dodge or a heavy is refused and the stamina bar
  flashes. A light swing is never refused: on less than 6 it still swings
  and takes what is left, so swinging on empty keeps the bar from coming
  back and leaves nothing for a dodge, a heavy or a block. Nor is an
  arrow: on less than 7 it is still drawn and loosed and takes what is
  left, but a winded arm draws slowly: that draw takes twice as long, and
  the stamina bar flashes. A drawn bow is no rest: the 0.6 s wait starts
  again as the arrow is loosed. So a held bow empties a Ranger's 84 in a
  dozen arrows, keeps the bar empty and from then on looses at about two
  thirds of its pace, however quick the bow; the same bar pays for the
  shot and for the dodge or the sprint away, and sets how many arrows can
  be loosed in a rush before the archer has to stop and breathe.
- Controls: attack on the left mouse button or F, guard on the right mouse
  button or Q, dodge on Space, sprint on Shift, R to loose a trait that
  is loosed, Z and X for the class's two skills once they are trained
  (section 4.6), and T and B, held, for a short and a long rest (section
  4.2a). I opens the inventory, C the character screen and M the full
  map. Escape pauses (section 4.9); when one of those three is open it
  closes that first. F11 or
  Alt+Enter goes to fullscreen and back at any time (section 4.9).

### 4.2a Resting
The player may sit down and rest in the dungeon: a **short rest** once on
each floor, and a **long rest** once in each layer of five. A rest mends at
once, and leaves the character stronger for some minutes after.

| | Short rest | Long rest |
|---|---|---|
| To be had | Once on each floor | Once in each layer |
| Key, held for 0.8 s | T | B |
| Takes | 2.4 s | 4.0 s |
| Health and mana given back | Half of the maximum of each | All |
| Stamina given back | All | All |
| Leaves the character | **Rested** | **Well Rested** |
| Every attribute | 10% higher | 20% higher |
| For | 5 minutes | 10 minutes |

- **Taking one**: the key is held, so a brush against it spends nothing. The
  dungeon stands still for as long as the rest takes, while the eyes close
  and the view sinks. What it gives comes half way through, with the eyes
  shut, and the health and mana are shares of the maximum as the buff has
  it. The game is saved as the player gets up (section 4.7).
- **When there is no resting**, and the rest is kept: in [Town] ("There is
  no need to rest in town"); a second short rest on a floor or a second
  long one in a layer; and with enemies about ("You cannot rest with
  enemies about"), which is any on the floor that has noticed the player,
  however far off, or one that has not within 7 tiles in plain view. The
  player is told which as the key goes down, and again if it comes to be
  so while it is held. An altar (section 4.1f) refuses to bargain with
  enemies about by the same rule.
- **What is spent**: each rest is the floor's or the layer's, so one not
  taken is not carried down to the next. A floor come back to from a visit
  to [Town] by waystone (section 4.1c) is the same floor, and its short
  rest is not given again.
- **The buffs** raise the total of each attribute, points, gear and trait
  together (section 4.6), to the nearest whole point with a half counting
  up: 15 is 17 when Rested and 18 when Well Rested. An attribute at zero or
  below is left as it is. Everything an attribute governs goes with it,
  maximum health and mana among them, and comes back down as the buff wears
  off.
- **The two do not add up.** They run side by side and the stronger counts
  while it lasts; the weaker, if it still has time to run, counts after.
  The same rest taken again starts its buff again with its whole time.
- **Their time is play in the dungeon.** It stands still in [Town], during a
  rest, on the pause, inventory and character screens, under an altar's
  card, and for the dead. A buff
  carries down the stairs and through [Town]. The rest that arriving in
  [Town] gives (section 4.1b) leaves no buff.
- On the command line, `--rested short` or `--rested long` starts the
  character as if just up from that rest, the rest spent and its buff on.
  With `--screenshot`, `--resting short` or `--resting long` holds that
  rest's key down before the picture is taken, until the rest is half done
  or for the `--wait` seconds if they are given: `--wait 0.4` pictures the
  key half held.

### 4.3 Combat
- Real-time. The player attacks with their equipped weapon; enemies attack back.
- Damage, health, death for both sides.
- Three kinds of attack: **melee, ranged and magic**.
- **Melee is clicked, chained and charged.** A click (pressed and let go)
  swings once; holding the button does not repeat. A click during a swing
  (kept if made up to 0.3 s before it ends) or within 0.35 s after it
  chains to the next of three steps: two light swings, then a **finisher** (1.5 x damage, 2 x
  knockback, 1.8 x impact, 15 degrees wider either side, 1.25 x windup and
  recovery; 12 stamina, or it is a plain light at a light's 6 and the chain
  starts again). Each light swing costs 6 stamina as it starts.
  Holding the button for 0.35 s charges a **heavy**, loosed on release or
  at full charge 0.55 s later: 1.7 x damage rising to 2.2 x at full, 2.5 x
  knockback, 3 x impact, 1.35 x recovery; 28 stamina on release, or it
  comes out as the light it would have been (costing a light's 6) and the
  stamina bar flashes. A press let go before 0.35 s is a light, swung on the
  release. This works
  at any step of the chain: a press held where the next step would be
  charges a heavy instead (of the finisher too), and the chain waits while
  it is held, so let go early it is that next step. A press made during a
  swing and still held when the swing ends counts the time already held
  towards the 0.35 s, so held that long it starts charging the moment the
  weapon is free; the charge itself fills only from then. After a heavy the
  chain starts again.
- **(proposed)** **Every weapon moves as itself.** Each swung weapon has its
  own rest, guard, charge and heavy, and two ways of making each step of the
  chain, taken in turn so that no two swings running look alike. Only the
  picture differs: when a blow lands, its reach, its arc and what it does
  are the weapon's own whichever way it is made, and the weapon crosses the
  middle of the view as the blow lands.

  | Weapon | First step | Second step | Finisher | Heavy |
  |---|---|---|---|---|
  | Sword | A slanting cut; a level cut | A rising cut; a thrust | Straight down from overhead; a backhand that runs on a whole turn | The slanting cut, made big |
  | Dagger | Punched straight out; a flick of the wrist across | The fist turned over and driven in from the left; brought up from the hip | Turned point down in the fist and driven in from over the shoulder; in to the hilt and twisted | A long lunge behind the point |
  | Axe | Hacked down from the shoulder; swung in level | A backhand that hooks and hauls back; a backhand chop | Split straight down; slung in from the right, caught, and torn through | Felled in on a slant, sunk deep and wrenched out |
  | Mace | Hammered down; clubbed in from the right | Clubbed in from the left; swung up underarm | Dropped from overhead, bouncing twice; swung a whole circle and down | Down from overhead, thrown back up by the blow |
  | Greataxe | Reaped level; felled from the shoulder | Reaped back; hooked up from low on the left | Split straight down; cloven from over the left shoulder | A slanting sweep through the whole view |
  | Warhammer | Heaved up and dropped, bouncing; battered in from the right | Battered back; swung up from beside the foot | Crushed down and left lying; toppled over from the left | Driven down into the floor |
  | Quarterstaff | A level lash; a rap on the crown | The iron foot driven in; a lash back | Smashed down and spun home; wheeled right round | A great level sweep, then wheeled overhead |
  | Spear | A thrust at the chest; one up from the hip | A thrust from the left; one down over a guard | A long lunge; driven in low and heaved up | The whole length run in, held, and dragged free |

  An axe sticks a moment where it bites, a mace and a warhammer spring back
  off the blow, and a spear is never swung. A dagger is hardly drawn back
  at all and is home again when a sword would still be going round. What shoots has ways of its own
  too, also taken in turn, and all are on the mark as the shot leaves:
  - **Bow** (two): raised onto the mark from below, or brought down onto it
    from above. The arrow comes up onto the string as the draw begins, and
    the hand goes down for the next one after.
  - **Crossbow** (two): levelled at the shoulder, and it kicks. Then, in its
    long recovery, it is spanned, stood on its nose or hauled across the
    body, and a quarrel is laid in the groove, where it stays until it is
    shot. A repeater and a stonebow show no quarrel.
  - **Staff** (four): thrust, swept across, stamped, or flung up from low.
  - **Wand** (four): flicked, jabbed, looped, or flicked backhand.
- **Commitment.** The player moves at 70% during a melee swing's windup and
  the first half of its recovery, at 55% while drawing a bow or casting and
  all through its recovery, and at 50% while charging or guarding, and
  cannot sprint during any of them. Backing away while shooting, the
  player walks about 0.9 tiles a second before Agility, slower than any
  enemy. Let go of
  the button and full pace comes back as the shot in hand is recovered
  from: shoot, move, shoot.
- **Dodge.** A 0.28 s dash of 1.6 tiles the way the movement keys point
  (straight back if none), stopped by walls. Blows pass through the player
  for its first 0.2 s. It can start from rest, from a guard, while charging
  (the charge is dropped, as is a press held towards one) or during a
  swing's recovery (cut short), not during a windup, and not until 0.15 s
  after the last one ended.
- **Guard and parry** (melee weapons and bare hands). A blow from within 60
  degrees either side of where the player looks, on a raised guard, is
  **blocked**: 30% of its damage gets through (10% with a shield, 60% bare
  handed) and it costs stamina. If there is not the stamina, the guard
  **breaks**: the blow lands in full and the player can neither attack,
  guard nor dodge for 0.4 s. A blow within 0.18 s of the guard going up is
  **parried**: no damage, no stamina, and the attacker is left open. The
  guard cannot go up during a windup; attacking from it drops it and swings
  at once; raising it drops a charge.
- **(proposed)** **Armour.** A blow that reaches the player and is not
  dodged or parried first loses the share the armour worn turns aside:
  armour / (armour + 2.7 x the blow's damage), never more than 75%. The
  armour is the sum over everything equipped (section 4.5). It is measured
  against the blow, so the same armour turns more of a light blow than of
  a heavy one, and a boss's blow is still best dodged or parried. This
  holds for an enemy's melee blow, an arrow, a bolt and the edge of a
  bolt's blast, each measured at its own size, so the blast's 60% loses a
  larger share than the whole bolt would have. A blow that lands loses that
  share. A blocked blow loses it first, and the guard's share of what is
  left gets through (30%, 10% with a shield, 60% bare-handed); the stamina
  a block costs is the whole blow's, armour or no. Thorns returns its share
  of the whole blow, not of what was felt. On the first floor:

  | Armour worn | Ghoul (16) | Skeleton, bare-handed (21) | Sub-boss (44) | Boss (56) |
  |---|---|---|---|---|
  | A starting chest piece (8) | 16%, 13.5 felt | 12%, 18.4 felt | 6%, 41.2 felt | 5%, 53.2 felt |
  | A full common kit (27) | 38%, 9.8 felt | 32%, 14.2 felt | 19%, 35.9 felt | 15%, 47.5 felt |
  | A full rare kit with a shield and a cloak (49) | 53%, 7.5 felt | 46%, 11.3 felt | 29%, 31.2 felt | 24%, 42.3 felt |

  Armour on gear grows as enemy damage does, by 55% of the first floor's
  for every floor down, so a kit that keeps pace with the floors turns
  about the same share all the way down. A character who puts on the best
  armour found turns about an eighth of a bare-handed skeleton's blow on
  the first floor, about a third (27% to 39%) by the first layer's boss,
  and about two fifths through the second layer; of a boss's blow it never
  turns as much as a quarter.
- **What a relic bends** (section 4.5, where the numbers are). Hollow Hand
  raises no guard and parries with a dodge; Mirrorwall blocks dearer and
  sends shots back; Winterhem dodges dearer and leaves cold behind;
  Gravewalkers never sprint; Red Tithe casts on an empty pool, for health;
  Open Vein's bleeding does not stop. And a Mark struck at an altar (section
  4.1f) adds to whatever the guard and the armour have let through.
- Bows, crossbows, staves and wands keep shooting while the button is
  held. They have no chain, no heavy and no guard; they dodge like anyone,
  and sprint between shots. A shot flies 11 tiles from a bow, 15 from a
  crossbow, 9 from a staff and 8 from a wand, at 16, 24, 9 and 12 tiles a
  second, from just ahead of the player: the bow a little further than an
  enemy archer's 8, and the edge of a room about the edge of the fight. A
  crossbow's bolt costs the stamina an arrow does; it is quick to loose
  (0.32 s) and slow to span again (0.95 s).
- **(proposed)** **What lasts on an enemy.** An enemy can be left with
  something that wears it down after the blow: so far only the Rogue's
  poison, from their passive (section 4.6). Each hit with a dagger or a
  sword gives a dose. The first lasts 3 s and each one after adds 1 s to
  what is left, up to 7; the poison grows a dose stronger with each, up to
  five, and then only keeps going. It takes its toll every half second. A
  dose is 4% of what the weapon deals a second before attributes, times
  spell power, so Wisdom and Strong Brew make it stronger and Strength
  does not; five doses are a fifth of the weapon's damage a second. Poison
  is no blow: it does not shove, stagger or wake anyone, no trait or
  enchant of a blow's adds to it, and it bites elites and bosses alike.
  What it kills the player has killed, for experience, coin and loot. What
  is poisoned is tinted green, more the stronger it is, and fades as it
  runs out; a drip is heard as a dose goes in and, quieter, as it bites.
  Poison is over in a moment and is not saved.
- **(proposed)** **Mana.** A cast costs 6.2 mana with a staff and 2.8
  with a wand; an empty pool fizzles. Mana comes back at 3 a second, before
  perks (Wellspring, section 4.6). A Mage's full pool on the first floor
  fells about five skeletons with a staff and about seven with a wand, by
  direct hits alone.
- **(proposed)** **Enchants in the fight** (section 4.5) work on top of all
  of this. The damage shares a blow's enchants give (Cruel, Ambush,
  Giant-slayer, Steady, Berserk, Riposte, Defiant) add together, then the stagger
  bonus and the Big Game Hunter trait multiply as they do without them;
  only an arrow's or a bolt's Steady is taken apart, as it is loosed.
  Magic on hit is added to a direct hit whatever its stroke, and
  Leeching gives back a share of what a blow takes. A parry with Riposte
  worn makes the next swing that reaches an enemy within 2 s hit harder;
  Flurry's count of hits in a row quickens swings, shots and casts; a blow
  that passes through a dodge with Slipstream worn gives back stamina, once
  a dodge, and with Feint worn costs whoever swung it some footing; a blow
  blocked with Resolve worn shortens the waits of the skills; one who dies
  poisoned, bleeding or marked with Contagion worn hands some of it on; Thorns hurts an enemy whose melee blow lands or is blocked, never
  one parried or dodged, nor an arrow or a bolt. With hardened hands, bare
  hands hit harder and a bare-handed guard lets 30% of a blocked blow
  through, not 60%. A kill by the chain's finisher or a heavy with Plunder
  worn pays more coin. A direct hit on the already staggered with Rending
  worn makes them bleed, and with Brittle worn the chilled lose more
  footing. With Rimed worn, whoever lands a melee blow or has one blocked
  is chilled. A skill used with Practised worn puts an Edge on the next
  blow, a potion drunk with Bracing worn puts up a Ward, and with Defiant
  worn blows hit harder behind any Ward. With Pack worn, the raised and a
  deckhand hit the staggered harder.
  **(proposed)** The skills (section 4.6) count as the blows they are
  made of. A Whirl is a heavy swing: Plunder pays on its kill, Riposte
  answers through it and is spent, and Steady and Leeching count it as a
  swing; it is one hit to Flurry however many it reaches, and a miss if it
  reaches nothing. A Volley's arrows are arrows like any other. A Piercing
  Shot is a shot each time it strikes, so Flurry counts each enemy it goes
  through, and spent on a wall after striking someone it is no miss. A
  Nova is a blast, as the edge of a bolt's is: magic on hit is not
  added, Leeching gives its smaller share, and it is one hit to Flurry if
  it catches anyone and no miss if it catches no one. A Palm Strike is a
  heavy swing, and its slam none of the enchants'; the force Iron Body held
  is added to a blow after their shares. A Master Stroke is the heavy, the
  arrow or the bolt it is. A Death Mark is no blow at all, and its 20%
  multiplies whatever lands on the marked; an Unbind's bursts are blasts as
  a Nova's is, all of them together one hit to Flurry. A Lunge is a light
  swing. En Garde's turning of a blow is a parry, which Riposte counts,
  and its answer a finisher, which spends it. A Coup de Grace's stab is a
  finisher, and the poison it takes is no blow. Big Game Hunter's 25%
  multiplies all of them as it does any blow.

### 4.3a Stealth and light
- **Light gives the player away.** How much of it is on them sets how far off
  an enemy that has not noticed them sees them from: the whole of its
  distance (section 4.4) in full light, **(proposed)** two fifths of it in the
  dark, and in step between. A skeleton that sees 8 tiles sees 3.2.
- **What counts as light.** A wall torch, a floor on fire and the fire of an
  altar not yet spent, each in plain sight of the player. **(proposed)** A
  torch lights them fully out to 3 tiles and not at all at 5.9; a fire fades
  out over the 4 tiles past its edge. Several add up. A torch in the hand or
  a lantern at the belt lights whoever carries it fully, wherever they are:
  it shows the way, and shows them.
- **A wall torch can be put out** with the use key by a player who faces it,
  which prompts "Put out the torch". It stays out for as long as the floor
  lasts. None can be lit again.
- **L puts out the light the player carries**, and lights it again. The torch
  or the lantern stays where it is worn.
- **(proposed)** A sub-boss or a boss sees as far in the dark as in the light.
- **The dark does nothing for ears.** An enemy within 1.5 tiles hears the
  player whatever the light, and the alarm (section 4.4) carries as far. What
  brings an enemy's hearing nearer as well as its sight is quiet gear, an
  Elf's light foot, and Dexterity: **(proposed)** 2% a point over 10, to half
  at the most. Dexterity under 10 costs nothing. All of these multiply.
- **The HUD shows it**: an eye in a small box over the belt, wide open in
  the light, half shut in a dim place and shut in the dark. Its iris and the
  edge of its box are red while any enemy on the floor is after the player.
- Once noticed, the player is not lost again by going into the dark.

### 4.4 Enemies
- Placed by the generator according to depth.
- Simple state-driven behaviour: idle, notice the player, chase, attack.
  An enemy notices a player in plain sight within 8 tiles (a skeleton), 9
  (a ghoul), 10 (the sub-boss) or 12 (the boss), and one within 1.5 tiles
  whatever stands between. That is in full light: section 4.3a has what the
  dark and the player's own stealth make of it.
- **The alarm.** An enemy that notices the player, or is struck unawares,
  rouses every idle enemy within 5 tiles that it can see. One killed
  outright by that blow rouses them as it falls. Those roused this way do
  not pass it on, so one cry wakes a room and not the floor. Quiet worn
  (section 4.5) brings the 5 tiles nearer as it does an enemy's own
  notice, and so do an Elf's light foot and Gravewalker Boots. An Orc is
  noticed from further, and a Skeleton from nearer by the dead (section
  4.6), and whoever has struck a Lure from further by all (section 4.1f).
  The Bell brings the whole floor.
- **Traps hurt enemies too, and enemies are wary of them** (section 4.1e).
  - **(proposed)** To an enemy choosing its way, the tile of an armed plate
    is 6 steps further off than it lies. So it goes round one in a room, and
    round by another passage if that is not much longer; and where the way
    round is long, or there is none, it goes over the plate and takes what
    comes. It is as wary of every kind, and of nothing but the plate: it
    walks into gas that hangs. A plate that is down is floor like any other
    until it is armed again. A boss on its way home goes by the same rule. An enemy making for
    an ally of the player's goes round the corner of a plate where there is
    room, and a spider does not circle onto one.
  - **(proposed)** Only their walking is wary. A charge, a step back and a
    shove heed no plate, so an enemy can be drawn or driven over one.
    Nothing blinks onto a plate, starts on one or is called up on one.
  - **(proposed)** The player's allies keep off armed plates in the same
    way, and one at the player's heels in a passage takes the lane beside
    the plate, if it is not too broad for it.
  - **(proposed)** A dart strikes an enemy as a blow does: it rouses one
    struck unawares, a Wight's raised shield turns it, and it does nothing
    to a boss that nothing can harm.
    So do fire and gas going up. Spikes do too, but that no shield turns
    them.
  - **(proposed)** What a trap kills is the player's kill, and pays the
    experience, coin and loot of any other. No blow of theirs did it, so
    no enchant that adds to a blow has a hand in it, and Reaver and
    Siphoning (section 4.5) give nothing back for it. Gas that poisons an
    enemy to death is the exception: that pays them as all poison does.
- Four tiers, weakest first: **normal, elite, sub-boss, boss**. Elites are
  tougher versions of normal enemies that can turn up on any floor, and
  what a secret room seals in (section 4.1) is always one.
- Sub-bosses and bosses are placed by the run structure (section 4.1a).
  Which one it is goes by the stratum, always the same one in the same
  place:

  | Stratum | Sub-boss | Boss |
  |---|---|---|
  | The Cellars | Brute | Lord of the Layer |
  | The Crypt | Tomb Guardian | Bone Abbot |
  | The Caves | Broodmother | Cave Troll |
  | The Burning Deep | Slag Golem | Cinder Drake |

  Where this section says only "the sub-boss" and "the boss" with a figure,
  it is the brute's and the lord's; the other six are set out below.
- **(proposed)** **Health and damage**, on the first floor: a skeleton has
  53 health and a blow of 21, a ghoul 37 and 16, the sub-boss 600 and 44,
  the boss 1,400 and 56. Elites have 2.2 times the health and hit 1.4 times
  as hard. Each floor further down adds 60% of the first floor's health
  and 55% of its damage, so a skeleton on the fifth floor has 180 health
  and strikes for 67. They grow that fast because a player who keeps up
  with the floors does: deeper and rarer weapons, attribute points and
  perks together make their blows about six times as hard by the tenth
  floor, and Vitality from points and gear, with the perks, gives them four
  to five times the health.
- **(proposed)** **A match for the player.** Against a character who keeps
  up (who wears the best found, spends two of every three points on the
  attribute their damage comes from and the third on Vitality, and learns
  each perk the level allows), on every floor of the first two layers: a
  skeleton falls to five or six light blows of a one-handed sword and about
  three of a greataxe, a ghoul to about two thirds as many; a fully charged
  heavy with a greataxe leaves a skeleton a sliver of health; no light
  blow or arrow fells an ordinary enemy at once, nor a finisher or that
  heavy but in the odd lucky run (about one in fifty); a sub-boss
  takes about half a minute of blows landed back to back with a sword, and
  a boss about a minute. A bow deals about three quarters of what a sword
  does, from safety, so a Ranger's fights last longer. A bare-handed
  skeleton's blow takes about a tenth of a Barbarian's health after their
  armour, an eighth of a Ranger's and a sixth of a Mage's, and stays about
  that through the floors. The boss's blow takes about a third of a
  Ranger's health on the first floor: it fells a Barbarian or a Ranger in
  three or four clean hits and a Mage in two or three.
- **Speed**, in tiles a second: skeleton 1.5, ghoul 2.5, sub-boss 1.25,
  boss 1.6 (the player walks at 1.6 and sprints at 2.6, section 4.2). It
  does not grow with depth, nor for elites.
- **Running a player down.** An enemy that fights hand to hand breaks into
  a run once a player it has noticed is more than 3 tiles off: skeleton
  2.3, sub-boss 1.9, boss 2.3 (a ghoul is at its 2.5 already). It does not
  slow until it has struck at them; after that blow it comes on at its
  fighting pace until they are 3 tiles off again. One with a bow, a staff
  or a wand runs only to get within range.
- **Poise**: every enemy has a footing that the impact of each blow wears
  down (skeleton 20, ghoul 12, sub-boss 90, boss 140; elites 1.8 times as
  much; it does not grow with depth). A hit that leaves some poise does not
  interrupt the enemy: it keeps coming, walking on against the shove, or
  follows its blow through, flinches, and is knocked back only a third as
  far. An arrow or a bolt lands with half its weapon's impact, the blast
  with 60% of that, so shots alone do not hold a pack off. Poise comes back
  by itself after 1.5 seconds without a hit, at 40% of its full amount a
  second.
- **Stagger**: a hit that empties poise staggers the enemy. Whatever it was
  doing stops and it reels for 0.5 seconds (elites 0.4, sub-boss and boss
  0.8), takes full knockback and takes 1.3 times the damage from blows that
  land meanwhile. It then has its full poise back and returns to the chase.
  A parried blow staggers an ordinary enemy or an elite outright for 0.9
  seconds; against a sub-boss or boss it costs 60 poise and staggers only if
  that empties it.
- **Knockback** carries an enemy back over about 0.15 seconds, sliding along
  walls and stopping against other enemies. Sub-bosses and bosses are never
  moved.
- **Blows the player can answer**: an enemy turns to follow the player for
  the first 60% of its windup, then its facing locks. While it still
  follows them it also steps into the blow, at the pace it came in at, so
  backing straight off from a blow that has only just begun does not carry
  the player out of it. Its blow lands only on a player still within its
  reach, in sight and inside its arc about that facing (half-arcs: skeleton
  55 degrees, ghoul 45, sub-boss 75, boss 80), so a late sidestep or dash,
  or getting behind it, makes it miss.
- **Charges.** A ghoul, the sub-boss and the boss each rush a player who
  stands off from them; a skeleton only runs. With the player in sight
  between the nearest and furthest distances below, and a clear run at
  them (no wall, chest or prop in the way), it gathers itself where it
  stands, turning to follow them for the first 60% of that, then goes
  straight along its facing. If its path comes within 0.15 tiles of
  touching the player its blow lands, harder than its ordinary one, and it
  stops against them. The blow can be dodged through (it then carries on
  with no second chance at them), blocked at a heavier blow's price, or
  parried as any blow is. A step out of its path once its facing has
  locked lets it go by; dashing straight back from a pounce does not, as
  it flies faster than the dash. A wall, a chest or a standing prop stops
  it dead, and leaves a ghoul or the sub-boss reeling as a stagger does.
  Afterwards it is spent for the recovery below, and cannot charge again
  until the wait has passed. A pack that notices together does not charge
  as one: each holds back up to 1.2 seconds first.

  | | Ghoul: pounce | Sub-boss: charge | Boss: lunge |
  |---|---|---|---|
  | From | 1.6 to 4 tiles | 3 to 9 | 2.4 to 6.5 |
  | Gathers itself for | 0.45 s | 0.9 s | 0.55 s |
  | Speed, tiles a second | 7 | 6 | 9 |
  | Goes at most | 4.6 tiles | 10 | 7 |
  | Damage | 1.25 x | 1.25 x | 1.15 x |
  | Spent for | 0.9 s | 1.3 s | 0.9 s |
  | Reels if a wall stops it | 0.7 s | 1.6 s | no |
  | Waits before the next | 4 s | 7 s | 5 s |

  An enemy just out of a stagger waits a second before it charges.
- **The boss keeps to its room.** A floor's boss never leaves the room it was
  made in, its arena, and a doorway is outside the room. Its walk, the steps
  of its blows and its charge all stop at the room's edge, and a charge that
  would carry it out through a doorway stops there as against a wall.
  - *Out of the room, out of the fight.* While the player stands anywhere but
    on the room's own floor, a boss that waits notices neither them nor an
    ally of theirs, and heeds no other enemy's alarm. One that was after
    them keeps after them for 1.5 seconds more, as far as the room's edge,
    and strikes at them there if they are in its reach, though it begins no
    charge; so a dodge over the threshold and back costs the player nothing.
    Once they have been out for 1.5 seconds together, if it is after them
    or is hurt, it lets them go, whatever it was in the middle of, and
    hurries back to the spot it stood on when the floor was made.
  - One that waits whole but off its spot, shoved by a crowd or given up on
    a player it could not reach, walks back to it at its own pace with the
    player out of the room, and nothing is told of that.
  - With the player in the room it has no eyes for an ally of theirs that
    stands outside it.
  - **(proposed)** It goes at twice its running speed, round whatever stands
    in the way, and is put there if it has not arrived within 6 seconds. Once
    there it mends half of its full health a second, so two seconds bring it
    back from next to nothing. Then it waits with its footing whole, as one
    that never noticed the player.
  - *Until then nothing harms it.* Blows, shots, blasts, poison and thorns do
    nothing to it, and any poison already on it is gone. It heeds nobody
    either, even if the player comes back in: it sees them again only once it
    is home and whole. For Vigil (section 4.5) it counts as not having
    noticed the player.
  - *Nor does anything harm it from outside its room.* For as long as the
    player stands anywhere but on the room's own floor, nothing they or
    theirs do reaches the boss, waiting or on its way home: a shot down the
    passage, a blast or a War Cry from the doorway leaves it unhurt,
    unshaken and unroused, in the 1.5 seconds before it lets them go as
    after. A blow that does nothing to it is heard as a dull knock where it
    stands; no enchant has a hand in it, and it is neither a hit nor a miss
    to Flurry or Riposte. Poison on it waits for those 1.5 seconds, neither
    biting nor wearing off, and is gone if it lets them go.
  - What it has called up stays and fights on, and is not held to the room.
    It does not call again for health it had already fallen past, and a
    saved game keeps count of that.
  - A game saved while it is on its way home or mending carries on with it
    on its way home or mending, wherever the player stands.
  - Sub-bosses and every other enemy follow the player wherever they go.
- **(proposed)** **The masters of the deeper strata.** Each fights
  in a way of its own. They pay, drop and give experience as the brute and
  the lord do, are as little moved by a blow, and grow with depth alike. On
  the first floor's scale:

  | | Tomb Guardian | Bone Abbot | Broodmother | Cave Troll | Slag Golem | Cinder Drake |
  |---|---|---|---|---|---|---|
  | Health | 660 | 1,300 | 540 | 1,500 | 680 | 1,450 |
  | Blow | 46 | 50 | 38 | 58 | 45 | 56 |
  | Windup, recovery | 0.95 s, 1.2 s | 0.75 s, 1 s | 0.6 s, 0.95 s | 0.85 s, 1 s | 0.95 s, 1.2 s | 0.7 s, 0.95 s |
  | Reach, half-arc | 0.75, 70 | 0.85, 75 | 0.6, 60 | 0.8, 80 | 0.75, 70 | 0.85, 75 |
  | Speed, running | 1.1, 1.8 | 1.4, 1.9 | 1.7, 2.35 | 1.4, 2.2 | 1, 1.7 | 1.5, 2.3 |
  | Poise | 120 | 120 | 80 | 150 | 130 | 145 |
  | Notices within | 9 | 12 | 10 | 11 | 10 | 12 |
  | Beside its blow | Slam | Spell, summons | Pounce, summons | Charge, slam | Slam, slag | Breath, swoop, summons |

  - *A slam* brings its weight down on the floor once the player is near,
    and the shock runs out all round, so getting behind it is no help. It
    is walked out of, dodged through, blocked or parried, and a wall stops
    it. The guardian heaves itself up for 1.1 s, reaches 2.1 tiles from its
    middle for 1.15 times its blow, is spent for 1.5 s and waits 6 s before
    the next; the troll 1.15 s, 2.4 tiles, 1.1 times, 1.2 s and 7 s.
    Setting off at a walk from arm's length as it begins gets clear.
  - *The abbot's spell* is three bolts fanned 16 degrees apart, cast at a
    player 2.2 to 8 tiles off in plain sight: 0.9 s to gather, following
    them for the first 85% of it, each bolt 0.75 times its blow at 6 tiles
    a second, with 2.6 s before the next. One at most reaches a player who
    stands still, and there is room to stand between them. Nearer than that
    it beats them off with its crozier.
  - *Summons.* The abbot raises three skeletons, bare-handed, as it falls
    to 66% of its health and again at 33%, over 1.4 s; the broodmother
    calls four rats at 70% and at 35%, over 1 s. They climb out of the
    floor round it for 0.7 s, in which they can be struck and do nothing.
    They are of the floor's own strength and worth what any of their kind
    is, and there are never more than the two calls. What is up when its
    caller falls fights on.
  - *Charges.* The broodmother pounces from 2 to 5.5 tiles: 0.7 s gathering,
    7.5 tiles a second for at most 6, 1.25 times her blow, spent for 1.1 s,
    5.5 s before the next. The troll charges from 3 to 8.5: 0.8 s, 7 tiles
    a second for at most 9.5, 1.2 times, 1.1 s, 7 s. A wall leaves her
    reeling for 1.3 s and it for 1.5 s.
  - *The Slag Golem* is a furnace on legs, and keeps coming. Its slam (1.15 s,
    2 tiles, 1.1 times its blow, spent for 1.5 s, 7 s before the next)
    leaves the floor round it burning out to 1.6 tiles for 3.5 s, a quarter
    of its blow every half second, as the imp's fire does. At a player 2.6
    to 8 tiles off it rakes slag out of its own belly and throws it as an
    imp lobs: 1 s to gather, 0.9 s in the air, 0.8 times its blow within 0.8
    tiles, then 4 s of fire at a quarter, 4.5 s between throws. It does not
    keep its distance between them, as an imp does.
  - *The Cinder Drake* breathes fire at a player within 4 tiles in
    plain sight, and only while they are in its room. It draws breath for
    0.9 s, following them for the first 85% of it, the fire climbing its
    throat; then for 1.6 s it pours out, 4.4 tiles, over 22 degrees to
    either side of the way it faces. It turns after them all the while, but
    only 28 degrees a second, so walking round it close in leaves the fire
    behind. Every 0.2 s it takes 0.22 of the drake's blow from whatever is
    in it, the player, their allies and other enemies. It is fire and no
    blow: no guard meets it, armour turns its share, a dodge passes through
    it early on and a wall stops it. It is spent for 1.2 s and waits 6.5 s.
    From 3.4 to 8.5 tiles it swoops, a charge: 0.75 s, 8.5 tiles a second
    for at most 9.5, 1.2 times its blow, spent for 1.1 s, 7 s before the
    next, and reeling for 1.2 s off a wall. Two imps come up out of the
    fire at 66% of its health and at 33%, over 1.2 s.
  - No fire harms an imp, the golem or the drake.
  - A stagger stops any of these on its way, a summons too, though it is
    tried again.
  - A game saved in the middle of such a fight keeps those called up, and
    they are not called again.
- **Springing aside.** A ghoul making for the player springs 0.8 tiles
  aside from an arrow or a bolt about to reach it, 0.3 seconds before it
  would, to the side it already stands on unless there is more room on the
  other. It can do so once every 1.2 seconds, so the next shot hard on the
  heels of the first finds it. It needs half a
  tile of room to one side, so in a passage one tile wide it takes the
  shot, and it does not spring while striking, pouncing or reeling. No
  other kind does it.
- **(proposed)** **Rats.** A third ordinary enemy, the size of a dog,
  knee-high on all fours and weak alone, which comes in packs: where the
  floor puts a rat it puts 3 or 4. How many places it gets is in the table
  of who lives where, below.
  - *Each one*, on the first floor: 14 health, a bite of 7, poise 4. Speed
    2.4 tiles a second, 2.5 at a run, so a sprint gets clear of a pack.
    It notices the player within 7 tiles, bites from 0.3 tiles off through
    a half-arc of 50 degrees, after a windup of 0.22 s in which it rears
    up, and recovers in 0.5 s. It has no charge, takes up no weapon and
    does not spring aside. Depth and elites scale it as they do any other.
    One good blow kills it, the one exception to no light blow felling an
    ordinary enemy at once: a pack has about a skeleton's health between
    it, and what counts is how many a swing reaches.
  - *The pack* starts in one room, the rest on free tiles picked from the
    8 nearest the first, under the rules for any enemy (section 4.1): never
    in the entrance room, within 6 steps of the entrance, in a sub-boss's
    room or within 8 tiles of it (section 4.1a), in or beside a doorway,
    nor on the tile of a chest, a furnishing, a trap's plate or another
    enemy. A room with no space for three gets one skeleton instead.
  - *A whole pack is worth about one skeleton.* Each rat gives 3
    experience, 1 to 4 coins 12 times in 100, and two sevenths
    of an ordinary enemy's chance to drop loot, of what Reaver and
    Siphoning give back and of Bloodinfused's rage. Where a trait counts
    kills one by one (Alexithymia, Powersurge), about one rat in a pack
    counts, though any kill keeps Alexithymia's stacks standing.
  - At most one of a pack is an elite, in a spiked iron collar, rolled
    once for the pack as for any lone enemy, and it pays as any elite does.
    What a secret room seals in is never a rat but an elite skeleton in
    its place: it has to be a match by itself.
  - Its voice is small and high, and an idle pack is heard no more often
    than one creature.
- **Enemies with weapons.** Skeletons take up the same kinds of weapon the
  player finds, and carry them in the hand. Ghouls fight with their claws;
  the brute keeps its club, the lord its greatsword, the guardian its maul
  and the abbot its crozier, and the broodmother and the troll need none. Which skeleton
  carries what is rolled from the floor's seed: about a third come
  bare-handed, most of the rest carry a sword, an axe or a mace, about one
  in seven a bow, a few a greataxe or a spear, and from the second floor
  down a few a staff, a wand, a crossbow, a warhammer or a dagger. Elites are nearly
  always armed, often with a greataxe, a warhammer or a sword.
- A weapon changes how its skeleton fights, against the same skeleton
  bare-handed (damage 21, reach 0.45, windup 0.45 s, recovery 0.8 s):

  | Weapon | Damage | Reach | Windup | Recovery | Half-arc |
  |---|---|---|---|---|---|
  | Sword | 1.2 x | 0.75 | 1 x | 1 x | 55 |
  | Dagger | 1 x | 0.62 | 0.85 x | 0.75 x | 45 |
  | Axe | 1.35 x | 0.7 | 1.25 x | 1.15 x | 55 |
  | Mace | 1.5 x | 0.65 | 1.5 x | 1.3 x | 45 |
  | Greataxe | 1.8 x | 1.0 | 2 x | 1.6 x | 70 |
  | Bow | 0.85 x | shoots | 2 x | 1.5 x | |
  | Staff | 1.2 x | shoots | 2.6 x | 2 x | |
  | Wand | 0.6 x | shoots | 1.5 x | 1.2 x | |
  | Spear | 1.25 x | 1.15 | 1.2 x | 0.95 x | 25 |
  | Warhammer | 2 x | 0.8 | 2.3 x | 1.8 x | 60 |
  | Crossbow | 1.4 x | shoots | 2.4 x | 2.4 x | |

  The heavier the weapon, the harder the blow and the longer the warning.
  A spearman reaches furthest of all, in a narrow thrust; a skeleton with a
  warhammer hits hardest and is slowest to swing.
- **(proposed)** **It fights like what it carries**, and its warning says
  which blow is coming. A sword is cocked over the shoulder and cut
  slantwise, or backhand; an axe is laid back and hacked down; a mace goes
  up at the whole arm's length and is clubbed down; a greataxe is hauled
  back and swung round level; a warhammer goes straight up, higher than
  anything else, and straight down. A spear is levelled at the player as
  its bearer sinks behind it, or held high by the jaw, and thrust. A
  crossbow is shouldered, kicks, and is dipped to be spanned; a wand is
  drawn up beside the head and flicked out. A skeleton with a sword or a
  spear keeps to one of its two ways for life. When the blows land is as
  the table says.
- **Archers and mages.** A skeleton with a bow, a crossbow, a staff or a
  wand does not close in: with a clear line to the player within 8 tiles
  (9 for a crossbow, 7 for a wand) it stops and draws or casts, turning to
  follow the player for the first 85% of the windup, then looses along its
  facing. The HUD names it a Skeleton Archer, a Skeleton Crossbowman or a
  Skeleton Mage. An arrow flies at 11 tiles a second, a crossbow's bolt at
  14, a staff's bolt at 6.5 and a wand's at 9, all slower than the
  player's own, so one seen coming can be stepped out of. A staff's bolt
  bursts where it lands and deals 60% of its damage to a player within 0.9
  tiles. A shot reaches the player as a blow does: it can be dodged through,
  blocked or parried (a parry turns it aside; it does not stagger the far-off
  archer). Enemy shots stop at walls and chests, fly past other enemies
  and fly over props (section 4.1c).
  Between shots it backs away, at 70% of its speed, from a player within 2.2
  tiles. A cast gathers light at the head of the staff or wand as it comes
  to a head. The HUD names them Skeleton Archer and Skeleton Mage.
- **(proposed)** An armed enemy drops loot as any other does; it does not
  drop the weapon it carried.
- **(proposed)** **Who lives where.** Of every 100 places a floor has for
  an ordinary enemy, by its stratum (section 4.1d); a rat's place is a
  pack and a spider's a nest:

  | | Skeleton | Rats | Ghoul | Bloat | Wight | Spiders | Imp | Gaoler | Mimic | Mourner | Grub |
  |---|---|---|---|---|---|---|---|---|---|---|---|
  | The Cellars | 28 | 11 | 22 | 10 | 6 | 4 | 2 | 10 | 2 | 3 | 2 |
  | The Crypt | 33 | 6 | 10 | 8 | 18 | 3 | 2 | 3 | 2 | 13 | 2 |
  | The Caves | 10 | 17 | 21 | 9 | 3 | 18 | 2 | 2 | 2 | 2 | 14 |
  | The Burning Deep | 19 | 5 | 16 | 20 | 6 | 3 | 16 | 4 | 3 | 4 | 4 |

- **The Bloat.** A corpse swollen with gas, the fourth ordinary kind: slow,
  fat and sturdy, bare-handed, its gut split and laced up again and lit from
  within, one arm swollen to a club and the other bare bone. It neither
  charges nor springs aside. Slain, it swells for a moment and bursts, hurting
  everything near it that it can see, the player and other enemies alike.
  **(proposed)** Its numbers, on the first floor: 85 health, a blow of 24
  (windup 0.6 s, recovery 1 s, reach 0.5, half-arc 60 degrees), poise 30,
  1.0 tiles a second and 1.3 running a player down, radius 0.34, and it
  notices a player within 7 tiles. It pays 14 experience, and 2 to 5
  coins 2 times in 5. Elites of it turn up as of any ordinary kind,
  in riveted irons, and depth makes it stronger as it does them.
  **(proposed)** The burst comes 0.7 s after the killing blow. The kill
  counts, pays and drops loot at the blow; until it bursts the body is out
  of the fight, does nothing and cannot be struck. Its trunk swells and
  glows, it shudders, and a gurgle climbs to the moment it goes in a flash
  and a ring of sickly light. It deals 1.5 times the bloat's own blow (36
  on the first floor, 50 from an elite) to a body touching its own, falling
  evenly to half of that at 1.3 tiles from its middle, measured to the
  body's near side, and nothing beyond or behind a wall. A player dodges,
  blocks or parries it as an enemy bolt's blast, and armour turns its share;
  Thorns does not answer it. Undodged at its worst it takes 13 to 34% of the
  health of a character who keeps up, by class and floor. Enemies take the
  same damage, are thrown back up to 0.45 tiles and take up to 24 impact
  against poise, both falling off with it; one slain by it is a kill like
  any other, but by no weapon or spell, so nothing worn answers it. A bloat
  slain by a burst swells and bursts in its turn. It breaks no props. A
  game saved while one swells carries on with the rest of its fuse.
- **(proposed)** **More than one way to strike.** Beside its plain blow
  every kind has two to four others, each of one of five manners, drawn back
  in a way of its own so that the player can tell which is coming:

  | Manner | What it is | Its answer |
  |---|---|---|
  | Jab | Short, quick, about half the plain blow, and seldom alone | Hold the guard: another follows |
  | Lunge | Begun up to 1 tile further off and carried in along one line; long to get over | A step aside |
  | Sweep | Wide, up to 150 degrees either side | Back off or guard: there is no stepping round it |
  | Crush | Slow, narrow, up to 1.4 times the plain blow | Be elsewhere |
  | Double | Straight on the heels of another, with no recovery between | Getting clear after the first stops it |

  - What is next is settled as the last blow is over, by the enemy's own seed
    and how many it has struck, so the same fight goes the same way twice.
    Three to five in ten are the plain blow, by kind. The damage it deals for
    the time it spends striking is within 12% of what the plain blow alone
    gives, so a kind is harder to read and not stronger.
  - A second blow comes only if the player is still within 0.6 tiles of its
    reach and the first was not its undoing: a parry or a stagger ends it. A
    lunge from too close in is a plain blow instead.
  - They are worked out from what it has in hand, its depth and whether it is
    an elite, as its plain blow is. One that shoots only shoots, and the
    player's allies keep to their plain blow.
  - Which kind has which, and by what each differs, is in `bestiary.rs`.
- **(proposed)** **Three that are not where you think.** The ninth to the
  eleventh ordinary kinds, scaled by depth and elites as any other, with no
  weapon but their own. On the first floor:

  | | Mimic | Mourner | Grub |
  |---|---|---|---|
  | Health | 62 | 44 | 64 |
  | Blow | 24 | 15 | 22 |
  | Windup, recovery | 0.5 s, 0.9 s | 0.5 s, 0.9 s | 0.55 s, 0.9 s |
  | Reach, half-arc | 0.45, 55 | 0.45, 50 | 0.5, 50 |
  | Speed, running | 1.5, 2.4 | 1.4, 2 | 1.1, 1.6 |
  | Poise | 26 | 12 | 24 |
  | Radius | 0.28 | 0.24 | 0.3 |
  | Notices within | 1.25 | 9 | 8 |
  | Experience | 16 | 14 | 16 |
  | Coin | 1 to 4, 3 times in 10 | 2 to 5, 2 times in 5 | 2 to 6, 2 in 5 |
  | Its trick | Passes for a chest | Mends and quickens the pack | Goes under the floor |

  - **The Mimic** passes for a shut chest until someone comes for what is in
    it. It stands where a chest would, in the nearest corner or against the
    nearest wall to where the floor put it. The use key offers to open it,
    the map marks it as a chest, the HUD does not name it, no skill finds it,
    a rest is not refused for it and a raised ally leaves it be. What gives
    it away is that it breathes: the lid lifts by a hair every so often, and
    it can be heard, faintly. It hears nothing and no alarm wakes it; it
    wakes at a body within 1.25 tiles, at a blow, or at being opened, when it
    snaps there and then. The first blow of one that was not found out
    first by a blow is 1.4 times its own. It has swallowed what a
    chest would hold: it always drops an item, an elite sometimes more.
    One that loses the player passes for a chest again where it stands.
  - **The Mourner** is one of the dead and will not fight if there is anyone
    to fight for her. With another ordinary enemy up and after the player
    within 6 tiles in her sight she backs away from a player nearer than 3.2
    tiles, comes no nearer than 5 by herself, and keens: 1.4 s, climbing,
    and every such enemy that near gets back a quarter of its full health
    and moves and strikes 1.25 times as fast for 5 s. She is spent for 0.8 s
    and waits 7 s for the next. She does nothing for herself, another
    mourner, a sub-boss or a boss, nor for one that has noticed nobody. A
    stagger stops it. Alone, or in reach, she comes on with her nails.
  - **The Grub.** From 1.8 to 8 tiles off in sight of the player it goes
    under the floor, over 0.6 s in which it can be struck and staggered out
    of it. Under it nothing reaches it, and only the stone heaving over it
    shows where it is. It makes for the player at 3.4 tiles a second, round
    walls and whatever is solid; at their feet, or after 2.5 s, it stops, the
    floor over it works for 0.7 s, and it breaks out for 1.25 times its blow
    to every body of the player's side within 0.8 tiles, which is dodged,
    blocked or parried as any blow is. Whoever stands on it is lifted by it
    and feels it shake, as they cannot see their own feet. A walk from the
    moment the floor starts to work gets clear. It then lies in the open for 1.4 s and cannot go under again for
    5. A game saved with one under the floor has it up where it had got to.
- **(proposed)** **Four that fight their own way.** The fifth to the
  eighth ordinary kinds, each with one trick none of the others has. Depth
  and elites scale them as they do any other, and each keeps what it is
  modelled with and takes up no weapon. On the first floor:

  | | Wight | Spider | Imp | Gaoler |
  |---|---|---|---|---|
  | Health | 58 | 24 | 30 | 70 |
  | Blow | 25 | 11 | 15 | 26 |
  | Windup, recovery | 0.65 s, 1 s | 0.28 s, 0.7 s | 0.35 s, 0.7 s | 0.7 s, 1 s |
  | Reach, half-arc | 0.6, 55 | 0.35, 50 | 0.35, 50 | 0.55, 55 |
  | Speed, running | 1.2, 1.6 | 2.1, 3.2 | 1.9, 2.2 | 1.3, 1.9 |
  | Poise | 34 | 6 | 10 | 28 |
  | Radius | 0.27 | 0.2 | 0.22 | 0.3 |
  | Notices within | 8 | 8 | 9 | 9 |
  | Comes | alone | 2 or 3 together | alone | alone |
  | Experience | 16 | 6 each | 12 | 16 |
  | Coin | 2 to 5, 2 times in 5 | 1 to 5, 16 in 100 each | 1 to 5, 2 in 5 | 2 to 6, 1 in 2 |
  | Its trick | A shield | Circles and darts | Lobs fire, and blinks | A hook and chain |

  - **The Wight's shield.** A dead man-at-arms who has not put his shield
    down. While it is up, a blow, an arrow, a bolt or a blast that comes at
    him from within 65 degrees of the way he faces is turned: 15% of its
    damage gets through, and all of its impact lands on his footing as it
    would have. A turned blow that empties his poise breaks the guard, and
    he reels wide open for 1.1 s (a blow from behind that does it staggers
    him for the usual 0.5 s). The shield is up while he makes for the
    player and while he still follows them in his windup; it is down from
    the moment his facing locks, through his cut and his recovery, while
    he reels, while he climbs out of the floor, and before he has noticed
    anyone. So he is felled by breaking his guard, by getting behind him
    (a dodge through his cut does it), or by striking as he strikes. A
    blow at one unawares lands in full. Poison in him bites as in anyone.
    A turned blow is heard and seen on the shield, a knock and a few chips,
    and draws no blood.
  - **Spiders.** The size of a dog, two or three together, placed and
    counted as a pack of rats is (a nest is worth about one enemy for
    loot, traits and enchants; at most one is an elite). A spider will not
    stand and trade blows. Awake and in sight of the player within 3.2
    tiles, it circles them 2.2 tiles off at its walk, sideways, facing
    them all the while, each going the way round its seed sends it. A wall
    in its way turns it back the other way, and in a passage too narrow to
    go round in it stands its ground. It does not back away: a player who
    walks into its reach is bitten there and then. Every 2.6 s, a quarter
    less or more by its seed so that a nest does not come in as one, it
    darts in at its run, heard as it sets off, and bites; and whether or
    not the bite lands it
    springs 1.5 tiles straight back, over 0.15 s, and is spent there for
    its recovery before it circles again. A bite parried or one that
    Thorns answers with its death leaves it where it is. It is struck as
    it comes in, or run down in the moment it is spent.
  - **The Imp's fire.** It keeps its distance: it backs away, facing them,
    from a player within 2.9 tiles, and with them in sight comes no nearer
    by itself than 5.25. With the player in sight 2 to 7.5 tiles off it
    lobs: 0.8 s gathering, following them for the first 85% of it, then a
    gob of fire let go along its facing to fall as far off as the player
    then is, short of any wall on the way. It flies over whatever stands
    between and comes down 0.85 s later. Where it lands it deals the imp's
    blow to every body within 0.75 tiles that it can see, the player (who
    dodges, blocks or parries it as a bolt's blast), their allies and
    other enemies alike, and leaves that floor burning for 4 s. Every half
    second the fire takes half the imp's blow from whatever stands on it,
    seven times in all: no guard meets it, armour turns its share, and it
    passes a player early in a dodge. Neither landing nor fire touches an
    imp. What the fire kills is a kill like any other, by no weapon. The
    imp is spent for 0.6 s after a lob and waits 3.2 s for the next, so one
    imp keeps one patch alight; one that has just noticed the player holds
    its first for half a second and up to 1.2 s more. A walk from the
    moment its aim locks gets clear of the landing. In reach, it claws.
    Fire and gobs in the air are not kept in a save.
  - **The Imp's blink** (Rumpos's idea). It will not be run down or shot
    if it can help it. When whoever it is fighting, the player or one of
    theirs, comes within 1.8 tiles of it in its sight, or a shot of the
    player's is 0.3 s from reaching it, it gathers itself for 0.25 s,
    facing them, and is gone: out again that instant somewhere else,
    facing them, with nothing of it seen on the way. A blow that staggers
    it in that quarter second stops it. With a shot 0.04 s from reaching
    it, it does not wait out the quarter second: it goes as soon as it has
    gathered for 0.12 s, so only a shot loosed from too near for that
    lands first, from inside about 3 tiles with a bow, 2 to 2.5 with a
    staff or a wand, and 4 with a flintlock. It comes out on open floor 3.5 to 6 tiles
    from the one it fled and no nearer the player than 3.5, in the sight
    of the one it fled, with room for its body clear of walls, chests,
    props, traps' plates and other bodies, 2 tiles or more from where it
    stood, 0.4 of a tile or more clear of the path of any shot of the player's still in
    the air (it does not come out in front of the arrow it went from), and
    somewhere the player could walk to: never behind a locked door or in
    a room not yet found. That may be through an open doorway, in the next
    room. Of the places that will do it takes one behind
    the player's back (more than about 107 degrees round from the way
    they face) if there is any; which of them is for its own seed to
    say, so the same fight goes the same way twice. With nowhere to come
    out it stays, backs off and claws as before, and looks again half a
    second later. Where it comes out it is spent for 0.35 s, and its next
    lob is then no more than half a second off, however long it had left
    to wait. It cannot blink again for 6 s: that is when it is run down or
    shot. It blinks only while it is making for someone: not in the middle
    of a lob or a claw, nor reeling, nor lost in smoke. What ails it,
    poison or a Death Mark, goes with it. Its wait is not kept in a save.
    **Seen:** it balls up on its haunches at under half its height, the
    cracks in it flaring to more than twice their glow within a tenth of a
    second, with embers drawn in to it from all round. Where it went from,
    soot and a breath of smoke hang as tall as it stood and a few embers
    drop out of them, in a dull orange light (1.8 tiles, 0.14 s). Where it
    comes out it springs open from that small with a hop, live scraps
    thrown outward and up off it and a ring of char round its feet that
    lies there a few seconds, in a flash of the same orange about three
    times as bright (4.5 tiles, 0.26 s); and it stands on the toes of one
    foot, the other kicked at the player, arms flung up and wide and head
    back, shaking with laughter, until 0.2 s, and is back at its stand as
    its recovery ends, its cracks cooling as it does. One that found
    nowhere to go shows nothing. **Heard:** gathering itself, three quick
    catches of a snicker climbing, with air sucked in after them, cut off
    as it goes; where it went from, a small dull pop; and where it comes
    out, 0.05 s later so that the ear tells the two places apart, a crack
    of air, three short laughs and a sung jeer falling a minor third,
    loud enough to find it by across a room. `--sounds` writes each and
    `blinks.wav`: one run down and out behind on the left, one shot at
    and out behind on the right, then three going at once. These sounds
    have been measured and tested but not yet listened to by anyone. In
    the model preview its poses are `blink-up` and `blink`.
  - **The Gaoler's hook.** Close to, a slow heavy cut. At a player in sight
    2.5 to 6.5 tiles off, with a clear line to them, he whirls a hook on a
    chain for 0.85 s, following them for the first 85% of it, and throws
    it straight along his facing at 11 tiles a second. It reaches the
    player as a blow does, for 0.35 times his own: dodged through, it
    flies on with no second chance at them; blocked or parried it falls
    (a parry staggers him as any does). If it lands it bites, and he hauls
    them across the floor to his feet at 7 tiles a second, whatever their
    own feet do, along walls and not through them; there he lets the chain
    go and draws back for his cut, to be met as any blow is. A dodge tears
    the hooked free, and so does a wall coming between, his stagger or his
    death; a haul never lasts more than 1.6 s. A hook that meets a wall,
    falls, or flies a tile past its range with nothing caught lies where
    it fell and leaves him dragging the chain back in for 1.5 s: the
    opening. So does one torn out of the player. He waits 7 s before
    the next throw, and one who has just noticed the player holds the
    first for half a second and up to 1.2 s more. The hook is only ever
    for the player, never for an ally. A game saved with the hook out
    resumes with it in.

### 4.5 Loot and gear
- Items drop from enemies and sit in chests and secret rooms. Among them,
  now and then, is a waystone (section 4.1c), a torch or a lantern, or a
  valuable (both below).
- Gear goes into equipment slots (weapon, armour pieces, trinkets) and changes
  the player's stats.
- **(proposed)** **Armour** is carried by the seven armour pieces, a shield
  and a cloak, and what is worn adds up. On the first floor a common piece
  of mail carries: chest 8, legs 5, head 4, shoulders 3, feet 3, hands 2,
  waist 2 (27 for all seven), a shield 6, a cloak 2; what a piece is made
  as moves that up or down (the bases, below). An uncommon piece carries 1.2
  times as much, a rare 1.4, an epic 1.65 and a legendary 1.95, each rolled
  up to a tenth either way, and all of it grows by 55% of that for every
  floor further down, as enemy damage does. A run starts in a plain chest
  piece and, half the time, one plain piece more for the head, hands or
  feet, each carrying what its base does: a Barbarian's hauberk and a
  Monk's vestment 8, a Ranger's jerkin 6, a Mage's robe 5. What armour does in a fight is in
  section 4.3.
- **The back** is a slot of its own and holds one thing: a cloak or a
  quiver. A cloak carries a little armour, about as much as a belt. A
  quiver carries none and one more bonus in its place. Neither takes a
  hand, so either is worn with any weapon, a bow included. A run does not
  start with one. **(proposed)** A piece for the back turns up about as
  often as a piece for any one armour slot. Anyone may wear either; the
  Barbarian, the Mage and the Monk mostly find cloaks, the Ranger cloaks
  and quivers alike, and since a bow and a quarterstaff take both hands,
  most of what would have been the Ranger's and the Monk's off-hand pieces
  are made for the back instead.
- **A torch and a lantern** are what light the dark round the player. Both
  are plain tools: always common, with no armour, no bonuses and no
  enchants, made the same and worth the same on every floor. A **torch** is
  an off-hand piece: held, it lights the dark round the player, but it
  takes the place of a shield or a focus, and a bow, a crossbow, a
  greataxe, a spear, a warhammer or a staff leaves no hand for it. A **lantern** hangs at the belt in a slot of its
  own, the fifteenth, which takes no hand and nothing else's place, and
  lights a little more than a torch, with both hands left free. With both,
  the lantern's light is the one that counts; one in the pack lights
  nothing. With neither, only the wall torches light the dungeon (section
  4.8). A run starts with a torch in the pack, not in hand, so the off
  hand stays as it was until the player chooses. The merchant has both on
  every visit (below). **(proposed)** A torch is found in about one chest
  in twenty-five and one smashed barrel, crate or urn in a hundred and
  seventy, about one every floor or two; a lantern in about one chest in a
  hundred, one secret chest in fifty and with a layer's boss about one
  time in seven, about once a layer, and never on any other enemy. Each
  comes on top of whatever else is found there, never in its place, and a
  barrel, crate or urn still holds one thing at most.
- Items are generated: a base type, a rarity tier and rolled bonus properties,
  scaled by floor depth.
- **(proposed)** **Bases.** Every piece of gear but a weapon is made as
  one of the bases for where it goes, a hundred and twenty in all. The base gives
  the piece its name, says how much of the usual armour it carries, and
  may favour an attribute: a piece of it then always carries one bonus
  more, on that attribute, beside what its rarity rolls (which go on the
  others, so no attribute gets two). So a hood and a helm of the same
  rarity are different things to find.
  - **Armour comes in four makes.** Plate carries a quarter more armour
    than mail and nothing else. Mail is the measure. Leather carries a
    fifth less and favours Dexterity or Agility; cloth two fifths less
    and favours Intelligence or Wisdom. Every armour slot has at
    least one of each. A figure is a base's share of what its make
    carries, where that is not the whole:

    | Slot | Plate | Mail | Leather | Cloth |
    |---|---|---|---|---|
    | Head | Helm, great helm (1.12), sallet (0.92) | Coif, kettle hat (0.95), bascinet (1.1) | Hood (Agility), skullcap (Dexterity) | Cowl (Intelligence), crown (0.6, Wisdom) |
    | Shoulders | Pauldrons, gorget (0.95) | Spaulders, aventail (1.05) | Epaulettes (Dexterity), ailettes (Agility) | Mantlet (Wisdom), shawl (Intelligence) |
    | Chest | Cuirass, breastplate (0.9) | Hauberk, haubergeon (0.92), brigandine (1.12), vestment, gambeson (0.85) | Jerkin (Dexterity), doublet (Agility) | Robe (Intelligence), habit (Wisdom) |
    | Hands | Gauntlets, vambraces (0.95) | Bracers, mitts (1.05) | Gloves (Dexterity) | Wraps (Wisdom), cuffs (Intelligence) |
    | Waist | Girdle, tassets (0.95) | Fauld, war belt (0.95) | Belt (Agility), baldric (Dexterity) | Sash (Intelligence), cincture (Wisdom) |
    | Legs | Greaves, cuisses (0.95) | Chausses, splints (1.08) | Leggings (Agility), kilt (Dexterity) | Breeches (Wisdom), hose (Intelligence) |
    | Feet | Sabatons, sollerets (0.95) | Treads, clogs (0.85) | Boots (Agility), buskins (Dexterity) | Slippers (Intelligence), sandals (Wisdom) |

    The first of each is the usual one; the others are found from half as
    often to four times in five, and a crown one time in three. Not all
    are what their make says: a brigandine is plate sewn into cloth, a
    vestment and a gambeson are padding, and clogs are wood, but each is
    as stout as mail or near it, and counts as mail.
  - **The rest.** What carries no armour (a focus, a quiver, all
    jewellery) always favours something: that is its one bonus more. A
    figure is a base's share of a shield's or a cloak's armour.

    | Piece | Bases |
    |---|---|
    | Shield | Buckler (0.7, Dexterity), targe (0.75, Agility), hide shield (0.75, Vitality), round shield (0.85, Strength), shield, heater (1.05), kite shield (1.15), tower shield (1.3), pavise (1.4, seldom found) |
    | Focus | Tome and grimoire (Intelligence), orb and candle (Wisdom), skull and chalice (Vitality), censer and hourglass (Agility), mirror (Dexterity), bell (Strength) |
    | Cloak | Cloak, pelisse (1.2), mantle (1.4), cape (0.6, Agility), shroud (0.6, Wisdom), cope (0.6, Intelligence), pelt (0.7, Vitality) |
    | Quiver | Quiver and sheaf (Dexterity), arrow case (Agility), bolt case (Strength) |
    | Amulet | Amulet and collar (Vitality), talisman and rosary (Wisdom), torc and medallion (Strength), pendant (Dexterity), locket (Intelligence), choker (Agility) |
    | Ring | Ring and claw ring (Agility), band and knuckle (Strength), signet (Intelligence), seal (Vitality), loop (Dexterity), coil (Wisdom) |
    | Trinket | Idol and key (Strength), charm and harefoot (Agility), relic and knucklebones (Wisdom), fetish and vial (Vitality), bauble and compass (Intelligence), totem, whistle and dice (Dexterity) |
  - **Whose it is.** A base suits a class that leans on an attribute it
    is for (plate is for Strength and Vitality), and a base for no
    attribute in particular suits everyone. Loot and the merchant make a
    base that suits the class four times in five, as with weapons:
    the Barbarian and the Monk mostly find plate and mail, the Ranger
    mail and leather, the Mage mail and cloth. Nothing stops anyone wearing any
    of it.
  - A piece keeps its name, its armour and its bonuses, not which base
    it came from: that is read back from its name, and gives it its model,
    seen on the floor and in its picture.
- **The higher its rarity, the better a weapon or a piece of armour
  looks**: finer made, cleaner and more of a prize. It matters most for
  weapons, which the player has before their eyes the whole time.
  **(proposed)** Every form of weapon, every base of armour and every
  shield is made five ways, one to a rarity, and an item is the one of its
  rarity wherever it is seen: in the hand, on the floor and in its
  picture in the pack, on the belt and in a shop. How each looks is in
  [ART.md](ART.md), section 2.5; in short:

  | Rarity | Kept | Fittings | Carries |
  |---|---|---|---|
  | Common | Rusted, pitted, notched; grey wood, stiff dark leather | Iron | |
  | Uncommon | Plain and sound, a little worn | Iron | |
  | Rare | Ground bright and oiled | Bright steel | |
  | Epic | Fine, clean work | Brass | One cut stone |
  | Legendary | As it left its maker's hand | Gold | The stone, and a line of inlay |

  - The form does not change with rarity: a legendary falchion is still a
    falchion by its outline, and handles as one. A better one may have a
    collar or a finial more.
  - The stone and the inlay glow in the rarity's colour, as the gem of a
    ring does, and a legendary one's breathes slowly. A caster's crystal
    is its stone: on an epic or a legendary staff or wand it burns in the
    rarity's colour in place of frost blue. They throw no light.
  - Polished metal takes a soft sheen from the torches near it and the
    carried light, by how well it is kept: none on a common piece, a
    good deal on a legendary one. So a fine blade catches the fire as it
    swings and a rusted one does not.
  - What is not armour or a weapon (a focus, a cloak, a quiver,
    jewellery, a trinket, a torch) is one thing whatever its rarity, as
    before: its gem or its glow takes the rarity's colour.
  - An unidentified piece (the black market, section 4.6) is shown as a
    common one of its make, so its look gives nothing away, and is seen
    for what it is once it is bought.
  - What an enemy carries is the plain thing, neither one rarity nor
    another.
  - `--hold <name> --rarity <rarity>` puts a weapon of that make in the
    hand; `--wares <file.png> --model <part of a name>` pictures every
    rarity of a thing side by side.
- **(proposed)** **Valuables** are jewellery good for nothing but selling:
  never worn, with no bonus and no enchant, each taking a cell of the pack
  (never the belt) until it is sold.
  - **Ten kinds**, the small ones the common finds: a brooch (worth 10
    coin as a common one on the first floor), a comb (11), a bangle (12),
    a snuffbox (14), a necklace (15), a figurine (17), a candlestick (18),
    a goblet (20), a ewer (23) and a circlet (28), the last found a third
    as often as the first.
  - **Rarity is all its worth.** An uncommon one is worth twice a common,
    a rare 3 times, an epic 6 and a legendary 15: steeper than gear, since
    it has nothing but what it is made of. Its name says which: a common
    one is copper, pewter, brass or tin, an uncommon one silver, bronze or
    jet, a rare one gold, electrum or amber, an epic one set with
    sapphire, emerald, ruby or opal, a legendary one royal, starfire or
    the Pale King's ("Silver Brooch", "Ruby Goblet"). Like everything it
    is worth 20% more for every floor of its level.
  - **Where they are.** Mostly in troves (section 4.1c). A **coffer**
    holds one thing and one time in four a second; three in five of them
    are valuables and the rest what a chest might hold, a waystone
    included; its rarity rolls are as lucky as a chest's. A **reliquary**
    holds one, two times in five a second and now and then a third; 85 in
    100 are valuables, and it is luckier than any chest in an ordinary
    room. A trove never holds coin, a torch or a lantern. Elsewhere a
    valuable is a find on top of whatever else is there, as a light is,
    and takes nothing's place: in 3 chests in 100, one secret chest in
    ten, on one elite in twenty-five and one sub-boss in three, with a
    layer's boss always (unless it left the most it can, one time in
    six), and in 3 smashed barrels, crates or urns in a thousand. An
    ordinary enemy never carries one. A valuable's rarity is rolled
    as a piece of gear's is, with its source's luck and the depth's.
  - **How many.** A first floor pays about two and a half, most of them
    from its two troves. A cleared first layer brings ten to twenty-five.
- **(proposed)** **Forms.** Every weapon is made as one of the forms of its
  kind, seventy-seven in all and at least six to a kind: a sword may be a
  falchion, a rapier or a flamberge, an axe a hatchet, a cleaver or a
  sickle, a dagger a stiletto or a kris, a crossbow an arbalest or a
  repeater. The form gives the weapon
  its name and its looks: it has a model of its own, seen on the floor, in
  the hand and in its picture. It fights as its kind does. A
  lighter form deals 2 to 10% less damage and carries one bonus more, on
  the attribute it favours; a heavier one deals 2 to 8% more and no bonus.
  A form is read back from the weapon's name, so nothing is saved for it.
  What a run starts with, and what an enemy carries, is the plain form.
- **(proposed)** **Weapon damage.** Each kind of weapon deals a set damage
  for each second of its own attack time, so a slow greataxe hits about
  twice as hard as a quick sword and the two are level over a fight. A
  common weapon on the first floor deals, a second: 18 with a sword, an axe
  or a mace, 19 with a dagger, a greataxe, a spear or a quarterstaff, 17.5 with a warhammer (a little
  less, for the footing it breaks), 13 with a bow or a crossbow (about a
  quarter less than a sword, for fighting from range), 17 with a staff and
  19 with a wand. So the spear's quick thrust hits about as hard as a
  sword's cut, and the crossbow's slow bolt about twice as hard as an
  arrow and the warhammer's blow a little harder than a greataxe's. The
  dagger is the quickest thing there is (0.08 s to strike, 0.24 to
  recover), so each stab is light, and it has to be close: it reaches 0.95
  tiles, 40 degrees either side, and shoves least of all with a blade. It
  is the Rogue's alone, whose poison makes up for the light blow, and
  skeletons carry one from the second floor down. The
  spear reaches furthest of anything (1.65 tiles) in the narrowest arc (22
  degrees either side) and shoves least; the warhammer reaches 1.2 tiles,
  the least of the two-handers, and has the most impact and knockback of
  all, so its blows break a foe's footing soonest.
  An uncommon hits 1.15 times as hard, a rare 1.3, an epic 1.5 and a
  legendary 1.75, and each floor further down adds 10%: slower than enemy
  health grows, so a player keeps level only with rarer finds, attribute
  points and perks together (section 4.4).
- **(proposed)** **Modifiers.** A modifier is one narrow number that always
  counts: a share more ranged damage, a skill ready sooner. How it stands
  beside attributes, enchants and traits is in [DESIGN.md](DESIGN.md).
  - **How many.** Each takes the place of an attribute bonus the piece would
    have rolled, so a piece says more without being worth more:

    | Rarity | Attributes | Modifiers | Enchants |
    |---|---|---|---|
    | Common | 1 | 0 | 0 |
    | Uncommon | 1 | 1 | 0 |
    | Rare | 2 | 1 | 1 |
    | Epic | 3 | 1 | 2 |
    | Legendary | 3 | 2 | 3 |

    The one bonus more that some bases and forms carry comes on top. No
    piece carries the same modifier twice.
  - **How strong.** Each rolls in its range below, in the part of it the
    rarity gives, as an enchant's power does. Shares do not grow with depth;
    points of damage and health grow by 10% for each floor further down the
    piece is made for.
  - **Worn modifiers add up**, each to a cap of its own, and the total then
    multiplies with what attributes, perks, the passive and the trait make
    of the same number.

    | Modifier | One piece | Cap | Found on |
    |---|---|---|---|
    | Melee damage | 3 to 6% | 35% | Melee weapons, shoulders, jewellery |
    | Ranged damage | 3 to 6% | 35% | Bows, crossbows, quivers, jewellery |
    | Spell power | 3 to 6% | 35% | Staves, wands, foci, the head, jewellery |
    | Attack speed (melee, bare hands and bows) | 3 to 6% | 15% | Melee and ranged weapons, the hands |
    | Casting speed | 2 to 4% | 10% | Staves, wands, foci, the hands |
    | Magic on hit | 1 to 2 points, scaled by spell power | none | Melee weapons |
    | Impact against poise | 20 to 40% | 60% | Every weapon, the hands |
    | Hardened hands | 3 to 6 points with bare hands, before Strength, and a bare-handed guard that lets 30% of a blocked blow through, not 60% | none | The hands |
    | Guard (less of a blocked blow gets through) | 5 to 10% | 30% | Shields, chest |
    | All attributes | 2 to 4 points of each | none | Jewellery |
    | Maximum health | 10 to 25 points, before any share | none | Shields, shoulders, chest, waist, legs, jewellery |
    | Maximum mana | 4 to 8% | 30% | Staves, wands, foci, the head, cloaks, jewellery |
    | Mana recovery | 6 to 12% | 40% | Foci, the head |
    | Stamina recovery | 10 to 16% | 50% | Every weapon but a staff or a wand, shields, quivers, chest, waist, legs, feet |
    | Movement speed | 1 to 3% | 8% | Feet, cloaks |
    | Quiet (enemies see and hear the player from nearer) | 15 to 30% | 50% | Cloaks, legs, feet |
    | Skill cooldown | 2 to 4% shorter | 15% | Weapons, the head, shoulders, amulets, trinkets |
    | Companion damage | 5 to 10% | 30% | Foci, shoulders, jewellery |
    | Poison and bleeding | 5 to 10% | 30% | Swords, daggers, the hands, jewellery |
    | Potions restore more | 15 to 30% | 50% | Waist, amulets, trinkets |
    | Coin found | 10 to 25% | 50% | Rings |
    | Experience | 5 to 15% | 30% | The head, amulets, trinkets |

  - **Magic on hit** is added to each direct hit and not to a blast's edge,
    whatever the stroke: a finisher or a heavy adds the same points as a
    light. No bow or crossbow is made with it, since a Volley would land it
    three times.
  - **What were enchants once.** Impact, hardened hands, quiet, potions,
    coin and experience were (as Sundering, Ironhand, Muffled, Mending,
    Gilded and Scholar), and magic on hit had a twin in Runed, until it was
    plain that each always counts and answers no moment. Gear in an old save
    has them as modifiers of the same power, and keeps its name.
  - **All attributes** is made into the piece's own attribute bonuses, on top
    of any it rolled, and the card tells it as one line.
  - **Whose they are.** The roll asks about the character and not only the
    class: the run's trait, the Apprentice's weapon, the race and what is
    trained. Four times in five it takes what they get something from as they
    stand, the rest of the time anything that could ever work for them, and
    never what could not: companion damage without a companion (a
    Necromancer, a Captain), mana for one who spends none, coin for a
    Master's Disciple or for one who barters, poison and bleeding for a
    Mage. Hardened hands lean to a Monk and to Ironfist, and poison and
    bleeding to whoever has a passive that leaves either. Enchants are rolled
    the same way. The keepers' goods go by the class and the trait alone, so
    that a lesson and a second visit do not change what is on a stall.
  - **What they come to.** Measured in full kits on floors 1 to 20 and
    averaged over the classes, a random one deals and withstands what it did
    before there were modifiers, within about 5%, but for health far down: 7%
    less on the twentieth floor, and 8 to 10% less from the tenth in a
    legendary kit. One hunted for, with every
    modifier on the wearer's own attack, deals 16 to 28% more than a random
    one of its rarity, and a legendary one, where the caps are met, 15 to 23%.
- **(proposed)** **Enchants.** Where a modifier moves a number, an enchant
  answers something that happens: a blow landing, a kill, a parry, a dodge,
  standing still or going unnoticed. Each is a borrowed piece of a way to
  play, so a Barbarian with Flurry and Plunder fights like a swashbuckler
  and a Ranger with Ambush like a rogue.
  - **How many.** A common or uncommon piece carries none, a rare one, an
    epic two and a legendary three, never the same one twice.
  - **How strong.** Each enchant has a power, in percent for most and in
    points for a few, rolled within its range below: a rare in the lower
    part of it (the bottom 60%), an epic in the middle (20% to 80%) and a
    legendary in the upper (the top 60%). The ranges do not grow with
    depth, since a share keeps pace by itself and stamina and mana do not
    grow with the floors.
  - **Where each may sit** is fixed by the piece. For the most part
    weapons carry what a blow does, armour what answers a blow or a
    skill, and jewellery what a kill, a skill or a flask gives:

    | Piece | May carry |
    |---|---|
    | Sword, axe, mace, greataxe, quarterstaff, spear, warhammer | Leeching, Cruel, Flurry, Giant-slayer, Berserk, Plunder, Contagion, Rending, Brittle |
    | Dagger | The same, and Ambush |
    | Bow, crossbow | Leeching, Cruel, Flurry, Ambush, Giant-slayer, Steady, Rending, Brittle |
    | Staff, wand | Leeching, Cruel, Flurry, Ambush, Giant-slayer, Steady, Siphoning, Contagion, Brittle |
    | Shield | Thorns, Riposte, Resolve, Reaver, Rimed |
    | Focus | Siphoning, Contagion, Vigil, Practised, Defiant, Pack |
    | Cloak | Slipstream, Feint, Vigil, Rimed |
    | Quiver | Steady, Ambush, Giant-slayer, Slipstream |
    | Head | Vigil, Reaver, Practised, Defiant |
    | Shoulders | Thorns, Riposte, Resolve, Reaver, Rimed, Defiant, Pack |
    | Chest | Thorns, Riposte, Resolve, Reaver, Vigil, Rimed |
    | Hands | Riposte, Thorns, Reaver, Practised, Defiant |
    | Waist | Reaver, Slipstream, Bracing, Vigil |
    | Legs, feet | Slipstream, Feint, Reaver, Practised |
    | Amulet, ring, trinket | Vigil, Reaver, Siphoning, Practised, Bracing, Pack |

    A trophy, a torch, a lantern and the consumables carry none. Of the melee
    weapons only the dagger carries Ambush: an enemy sees all round it from
    further off than any swing reaches, so a blade finds one unaware only
    out of a Shadowstep or a Smoke Bomb. Which enchants come up leans on
    the character, as with modifiers above: a bow cannot parry, so Riposte
    and Resolve seldom come to those who fight from range, nor Berserk or
    Plunder; Steady seldom to a Barbarian or a Monk, and Ambush seldom to
    them or a Swashbuckler. Contagion leans to whoever has a passive or a
    skill that poisons, bleeds or marks, a pick (section 4.6) once it is
    trained; Brittle to whoever chills; Defiant to whoever has a Ward, by a
    passive or by race. Never made are Siphoning for one who spends no mana,
    Plunder for one who finds no coin, Pack for one without a companion, and
    Contagion for a Mage, who has nothing to hand on. Nothing stops anyone
    wearing any of it.
  - **Worn enchants add up.** Only what is equipped counts; what lies in
    the pack does nothing. The same enchant on several worn pieces adds
    together, up to a cap of its own, so two pieces of Practised are worth
    more than one but no stack of them is worth more than 60%.
  - **What each does.** Ranges are what one piece rolls; the cap is the
    most that counts across everything worn:

    | Enchant | What it does | One piece | Cap |
    |---|---|---|---|
    | Leeching | That share of the health a blow takes comes back as health; half as much from arrows, bolts and blasts. It adds to Bloodinfused's (section 4.6). | 3 to 8% | 15% |
    | Cruel | That share more damage to a staggered enemy, which also reels for that share longer, whatever staggered it. Sub-bosses and bosses reel no longer than ever. | 15 to 30% | 50% |
    | Flurry | Each blow that lands on an enemy adds one to a count, up to five; a swing is one hit however many enemies it reaches. Each count quickens windup and recovery by the power's percent, casting included, and the counts add: five counts of 5% are 25%. A swing that hits nothing, or a shot spent on nothing, clears it, and it lapses 2.5 s after the last hit. A swing or shot that only breaks a barrel, a crate or an urn neither adds to the count nor clears it, and nor does a staff's bolt spent on a wall whose blast still catches an enemy. | 3 to 5% a count | 6% |
    | Ambush | That share more damage to an enemy that has not noticed the player. | 40 to 70% | 100% |
    | Giant-slayer | That share more damage to elites, sub-bosses and bosses. | 8 to 15% | 25% |
    | Steady | Up to that share more damage, growing evenly over 1.5 s of standing still to its full; moving or dodging starts it again. An arrow or a bolt takes it as it is loosed, the archer's stillness then and not when it lands. | 15 to 25% | 35% |
    | Berserk | Up to that share more damage, growing evenly from nothing at full health to its full at a quarter of health and below. | 15 to 30% | 40% |
    | Plunder | A kill made by the chain's finisher or a heavy pays that share more coin. | 25 to 50% | 75% |
    | Siphoning | A kill gives back that much mana. | 2 to 5 mana | 10 |
    | Contagion | An enemy that dies poisoned, bleeding, or with a Death Mark on it, by whoever's hand, hands that share on to the nearest enemy still up within 3 tiles of it (to its edge) and in its plain sight. Of poison and of bleeding, it is that share of the strength, for the time it had left or a first dose's 3 s if that is longer; it does not add to what is already there, but the stronger and the longer of the two stay. Of a mark, it is that share of the time it had left, and one who falls under it rises like any marked. Poison a Coup de Grace has taken is gone and not handed on. | 40 to 70% | 80% |
    | Thorns | An enemy whose melee blow lands on the player or is blocked takes that share of the blow's damage, the whole blow's before armour turns any of it. Not on a parried or dodged blow, and not from arrows or bolts. It can kill, and that is a kill like any other. | 5 to 10% | 20% |
    | Riposte | After a parry, the next swing that reaches an enemy within 2 s deals that share more, to all it hits, and is then spent. A swing at the air does not spend it. | 30 to 60% | 100% |
    | Slipstream | A blow that passes through a dodge gives back that much stamina, once per dodge. | 10 to 20 stamina | 20 |
    | Feint | An enemy whose melee blow, charge, slam or hook passes through a dodge loses that share of what a parry would cost it: of its whole poise, or of 60 for a sub-boss or a boss. If that breaks its footing it staggers as from any blow. Not for arrows, bolts or anything thrown. | 30 to 50% | 75% |
    | Resolve | A blow blocked takes that share of each skill's whole wait off what is left of it, once a second at most. Not a parry, not a blow that breaks the guard, and not while Iron Body or Second Nature is up, or either would be ready again before it had run out. | 3 to 6% | 10% |
    | Reaver | A kill gives back that much stamina. | 12 to 20 stamina | 35 |
    | Rending | A direct hit on an enemy already staggered leaves a dose of bleeding (section 4.6) of that share of a passive's strength. Not a blast. | 50 to 100% | 100% |
    | Brittle | That share more impact against the poise of a chilled enemy, on top of what modifiers add. | 90 to 150% | 150% |
    | Rimed | An enemy whose melee blow lands on the player or is blocked is chilled for that long, one of them every 4 s at most. Not on a parried or dodged blow, and not from arrows or bolts. | 1 to 3 s | 4 s |
    | Practised | Using a skill gives an Edge of that share to the next blow, the skill's own if it has one, once every 4 s at most. | 30 to 60% | 60% |
    | Bracing | A health or a mana potion drunk gives a Ward of that share of maximum health. | 4 to 8% | 14% |
    | Defiant | That share more damage while a Ward holds. | 15 to 25% | 40% |
    | Pack | The blows of the raised and of a deckhand deal that share more to a staggered enemy. | 30 to 50% | 80% |
    | Vigil | Health comes back that share faster while no living enemy on the floor has noticed the player. A floor with no enemy left on it, and so [Town], counts as unnoticed, and a boss that has let the player go (section 4.4) counts as one that has not noticed them. | 100 to 300% | 400% |

  - **How they add to a blow.** The damage shares of a blow's enchants
    (Cruel, Ambush, Giant-slayer, Steady, Berserk, Riposte, Defiant) add
    together into one share more as the blow lands; the Big Game Hunter trait and
    the stagger bonus then multiply on top as they always have. For an
    arrow or a bolt, Steady alone is taken as the shot is loosed and
    multiplies the shot's damage, its blast's included; the other shares
    are added at the hit as for any blow. Magic on hit is added to the
    hit apart from all of these.
  - **Skills** (section 4.6) count as the blows they are made of: a
    Whirl as a heavy swing, the arrows of a Volley and a Piercing Shot as
    arrows, a Nova as a blast, and so on through the later classes' (a
    Palm Strike a heavy, a Lunge a light, En Garde's answer and a Coup de
    Grace finishers, an Unbind's bursts blasts). Section 4.3 says what
    that makes of each enchant.
  - **A kill.** What a kill gives back comes in a fixed order: Plunder's
    coin if a finisher or a heavy made it, then Reaver's stamina, then
    Siphoning's mana. A kill by Thorns gives Reaver's and Siphoning's but
    never Plunder's.
  - **Coin and experience.** A modifier's coin and Plunder multiply: a
    finisher's kill with 20% more coin and 50% Plunder worn pays
    1.2 x 1.5 = 1.8 times its coin. Coin and experience are paid in whole coins and points; what an
    enchant adds past the last whole one is paid as one more with that
    chance, drawn from the deed's own coin stream, so a tenth more on a
    find of three coins is a tenth more over many finds, and the same deed
    still pays the same. Coin from selling to the merchant is not found
    and is never more.
  - **Names.** An enchanted piece is named for what it does: with one
    enchant, its word before the base ("Leeching Greataxe"); with two or
    three, the first's word before it and the second's after it
    ("Leeching Greataxe of Cruelty"), the part after dropped if the name
    would pass 37 characters. The third gives no word.
- **Relics** (`relics.rs`) are legendary pieces of which there is one each:
  twelve in all, with a name, a rule that no other piece has, and a catch
  that comes with the rule.
  - **What one is.** A legendary piece of the make in its name, with a
    legendary's damage or armour, attributes, modifiers, looks and worth, made
    for the floor it is found on. It carries one enchant and not three: its
    rule takes the place of the other two. (The trinket base called a relic,
    above, is a trinket like any other.)
  - **Where they come from.** An altar's Relic bargain (section 4.1f), and a
    layer's boss, which leaves one half of the time beside whatever else it
    had. No other enemy leaves one, no chest or trove holds one and no
    keeper lays one out, though one sold can be bought back.
  - **None comes twice in a run.** A run deals its relics by its seed, out
    of those the class, the trait and the Apprentice's weapon could make use
    of: the first is the altar's, the second the first layer's boss's, and so
    on down. Everyone has four at least, and past the last of them a boss has
    none to leave.
  - **One is worn at a time.** A second is refused however it is put on
    ("You can wear only one relic"), unless it takes the place of the first.
  - **How one is told.** Its name, its rim and its glint on the floor are a
    garnet red of its own in place of a legendary's colour, and it lands with
    a legendary's bell, deeper and a little louder. Its card gives its rule in
    green and its catch in red, and says of what is worn which relic's rule
    would be gained or lost. In the fight its sigil lights beside the skills
    as its rule does its work.
  - **What its rule does sets off no rule**, as with a passive's (section
    4.6): an arrow on its way back, half a bolt, a blow that lands again or
    a shot thrown back is no attack of the player's. Nor does magic on hit go
    with an arrow on its way back or half a bolt.
  - **What it does to a number** multiplies with whatever else moves it,
    outside the caps on modifiers. Tollkeeper's share adds with the
    enchants' on a blow.

    | Relic | Rule | Catch |
    |---|---|---|
    | Homeward Longbow | An arrow whose flight is over, in an enemy, at a wall or in the air, flies back to where the player now is, through everyone in its way, those it struck on the way out too. It strikes each once, with a fifth of its damage and impact and no shove. | Draws and recovers 20% slower |
    | Twinspite Wand | A bolt that strikes an enemy splits in two. Each half goes for another enemy in sight within 5 tiles of that one, the nearest first, or flies on and aside if there is none, with a quarter of the bolt's damage, impact and shove and no blast. Neither strikes the first again. | The bolt's own blow deals 10% less. Its blast is whole |
    | Thirdfall Warhammer | Every third blow in a row lands again 0.2 s later, whole, on whoever is then within its arc; only the second landing shoves. A swing at the air begins the row again. | The other two deal 10% less |
    | Open Vein Dirk | Each swing that lands leaves a dose of bleeding (section 4.6). While the dirk is in hand all bleeding of the player's grows to seven doses, not three, and does not stop. | 25% less melee damage |
    | Tollkeeper's Longsword | 1% more damage for every 50 coin carried, up to 30% | A blow that gets past the guard and costs health spills a twentieth of the coin carried, rounded up, and it is gone. One taken on the guard spills none |
    | Crown of the Unburied | The raised last twice as long, and companions deal 50% more | Whatever gives health back gives half: potions, rests, health's own return, and what blows and rules give |
    | Mirrorwall Shield | A shot blocked or parried, a trap's dart too, flies back the way it came with its own damage | A block costs 50% more stamina, but a shot's never more than a third of the maximum |
    | Gloves of the Hollow Hand | The first blow to meet a dodge in its first 0.18 s, as long as a raised guard has to parry, is parried, whatever is in hand | No guard can be raised. En Garde is as ever |
    | Gravewalker Boots | Enemies notice the player from half as far | The player cannot sprint |
    | Winterhem Cloak | A dodge leaves a frost flask's burst of cold where it began, once every 5 s | A dodge costs 20% more stamina |
    | Red Tithe Amulet | What mana a cast or a skill is short of is paid in health, 0.5% of the maximum for each point | It will take the player down to 1 health. What would leave less is refused as ever |
    | Second Grave Ring | Once a floor, a killing blow leaves the player at 20% of maximum health. Whatever else would keep them up answers first. | 10% less maximum health |

  - On the command line, `--relic <name>` starts with one worn, whatever was
    in its way put in the pack. `--help` lists the names.
- **Who drops what quality.** From worst to best: smashed barrels, crates and
  urns, ordinary enemies, elites, chests and coffers, reliquaries, secret
  chests, sub-bosses, bosses. Deeper floors lift every source a little.
  - A chest holds one item. A secret room holds two chests, and each one
    holds a piece of gear, sometimes with one or two more items, and leans
    further towards the better tiers than an ordinary chest.
  - A first floor pays out about two and a half health potions and a dozen
    pieces of gear in all, most of it from its chests: about five in
    ordinary rooms, a vault's among them, and four in its two secret rooms.
    Deeper floors hold more secret rooms (four from the ninth floor down), so they pay more.
  - Barrels, crates and urns mostly hold nothing and never more than one
    item; a floor's worth adds about one health potion and one piece of
    mostly common gear.
  - A sub-boss always leads with a piece of gear of uncommon or better, a
    boss with one of rare or better, and a boss gives four to six items. A
    layer's boss may leave a relic (above) beside them.
  - Legendaries stay a real event: all but unseen from ordinary enemies,
    about one piece in fifty from the first layer's boss, more common from
    bosses deeper down.
- Inventory screen to compare, equip and drop. It is the character sheet
  too, where attribute points are spent (section 4.6). Under the attributes
  it shows experience across a row, then health, mana and maximum stamina,
  then armour (all that is worn, added up), damage as dealt and coin.
  **(proposed)** Beside the armour it gives the share that turns of a
  bare-handed skeleton's blow on the floor faced (in [Town], the floor the
  portal leads to): "67 turns 31%". Pointed at or selected, the tile says
  below what it turns of a ghoul's blow, a skeleton's and the floor's
  heaviest (that of the layer's sub-boss, or of its boss on the boss's
  floor), and that no armour
  turns more than 75%. A piece that carries armour, picked out in the pack
  or at the merchant's, says what wearing it would make of that share
  ("Turns 10% to 14%"), counting what it would take the place of.
  **(proposed)** The item under the mouse or the selection shows a card
  beside its cell, and that card is the only place the inventory describes
  an item, so it says everything: its name, quality and kind, its damage or
  armour and how a weapon handles, every bonus and modifier, the floor it was made for,
  what it sells for, each enchant and what it does, and last what it would
  take the place of and what wearing it would change: the damage dealt, the
  attributes, the share of a blow turned, the light, the modifiers and the enchants; or
  that the character's trait refuses it. A bare equipment cell's card
  names the slot. No card shows while an item is being moved, or with the
  mouse off every cell, and none covers the bar. The bar along the bottom
  gives the mouse and key hints and the screen's messages.
  **(proposed)** Pointing at a cell selects it, so the keys act on what is
  under the mouse: X drops it, Enter or E equips or uses it, Space picks it
  up. A left click picks up and puts down, a right click equips or uses,
  and Shift with a right click drops. Pointing at an attribute only
  describes it, since a point spent is spent for good, and there the keys
  leave items alone.
  **(proposed)** It is the first of four pages under one strip of tabs:
  Inventory, Stats, Perks and Bonuses (section 4.8). Under the figures the
  two skills, the run's trait and the class's passive have a row each: a
  skill learned with its key, what it costs and how long it is waited for,
  one not yet learned with the level it comes at or its price in town, and a
  trait with where its count stands ("Rage 90 of 150"). Pointing at a row
  says in the status bar all it does and costs.
  An item is moved by a click on it and another where it is to go, or by
  dragging it there: let go over another cell it is put down, and over
  nothing, or where it may not go, it is back in its own. Escape with
  something in hand lets go of that, and only then closes the screen.
- **Consumables** (potions and the like) are a third kind of item beside
  weapons and armour. They are used up. **(proposed)** A health potion
  restores 45 health on the first floor, about a quarter of a starting
  Barbarian's, and 30% of that more for every floor further down, as what
  an enemy's blow takes after armour grows; a mana potion restores 35
  mana, 10% more for every floor down. **(proposed)** Two are for a Rogue
  alone, and anyone else is told so and keeps them. A **smoke bomb** bursts
  at the thrower's feet: every enemy within 5 tiles but a sub-boss or a
  boss loses the player for 4 s and stands as one that never noticed them,
  so a blow out of the smoke is a blow at one unaware; being struck brings
  it round. A **venom vial** goes over the blades: the next 12 hits that
  poison give a dose twice as strong. Only the black market sells either
  (below), and neither is found in the dungeon.
- **(proposed)** **Five more are for every class.** Each is used from the
  belt or the inventory, and one that could do nothing is refused and kept.
  - A **Fighter's Tonic** refills stamina at once. It is refused when
    stamina is full. It holds no amount, so Bracing and what makes potions
    restore more leave it alone.
  - A **Frost Flask** is thrown at the enemy looked at, or as far ahead as
    it will go: 7 tiles, or to the first wall. Every enemy within 2.5 tiles
    of where it bursts, and in plain sight of it, is Chilled (section 4.6)
    for 5 s; one already chilled for longer keeps what it has. It deals no
    damage, sets off nothing that answers a hit, and wakes nobody.
  - **Barbed Oil** goes on any weapon: the next 12 hits with it, shots
    included, each leave a dose of bleeding (section 4.6). It is refused
    when the weapon is freshly oiled, changing weapon wipes it off, and it
    can lie beside a venom vial's coat. The HUD shows the hits either has
    left, and a save keeps them.
  - A **Black Candle** puts a Death Mark (section 4.6) of 8 s on the enemy
    looked at, within 9 tiles and in sight, a boss too. It is the same mark
    as the Necromancer's, one at a time, and what dies under it is raised by
    the same rules, but it costs no mana and leaves the skill's wait alone.
    It is refused with nobody looked at, or one already marked.
  - A **Floor Chart** maps everything that can be walked to from where the
    player stands. It stops at a secret door not yet found, a shut gate and
    a barred door, and does not show them for what they are. It is refused
    in [Town] and where there is nothing new to map.
- **(proposed)** **Where the five are found.** In a sight elixir's place:
  one find in two that would have been an elixir is one of the five instead,
  each as often as the others. Nothing else a source holds is any rarer for
  them.
- **(proposed)** **Stacks.** Up to three identical consumables share a cell,
  on the belt and in the pack: the same kind and, for a potion, the same
  amount. One picked up or bought joins a stack it matches before it takes
  a cell of its own, so a full belt and pack still have room for a match.
  Moving a stack moves all of it, and onto a match tops that up. Using,
  dropping and selling take one. A stack of more than one shows its count.
- **Currency** is found during a run and spent in [Town] on consumables,
  weapons, armour and training. Unwanted items can be sold there for currency.
- **(proposed)** **What pays.** Coin is found, not paid out like wages: an
  ordinary enemy carries a few coins now and then, an elite always a purse,
  a sub-boss and a boss a hoard. On the first floor:

  | Deed | Pays anything | Coin when it does |
  |---|---|---|
  | Slaying a skeleton | 2 in 5 | 1 to 5 |
  | Slaying a ghoul | 7 in 20 | 1 to 4 |
  | Slaying an elite | always | 6 to 15 |
  | Slaying a sub-boss | always | 45 to 65 |
  | Slaying a layer's boss | always | 150 to 200 |
  | Opening a chest | 7 in 10 | 4 to 10 |
  | Finding a secret room | 3 in 5 | 3 to 8 |

  Each is worth 20% more for every floor further down, as experience is.
  A Goblin finds 25% more of it (section 4.6).
  Smashed barrels, crates and urns hold no coin. A cleared first layer pays
  about 950 to 1,350 coin, the second about 2,400 to 3,200.
- **(proposed)** **Worth.** Every item has a worth that its prices come
  from: on the first floor 80 for a weapon, 70 for a chest piece or an
  amulet, 60 for an off-hand piece, a cloak, a quiver, a ring or a trinket,
  55 for legs, 50 for a head and 40 for any other armour; times 1, 2, 3, 5
  or 8 by rarity, common to legendary; plus 6 for each point of its
  bonuses. A modifier is worth the attribute bonus it took the place of. An
  enchant adds nothing of its own: rarity sets how many a piece carries, and
  so already prices them. A valuable's worth is its
  kind's times its rarity's own for valuables (above), and nothing else. A health
  potion is worth 15, a mana potion 12, a sight elixir 30, a waystone 60,
  a smoke bomb 24 and a venom vial 20; a Fighter's Tonic 10, barbed oil 20,
  a frost flask 22, and a black candle and a floor chart 35 each.
  All of it is 20%
  more for every floor of the item's level, but a torch and a lantern,
  worth 10 and 75 wherever they are found.
- **(proposed)** **Buying and selling.** The merchant asks an item's worth
  for a consumable and twice its worth for gear, and pays an eighth of its
  worth for anything, rounded down, so nothing can be bought and sold back
  at a profit. Worn gear can be sold too. Every keeper asks a Goblin 15%
  more than these prices (section 4.6), and pays them the same.
- **(proposed)** **Buying back.** What the player sells is kept apart from
  the keeper's own goods, the latest first, and can be bought back for
  exactly what was paid for it until the player leaves [Town]. It is so at
  every keeper. Only coin buys a thing back: treasure counts for more over
  the counter than it sells for (Paying in treasure, below), so a Barter
  Rogue could otherwise sell a piece and have it back for one worth half as
  much.
- **(proposed)** **The jeweller** buys jewellery and nothing else. For a
  valuable the jeweller pays half its worth, four times what the merchant
  gives; for a ring, an amulet or a trinket a quarter, twice the
  merchant's; for anything else nothing ("The jeweller deals only in
  jewellery"), a boss's trophy included, whose collector the merchant
  knows. The asking price is twice a piece's worth, so nothing is made by
  carrying one from one counter to the other. At the merchant's, the
  status bar says where a piece would fetch more ("Sells for 5  (the
  jeweller pays 20)").
- **(proposed)** **Stalls get better with depth.** How many pieces a keeper
  lays out, and how rare they are, goes by the layer below. In a hundred
  pieces, common, uncommon, rare, epic and legendary:

  | Layer below | The merchant | The jeweller | Pieces: merchant | jeweller | black market |
  |---|---|---|---|---|---|
  | 1 | 60, 32, 8, 0, 0 | 0, 45, 40, 15, 0 | 12 | 9 | 12 |
  | 2 | 45, 35, 17, 3, 0 | 0, 32, 44, 22, 2 | 13 | 9 | 14 |
  | 3 | 28, 36, 27, 8, 1 | 0, 20, 44, 31, 5 | 16 | 12 | 16 |
  | 4 | 14, 32, 36, 15, 3 | 0, 10, 40, 40, 10 | 17 | 12 | 18 |
  | 5 and on | 5, 25, 40, 23, 7 | 0, 0, 35, 47, 18 | 20 | 15 | 20 |

  Prices are what hold it back: a legendary is worth eight commons, and
  everything is worth more the deeper it was made for.
- **(proposed)** **The jeweller's goods.** Made afresh for each visit as
  the merchant's are, for the class and the first floor of the layer
  below: rings, amulets and trinkets in equal numbers, never common.
- **(proposed)** **The black market** (section 4.6, Thief) asks one and a
  half times its worth for gear, three quarters of what the honest ask,
  and its worth for a consumable as everyone does. It pays two fifths of
  its worth for a valuable and a fifth for a ring, an amulet or a trinket,
  a little under the jeweller, and an eighth for anything else. Its goods
  are made afresh for each visit as the merchant's are: three to five
  health potions, now and then a mana potion, a sight elixir,
  two or three smoke bombs, two or three venom vials, one or two each
  of two of the five consumables for every class (above), a torch, a
  lantern, and twelve to twenty pieces of gear by the layer below: two
  weapons, a shield, a cloak, three pieces of armour, a ring, an amulet and
  a trinket, and more of the same sorts to make up the number. **Four of
  those first ten are unidentified**, and the rest are known, and as rare
  as the merchant's. An unidentified piece is shown by kind and
  make only ("Unidentified Kris", "Dagger, one-handed"), with no rarity,
  number, bonus, enchant or comparison on the row or the card, until it
  is bought. What one may be goes by the layer below, and is on average
  rarer than what is known beside it. In a hundred, common,
  uncommon, rare, epic and legendary: 40, 32, 20, 7, 1 before the first
  layer; 30, 32, 25, 11, 2 before the second; 18, 30, 31, 16, 5; 8, 25, 35,
  23, 9; and 2, 17, 36, 31, 14 before the fifth and every one after. It
  costs what a piece of its make is worth on average by those odds,
  whatever it is, so its price gives nothing away: about two and a half
  times what a common one with no bonus is worth before the first layer,
  and six to nine times before the fifth. A known piece costs half as much again as it is worth,
  so it is a gamble but never the worse deal. A piece bought is
  known from then on, sold again or not. What is found in the dungeon is
  always identified.
- **(proposed)** **Paying in treasure** (section 4.6, Barter). The merchant
  and the jeweller take a Barter Rogue's valuables in place of coin, each
  for the whole of its worth, twice what the jeweller gives in coin.
  Selling still pays coin, as for anyone. What is handed over is chosen for
  the player: the most treasure that, with coin for the rest, meets the
  price exactly; or if nothing does, the pieces that come to the least over
  it, since no change is given. So nothing dear goes where something
  cheaper would do. Before anything is bought the status bar says what will
  be handed over and what is lost ("You hand over 2 treasures worth 38 and
  7 coin", "Gold Brooch worth 30, 6 over"), and the pieces are framed in
  gold in the pack. A price shows red only when treasure and coin together
  fall short. Treasure handed over joins the keeper's goods.
- **(proposed)** **The merchant's goods.** Made afresh for each visit, for
  the player's class and the first floor of the layer below: three to five
  health potions, two to four mana potions for a class that spends mana,
  the Mage (now and then one for anyone else), a sight elixir, one to three
  waystones, one to three Fighter's Tonics, one or two
  each of three of the frost flask, the barbed oil, the black candle and the
  floor chart, another three each visit, a torch and a lantern on
  every visit for every class (20 and 150 coin, the same on every layer;
  the merchant pays 1 and 9 for them), and twelve to twenty pieces of gear
  by the layer below: three of the class's weapons, its off-hand piece (for
  the Ranger, whose bow leaves no hand for one, a quiver; for the Monk,
  whose quarterstaff leaves none either, one more ring, amulet or trinket),
  a cloak, five pieces of armour and two rings, amulets or trinkets. Each
  layer down adds a piece of armour, and every other layer a weapon and a
  ring, amulet or trinket, as far as the fifth. The armour covers every
  place it is worn before any comes twice. **(proposed)** For a character
  with Ironfist, who may take up no weapon, no weapons at all and nothing in
  their place. Loot is still the main source of gear: the stall is a place
  to spend coin.
- **(proposed)** **What a layer buys.** Clearing the first layer, then
  selling the thirty best pieces the player is not wearing (about as much
  again as the coin found), pays for the perks the level allows, a few
  potions and about two pieces of the merchant's gear, never the whole stall.
  The second layer pays about twice as much, with less left to train. From
  the third the picks (section 4.6) take most of what a layer brings. A
  lantern is a choice on the first visit back: it costs a little less than
  the cheapest piece of gear on the stall, about a quarter of what the
  first layer leaves once the perks and potions are bought, while the
  first floor's coin alone seldom covers it. A skill is a choice of the
  same kind, and a dearer one (section 4.6). **Valuables are coin on top
  of all that.** A first layer's fetch 150 to 900 coin at the jeweller's,
  about a third of the coin found again, and a quarter of that at the
  merchant's: a piece or two more of the merchant's gear, or most of the
  way to one of the jeweller's, never two of those. **(proposed)** A Rogue
  with Barter finds no coin, but what their luck turns up sells for about
  half as much again, which pays the trainer, and their treasure counts for
  about 800 to 1,500 at the counter: in all four pieces of gear or so, to
  another Rogue's three. A Thief, with cheaper goods and a slightly poorer
  price for valuables, buys about four at the black market and has a
  couple of smoke bombs and vials besides.

### 4.6 Character growth
- Experience from kills and finds, levels from experience, attribute points
  from levels.
- Power comes from both level and gear, with gear the larger share.
- **Experience** is earned on the spot, for:

  | Deed | Experience on the first floor |
  |---|---|
  | Slaying a skeleton | 12 |
  | Slaying a ghoul | 10 |
  | Slaying an elite | 3 x its ordinary kind |
  | Slaying a sub-boss | 150 |
  | Slaying a layer's boss | 450 |
  | Opening a chest | 5 |
  | Finding a secret room | 15 |

  Each is worth 20% more for every floor further down, so double by the
  sixth floor. A secret room pays when its door is found, by hand, by a
  sight elixir, by an altar's Bell or by an Elf's eyes. A Human earns 10%
  more of all of it.
  **(proposed)** A modifier worn (section 4.5) makes all of it
  worth its share more, in whole points.
- **Levels**: going from level L to the next takes 100 x L^1.5 experience
  (100, 283, 520, 800, ...); what is left over carries on. With everything
  on it slain, opened and found, the first floor brings the first level-up,
  the first layer about level 6 and the second about level 10.
- **Each level gives 3 attribute points**, and nothing else. The player
  spends them as they like, on any attribute, any number on one, on the
  inventory's character sheet: click the "+" on an attribute, or move onto it
  with the arrow keys and press Enter. A point spent stays spent. Unspent
  points
  keep until wanted.
- **Six attributes**, raised by spending points and by gear. Each counts as
  its total, points and gear alike, and everything but maximum health and
  mana is neutral at 10. A rest raises all six for a while, by 10% or 20%
  of that total (section 4.2a):

  | Attribute | Governs | A point is worth |
  |---|---|---|
  | Strength | Damage | 2% damage with melee and ranged weapons and bare hands |
  | Vitality | Maximum health and health regeneration | 10 maximum health, on top of 50, and 3% faster health regeneration (0.2 a second at 10) |
  | Agility | Movement speed, maximum stamina and stamina regeneration | 1% walking and running speed, 1 maximum stamina (1.25% of 80) and 1% faster stamina regeneration (19 a second at 10) |
  | Dexterity | Attack speed and stealth | 1% faster windup and recovery with melee and ranged weapons, and **(proposed)** noticed from 2% nearer |
  | Intelligence | Spell memory and spell casting speed | 5 mana, on top of 10, and 1% faster casting with a staff or wand |
  | Wisdom | Spell power and cooldown reduction | 2% damage with a staff or wand, and **(proposed)** 1% shorter skill cooldowns |

  Damage and spell power stay between 0.5 x and 4 x, attack and casting
  speed between 0.7 x and 1.6 x, movement and stamina regeneration between
  0.8 x and 1.4 x, maximum stamina between 0.75 x and 1.5 x (60 to 120,
  before perks), and health regeneration between 0.4 x and 3 x, whatever
  the total. **(proposed)** A skill's cooldown stays between 0.6 x and
  1.25 x its length: Wisdom under 10 lengthens it by 1% a point, as Wisdom
  over 10 shortens it, so a Mage (Wisdom 14) sets out waiting 4% less
  than a skill's row says, a Ranger (8) 2% more and a Barbarian (6) 4%
  more.
  How far off enemies notice from stays between 0.5 x and 1 x (section
  4.3a). On the inventory's character sheet an
  attribute says in a few words what it governs ("Governs health and
  regeneration", "Governs pace and stamina", "Governs spell power,
  cooldowns").
- **The character screen** (C) says what the character's numbers are, what
  bonuses they have and where each comes from, and what each works on in
  the kit as it stands. How it looks and is worked is in section 4.8. It
  only tells: points are spent in the inventory. **(proposed)** The numbers
  are twenty, under five headings:

  | Heading | Numbers |
  |---|---|
  | Attributes | The six, each at its total |
  | Vitals | Health, mana and stamina when full, and what of each comes back a second |
  | Offence | Damage, the range of one blow of what is in hand; attack time, how long that blow takes from start to finish, with how many that makes a second; skill wait, as a share of a skill's own cooldown |
  | Defence | Armour, with the share it turns of a skeleton's blow on the floor faced (in [Town], the floor the portal leads to); guard, the share of a blocked blow that is stopped; pace, as a share of anyone's |
  | Fortune | Experience and coin, as a share of their plain worth |

- **(proposed)** **A number is taken apart by where it comes from.** Its
  parts are listed in the order they are applied, each by the name of its
  source: what everyone has, the class, the race, points spent,
  each piece of gear,
  an attribute at its total, a perk, a worn modifier, the class's passive,
  the trait, an enchant, the relic worn, a bargain, a rest. A Barbarian's
  219 health with Thick Hide is "Everyone
  50", "Vitality 14 +140", "Thick Hide +15%". What quickens a blow is told
  as the speed it adds. A part that counts only some of the time says when
  ("+12% to the staggered", "+12% while unnoticed") and is left out of the
  number itself.
- **(proposed)** **And by what it works on.** An attribute lists the numbers
  it is a part of and what else goes by it (how many a Necromancer keeps
  raised, a dose of poison), and if what is in hand leaves it with nothing to
  do, it says which attribute the weapon goes by instead. Mana and stamina
  list what spends them; damage a light blow, the chain's third and a heavy
  one by its charge, or the arrow or the bolt, and the skills that go by it;
  attack time the swing and the recovery; skill wait each trained skill with
  the seconds it is waited for; armour the share turned of a ghoul's blow, a
  skeleton's and the heaviest of the floor's kind, and the most it can turn of
  any (75%); pace the walking and the running speed.
- **(proposed)** **The bonuses** are everything the character has that moves
  a number or does something in a fight, in this order: a rest's buff with
  its time left, the run's trait with its costs and its count, the relic
  worn with its rule and its catch, each bargain still in force with its
  gift, its price and how long it lasts, the race's gift with its cost and
  what the dungeon makes of it, the class's
  passive, the perks and skills trained, each piece of gear worn, and each
  modifier and enchant worn, once, at its total over all that carries it (and if more is
  worn than counts, both figures). Each says where it comes from ("Perk",
  "Skill on Z", "Mage's passive", "Worn on the head", "Relic", "Bargain, for
  good", "Long rest, 8:12 left") and what it gives. What it works on is
  found by reckoning the
  character again without it: every figure that comes out different is
  told as it is and as it would be ("Health  219, 190 without"). The
  race and the class's passive cannot be taken away, so they are told by
  their parts in the numbers.
- **(proposed)** **A bonus that counts for nothing as the character stands
  is idle, and says why**: "Needs a staff or a wand in hand" for a perk on
  spells with a sword in hand, "Needs bare hands: there is a weapon in
  them" for hardened hands, "Hollow hands raise no guard" for what answers a
  block, what a skill needs in hand, or that a skill costs more than the
  character has when full. A relic's catch is told as in force even while its
  rule is idle.
- The screen has no arithmetic of its own for a number to drift by: each is
  asked of the code the fight goes by, and tests hold the parts of every
  number to the fight's figure, for every class and every trait.
- **Classes**: the player picks a class at the start of a run. A class sets
  the character's base attributes and has its own perks and skills, twelve perks and two skills each.
- **Races**: the player picks a race too, and any race may be any class. It
  is all passive, with no key of its own: what it adds to the class's
  attributes and takes off them, which comes to nothing, a gift, what the
  gift costs, and one way the dungeon or the town treats it otherwise.

  | Race | STR | VIT | AGI | DEX | INT | WIS | Gift | Cost | The dungeon |
  |---|---|---|---|---|---|---|---|---|---|
  | Human | 0 | 0 | 0 | 0 | 0 | 0 | **Grit**: Falling below 30% health wards you for 10% of it, once a minute. 10% more experience | Nothing | The trainer asks 10% less |
  | Elf | -2 | 0 | +1 | +2 | 0 | -1 | **Light Foot**: Enemies notice you from 30% nearer. The unaware take 25% more from you | 8% less maximum health | Secret doors within 1.5 tiles show themselves |
  | Skeleton | -1 | -1 | 0 | +1 | +1 | 0 | **Put Back Together**: A killing blow leaves you at 1 health with a ward of 15% of it all, once every 3 minutes. A blow that kills mends 2% of your health, once a second at most | Health potions, and health's own return, are worth half | The dead notice you from half as far |
  | Gnome | -2 | -1 | 0 | 0 | +2 | +1 | **Tinker's Mind**: Skills are ready 8% sooner. Using one quickens you by 15% for 3 seconds | 12 less maximum stamina | Too light to spring the plate of a trap |
  | Goblin | -1 | 0 | +2 | +1 | 0 | -2 | **Dirty Fighter**: Blows from behind deal 20% more | Every keeper in town asks 15% more | 25% more coin found in it |
  | Orc | +2 | +1 | 0 | 0 | -1 | -2 | **Blood Up**: Falling below 30% health staggers everyone within 2.5 tiles and quickens you by 25% for 6 seconds, once every 45 seconds | Skills take 10% longer to be ready | Loud: enemies notice you from 25% further |

  - A gift is made of what perks are made of (below), so its shares add
    with theirs and its wards and quickening are the same states. Last
    Stand answers a killing blow before a Skeleton's gift does, and either
    before a Second Grave Ring (section 4.5).
  - The dead are skeletons, ghouls, bloats, wights, mourners, the tomb guardian and
    the bone abbot. How near an enemy hears the player, and how far an
    alarm carries (section 4.4), go by the race as what it sees does.
  - **(proposed)** No race is to stand more than about a tenth from a
    Human. Over the first two layers, for a character of any class who
    keeps up, a race deals from 8% less to 4% more a second with light
    blows, shots or casts, and takes from 10% fewer to 10% more of a
    skeleton's blows to fell. What the gifts do in the fight itself is on
    top of that.
- **The race screen** comes up whenever a new character is to set out:
  from New character on the characters screen (section 4.7), when the game
  opens with nothing saved, and after a death, with the name and the race of
  the fallen. Down its left are the character's name in a box, a plate that
  draws one at random, and every race; beside them one page on the race
  picked, each part in the same place for every race: its emblem, name and
  what it is known for, its attributes, its gift, its cost and the dungeon.
  - A name is up to 16 letters, figures, marks and spaces, with none at
    either end. Until one is typed or drawn the box shows one of the
    race's own faintly, and that is the name taken.
  - A click on the box or Tab begins typing in it, and Enter, Tab, Escape or
    a click elsewhere ends it. Until then no key does anything else.
    Otherwise Up and Down go from race to race and 1 to 6 pick one outright,
    R draws a name, Enter (or E) goes on to the classes, and Escape goes
    back to the characters.
- **The class screen** comes after it, and after a death has the class of the
  fallen picked. Down its left is every class, by emblem and name, and beside them
  one page on the class picked: its emblem, name and a line on what it is;
  health and mana; its starting attributes as bars, the two it leans on
  picked out, all of these as one of the race picked has them;
  what it sets out with (its weapon, a chest piece, its potions
  and a torch); its first four perks by name with their levels; its two
  skills, each with its key, its level, what it costs and what it does; its
  traits, "No trait" and each of the class's own, one of them picked, with
  what the pick gives in green and what it costs in red; and the class's
  passive if it has one. The coin passed on that the new character will
  start with is told beside the heading.
  - **(proposed)** What must be read is in the body lettering, and only
    notes, headings and hints in the small. Every part of the page has the
    same place whichever class it is on, with the room that the class with
    the most to say needs, so going through the classes compares them. A
    full bar is the most anyone starts with, of any class and race (17).
  - **(proposed)** The Apprentice's page has its *specialty* beside its
    passive: the weapons it may specialise in, the first picked to begin
    with. What it sets out with, in the icons and the words, is the weapon
    picked. The list goes by the trait (all six kinds, or only the staff and
    the wand with Spell Specialization): a pick the trait does not allow
    gives way to the first it does, and is back when the trait is put down.
  - Up and Down go from class to class and 1 to 8 pick one outright, Left
    and Right choose its trait, Space the next weapon to specialise in,
    Enter (or E) begins, Escape goes back to the races. The mouse only
    lights what it passes over; a click picks a class, a trait or a weapon.
    Nothing sets out but Enter and the Begin plate: clicking a class again
    does not. Each class keeps what was picked for it while the screen is
    up. After a death the fallen's trait is picked as well as their class.
  - **Permadeath** is a switch at the foot of the list, one for every
    class: on to begin with, and P or a click turns it off and on again.
    The character made is made as it stands (section 4.1a), and it is left
    as it was set for the next one made while the game is open.
    **(proposed)** On, it has a filled square and its word in blood red;
    off, an empty square and its word and edge in green; and beside it,
    either way, what that means: "Death is the end. The character is gone
    for good." or "Death is not the end. You wake in town with what you
    carried, your coin lost." It is among the keys along the bottom ("P
    permadeath"), and turning it never starts a run.

  The run begins in [Town] with a seed of its own.
- **Perks and skills are unlocked in two steps.** Reaching a given level makes
  a given skill or perk *trainable*. The player then visits a trainer in
  [Town] and pays currency to actually unlock it and use it. Levelling alone
  grants nothing but the right to train.
- **(proposed)** **Perks at 1.0**: twelve for each class, all passive, of
  which a character learns eight at most. The first four come at levels 2,
  4, 6 and 9. Each moves a number the fight already has, on top of what the
  attributes give (the limits on damage, speed, movement and stamina above
  are the attributes' own), and each has a **rule** besides: something it
  does when something happens. The price rises with the level a perk needs:
  150 coin at level 2, 550 at 4, 1,100 at 6 and 2,800 at 9, and a Human is
  asked 10% less for this and all the trainer teaches. A cleared first
  layer reaches about level 6 and pays for the first three; a cleared
  second about level 10 and the fourth. The class's two skills (below) are
  learned from the same list, between the perks.

  | Class | Perk | Level | Price | Effect |
  |---|---|---|---|---|
  | Barbarian | Thick Hide | 2 | 150 | 15% more maximum health. A blow that takes a tenth of your health makes your next one 25% harder |
  | Barbarian | Heavy Hands | 4 | 550 | 12% more damage with melee weapons and bare hands. Heavy blows leave the enemy bleeding |
  | Barbarian | Second Wind | 6 | 1,100 | Stamina comes back 35% faster. Breaking an enemy's footing gives back 12 stamina |
  | Barbarian | Bulwark | 9 | 2,800 | A blocked blow lets 40% less of its damage through, for a third of your stamina at most, and makes your next blow 15% harder |
  | Ranger | Steady Aim | 2 | 150 | 12% more damage with bows. 30% more to an enemy at full health |
  | Ranger | Fleet Foot | 4 | 550 | Walks and runs 8% faster. A dodge makes your next hit 20% harder |
  | Ranger | Quick Draw | 6 | 1,100 | Draws and looses a bow 12% faster. A kill quickens you by 25% for 2 seconds |
  | Ranger | Long Wind | 9 | 2,800 | 25 more maximum stamina. An arrow into a staggered enemy gives its stamina back |
  | Mage | Deep Well | 2 | 150 | 25% more maximum mana. With more than three quarters of it left, spells deal 15% more |
  | Mage | Quick Tongue | 4 | 550 | Casts with a staff or wand 12% faster. A kill by magic quickens you by 20% for 2 seconds |
  | Mage | Wellspring | 6 | 1,100 | Mana comes back 50% faster. A blow dodged gives back 10 mana |
  | Mage | Arcane Mastery | 9 | 2,800 | 15% more damage with staves and wands. Bolts chill what they strike for 2 seconds |
  | Monk | Stone Body | 2 | 150 | 12% more maximum health. A parry wards you for 6% of your health |
  | Monk | Open Palm | 4 | 550 | 10% more damage with melee weapons and bare hands. The third blow of a chain hurls its mark, and it slams into what it meets |
  | Monk | Light Step | 6 | 1,100 | Walks and runs 6% faster. A blow dodged quickens you by 20% for 3 seconds |
  | Monk | Unmoved | 9 | 2,800 | A blocked blow lets 35% less of its damage through, for a third of your stamina at most. A sixth of it goes into your next swing |
  | Apprentice | Hard Knocks | 2 | 150 | 12% more maximum health. Being hurt makes your skills ready a second sooner, once a second |
  | Apprentice | By Rote | 4 | 550 | 8% more damage with every kind of weapon. Every fourth hit in a row deals 40% more |
  | Apprentice | Long Hours | 6 | 1,100 | Stamina and mana come back 30% faster. A kill with your own weapon gives back 8 of each |
  | Apprentice | Masterpiece | 9 | 2,800 | 12% more damage with every kind of weapon. A Master Stroke that kills is ready again in 2 seconds |
  | Necromancer | Grave Cold | 2 | 150 | 15% more maximum health. When any of the raised fall or are unbound, 5% of your health comes back |
  | Necromancer | Last Rites | 4 | 550 | What you raise fights on for 5 more seconds. One whose time runs out bursts, half as hard as unbound |
  | Necromancer | Black Well | 6 | 1,100 | 30% more maximum mana. A kill by the raised gives you 10 mana |
  | Necromancer | Black Tongue | 9 | 2,800 | 15% more damage with staves and wands. Bolts poison whoever bears your Death Mark, and hit them 25% harder |
  | Swashbuckler | Sea Legs | 2 | 150 | Walks and runs 6% faster. A dodge does not break the chain |
  | Swashbuckler | Cut and Thrust | 4 | 550 | 10% more damage with melee weapons and bare hands. The third blow of a chain leaves the enemy bleeding |
  | Swashbuckler | Full Sails | 6 | 1,100 | 25 more maximum stamina. A parry gives back 15 stamina |
  | Swashbuckler | Turned Blade | 9 | 2,800 | A blocked blow lets 35% less of its damage through. A parry quickens you by 25% for 2 seconds |
  | Rogue | Soft Soles | 2 | 150 | Walks and runs 7% faster. Killing one who had not noticed you rouses no one |
  | Rogue | Knife Work | 4 | 550 | 10% more damage with melee weapons and bare hands. 60% more from behind |
  | Rogue | Catch Breath | 6 | 1,100 | Stamina comes back 30% faster. An enemy dead of poison gives you 20 stamina |
  | Rogue | Strong Brew | 9 | 2,800 | 25% more spell power: a stronger poison. An enemy with all the poison it can hold is chilled |

  The Barbarian's break footing and bleed, and pay for being hit; the
  Ranger's are for the first shot, the distance and the quick step; the
  Mage's for the cold and a full well; the Monk's for the parry and the
  store it fills. The Apprentice's are for one weapon used well, the
  Necromancer's for the raised, the Swashbuckler's for the finisher and the
  Rogue's for the unseen blow and the poison after it.
- **(proposed)** **Picks**: at levels 11, 14, 17 and 20 a class has two perks
  side by side, and a character learns **one of the two**. The other is then
  closed for the rest of the run, and the trainer asks for a second press
  before it is so. They cost 4,000, 6,500, 10,000 and 15,000 coin. They move
  no number of their own: each is a rule, and each pair is two ways to play
  what the class already does.

  | Class | Level | One | Or the other |
  |---|---|---|---|
  | Barbarian | 11 | **Earthshaker**: A heavy blow that breaks footing shakes everyone within 3 tiles | **Butcher**: A blow that kills a bleeding enemy heals 8% of your health |
  | Barbarian | 14 | **Drumbeat**: Staggering an enemy makes your skills ready a second sooner and gives back 5 stamina, once a second | **Blood Price**: Below half health your skills cost nothing |
  | Barbarian | 17 | **Last Stand**: A blow that would kill leaves you at 1 health, warded. Once every 90 seconds | **Executioner**: Staggered enemies below a third of their health die to any blow, but for bosses |
  | Barbarian | 20 | **Avalanche**: A Whirl that strikes three or more is ready again in 2 seconds, and gives back a third of its stamina | **Red Mist**: Each bleeding enemy near you makes you 6% quicker and your blows 6% harder, to 24% |
  | Ranger | 11 | **Barbed Arrows**: Arrows leave the enemy bleeding | **Carry Through**: An arrow that kills flies on into the next enemy |
  | Ranger | 14 | **Pinning Shot**: Arrows chill what they strike for 1.5 seconds | **Quarry**: An arrow into an elite or a boss at full health leaves a Death Mark for 8 seconds |
  | Ranger | 17 | **Full Quiver**: Volley looses five arrows | **Through and Through**: A Piercing Shot hits 50% harder for each enemy it has gone through |
  | Ranger | 20 | **Stillness**: After a second and a half standing still, your next arrow goes through everyone, half as hard again | **Skirmisher**: A blow dodged looses an arrow at whoever struck |
  | Mage | 11 | **Shatter**: A chilled enemy bursts as it dies | **Glass Skin**: A third of what a blow would cost you is paid in mana |
  | Mage | 14 | **Echo**: Every fifth bolt is cast twice | **Overchannel**: The less mana you have, the harder your spells, to 30%. With none left, bolts cost health instead |
  | Mage | 17 | **Afterimage**: Blink leaves a Nova where you stood, a third as hard | **Deep Freeze**: Nova chills for 4 seconds. Those already chilled it staggers, and hits half as hard again |
  | Mage | 20 | **Spellstorm**: A skill makes your next three bolts free, and quickens you by 25% for 3 seconds | **Still Waters**: After a second and a half standing still, a staff's blast is twice as wide |
  | Monk | 11 | **Returning Tide**: A shot you parry flies back at whoever loosed it | **Rooted**: After a second and a half standing still, a block costs half the stamina |
  | Monk | 14 | **Hundred Hands**: Every hit makes Palm Strike ready 0.3 seconds sooner, and gives back 3 stamina | **Pressure Point**: Palm Strike leaves a Death Mark for 8 seconds |
  | Monk | 17 | **Falling Stones**: An enemy slammed bursts the ground, and all near it are struck | **Empty Vessel**: As Iron Body ends, half of what it holds heals you |
  | Monk | 20 | **Perfect Moment**: A parry makes Palm Strike ready, and your next blow 40% harder. Once every 6 seconds | **Mountain**: Whoever strikes you in Iron Body loses their footing |
  | Apprentice | 11 | **Measured Blow**: A Master Stroke against the staggered lands half as hard again, and gives its stamina back | **Opening Move**: A Master Stroke on an enemy at full health lands half as hard again, and staggers it |
  | Apprentice | 14 | **Muscle Memory**: A skill quickens you by 25% for 3 seconds | **Unbroken**: 20% more damage once 5 seconds have passed since you were last hurt |
  | Apprentice | 17 | **Echoing Stroke**: A Master Stroke lands again a moment later, half as hard | **Wide Lesson**: A Master Stroke bursts where it lands |
  | Apprentice | 20 | **Flow State**: Every hit makes Second Nature last half a second longer, to 3 seconds more, and quickens you by 25% | **Perfected**: A Master Stroke leaves a Death Mark for 5 seconds, and kills outright below a quarter of health. Not bosses |
  | Necromancer | 11 | **Legion**: One more of the raised may stand, and your kills rise half again as often | **Champion**: Only one may stand, with three times the health and blows three times as hard |
  | Necromancer | 14 | **Blood Tithe**: A quarter of what the raised deal heals you | **Grave Rot**: The blows of the raised poison |
  | Necromancer | 17 | **Scapegoat**: A blow that would kill leaves you at 1 health and fells one of the raised. Once every 60 seconds | **No Rest**: Whatever Unbind kills rises, as long as there is room for it |
  | Necromancer | 20 | **Second Burial**: One of those you unbind gets up once more, with half its health | **Procession**: Each kill by the raised keeps all of them up 5 seconds longer |
  | Swashbuckler | 11 | **Duellist**: 20% more damage with only one enemy near | **Brawler**: 6% more damage for each enemy close to you, to 24% |
  | Swashbuckler | 14 | **Dirty Fighting**: The third blow of a chain staggers a bleeding enemy | **Flourish**: A kill by the third blow of a chain makes Lunge ready, and gives back 15 stamina |
  | Swashbuckler | 17 | **Quick Reply**: A blow dodged makes Lunge ready, and your next blow 30% harder. Once every 5 seconds | **Blade Dance**: En Garde answers everyone who strikes in its second, not only the first |
  | Swashbuckler | 20 | **Showstopper**: A kill by the third blow of a chain staggers everyone within 3 tiles | **Thousand Cuts**: Every hit on a bleeding enemy opens the wound further |
  | Rogue | 11 | **Festering**: Poison bites the staggered three times as hard | **Twist the Knife**: 15% more damage to the poisoned |
  | Rogue | 14 | **Vanish**: Falling below three tenths of your health, all but bosses lose you for 2 seconds. Once every 45 seconds | **Opportunist**: After a blow dodged, your next blow counts as one on the unaware, and is 25% harder |
  | Rogue | 17 | **Chain of Shadows**: Killing one who had not noticed you makes Shadowstep ready | **Plague Bearer**: Coup de Grace leaves two doses of poison in everyone within 2 tiles |
  | Rogue | 20 | **Assassin**: A blow on the unaware below half health kills, but for bosses | **Long Goodbye**: Poison builds to eight doses |

- **(proposed)** **What the rules share.** The rules make and use the same
  few states, whoever's they are, so that perks, enchants and skills find
  combinations of their own (docs/DESIGN.md, 2):
  - **Edge**: the next blow, shot or bolt to land deals a share more, and is
    then without it. It adds up to 60% and lasts 4 seconds. A swing that
    strikes several gives it to all of them. It adds with the enchants'
    shares and does not multiply them.
  - **Quickened**: attacks and casts are faster for a moment, by the best of
    what is up, never the sum, and 30% at most.
  - **Ward**: takes harm in place of health, up to a fifth of maximum
    health, and is gone after 6 seconds.
  - **Bleeding**: works as poison does, but off the weapon's damage. Each
    dose takes 3% of it a second, up to three doses, for 5 seconds; with an
    Open Vein Dirk (section 4.5) more doses, and without end. It is no
    blow: armour does not turn it and nothing answers it.
  - **Chilled**: an enemy moves, winds up and recovers 30% slower, a
    sub-boss or a boss 10%.
  - A **row** of hits is those with less than 4 seconds between them.
  - A Death Mark a rule or a Black Candle leaves is the same mark, and there
    is still only one:
    of several struck at once, the first has it.
- **(proposed)** **Nothing a rule does sets off another.** A rule answers what
  the player does or is done to: a blow, a kill, a block, a dodge. A burst,
  a shake, bleeding or an echo that a rule causes answers to no rule and no
  enchant, though what it kills is the player's kill. A whole shot that a
  rule looses is still the weapon's, and has what the enchants give it; but
  it is no attack of the player's: it spends no Edge, counts for no row and
  breaks none. A rule that gives
  something back has a wait of its own, which outlasts a death.
- **(proposed)** **What the rules are worth**, measured over a minute's fight
  with four enemies at a time on the twelfth floor (`shop.rs`,
  `what_the_rules_are_worth_table`), against the same character without
  them: the first four together deal 6 to 17% more, or cost 5 to 25% less
  health, or some of each. The Necromancer's give least there, since that
  fighter spends the raised as soon as it can. A pick is up to 20% more
  damage or up to 30% less health lost. Some are worth nothing in such a
  fight by design: Duellist wants one enemy, Quarry a boss, Unbroken a
  player who is seldom hit.
- **(proposed)** **A guard that holds.** A block costs 1.35 times the blow in
  stamina, which from about the fifth floor is more than anyone has. With
  Bulwark or Unmoved it costs a third of maximum stamina at most.
- **(proposed)** **Skills at 1.0**: two for every class, each done on
  a key and then waited for. They are this project's own: the class ideas
  document has none. A skill is learned from the trainer exactly as a perk
  is, by reaching the level and then paying: the first at level 3 for 300
  coin, the second at level 7 for 1,700, so each sits between two perks in
  the trainer's list. The first goes on Z and the second on X; a key with
  no skill trained on it does nothing at all.

  | Class | Skill | Key | Level | Price | Costs | Cooldown | In hand | What it does |
  |---|---|---|---|---|---|---|---|---|
  | Barbarian | Whirl | Z | 3 | 300 | 30 stamina | 8 s | A melee weapon or bare hands | A swing all the way round: everything within the weapon's reach on any side, in plain sight, takes 1.4 x the weapon's damage, 2 x its knockback and 2.5 x its impact, and a prop there is struck as by a heavy. Windup 1.25 x the weapon's, recovery 1.35 x. |
  | Barbarian | War Cry | X | 7 | 1,700 | 20 stamina | 20 s | Anything | A bellow: every enemy within 4 tiles and in plain sight is thrown off its footing. An ordinary enemy or an elite reels for 1.5 s whatever it was doing; a sub-boss or a boss loses 60 poise and staggers only if that breaks it. One already reeling is left as it is. It deals no damage. One that had not noticed the player has now, and rouses those near it as if struck unawares. Windup 0.25 s, recovery 0.4 s. |
  | Ranger | Volley | Z | 3 | 300 | 20 stamina | 8 s | A bow | Three arrows at once, each a whole arrow, 9 degrees apart, the middle one straight ahead. Drawn and recovered from as an arrow is. |
  | Ranger | Piercing Shot | X | 7 | 1,700 | 25 stamina | 12 s | A bow | One arrow at 2 x damage, 3 x impact and 1.5 x knockback that flies on through every enemy in its line, striking each once. Walls, chests and props stop it as they stop any arrow. Drawn 1.5 x as long as an arrow, recovered from as one. |
  | Mage | Nova | Z | 3 | 300 | 20 mana | 10 s | A staff or a wand | A blast all round: every enemy within 2.5 tiles and in plain sight takes what 2 seconds of casting with the staff or wand in hand would deal (its damage a cast, divided by its windup and recovery together, times 2), and is driven straight back from the player: 1.2 tiles for an ordinary enemy whose footing it breaks, with an impact of 45 against that footing. Every prop in it is struck, as a bolt's blast strikes them. Windup 0.35 s, recovery 0.45 s. |
  | Mage | Blink | X | 7 | 1,700 | 14 mana | 10 s | Anything | A step through the air: the player is put down up to 4 tiles away, the way the movement keys point, or the way they look if none is held. It passes enemies, chests and props, but never a wall however thin, and never ends inside anything solid: it ends at the last place on the way with room to stand. It is instant (no windup, a recovery of 0.2 s), and the view goes with it at once. |
  | Monk | Palm Strike | Z | 3 | 300 | 22 stamina | 7 s | A melee weapon or bare hands | One blow at the one enemy looked at within the weapon's reach (within 25 degrees of where the player looks, or anywhere in front of them if it is pressed against them): 1.2 x the weapon's damage and an impact of 65 whatever is in hand, which breaks the footing of any ordinary enemy or elite, a Wight's raised guard with it, and it is driven 2 tiles straight back. A sub-boss or a boss loses the poise and is not moved. Stopped short by a wall, a chest, a prop or another enemy, it is slammed, and takes the blow's damage again (a wall met aslant is slid along, and slams only if it takes more than half the way from it); an enemy it was driven into takes half of that, the same impact and a shove of 0.4 tiles. To the enchants the strike is a heavy swing; the slam is no blow of its own and none of them adds to it, but what it kills the player has killed, as with a heavy. With no one there it is a miss, cost and cooldown spent. Windup 1.1 x the weapon's, recovery 1.3 x. |
  | Monk | Iron Body | X | 7 | 1,700 | 25 stamina | 20 s | Anything | For 4 s every blow, shot, burst and gob that reaches the player costs half of what armour and the guard leave of it, and the guard cannot break: a block there is not the stamina for takes what there is and holds. A burning floor is not halved. The half kept off is held, up to 3 x the damage of the weapon in hand, until 6 s after the 4 are up, and all of it goes out in the next swing or Palm Strike that lands on an enemy's body: into the first enemy it strikes, on top of the enchants' shares. A blow a shield turns, a miss and a shot do not spend it; a parry and a dodge store nothing. It deals nothing of itself. Windup 0.2 s, recovery 0.3 s. |
  | Apprentice | Master Stroke | Z | 3 | 300 | 15 stamina | 8 s | The weapon made its own | The one stroke drilled past counting, with no charge and no long draw. With steel, a heavy charged in full without the charging: 2.2 x damage, 2.5 x knockback, 3 x impact, the weapon's own arc, a heavy swing to the enchants. With a bow, one arrow at 2 x damage, 3 x impact and 1.5 x knockback, which stops in the first enemy it strikes. With a staff or a wand, one bolt at the same three multiples, its blast with it, for no mana. Windup 0.8 x the weapon's, recovery 1.2 x. |
  | Apprentice | Second Nature | X | 7 | 1,700 | 20 stamina | 22 s | The weapon made its own | For 8 s that weapon's own attacks cost nothing: no stamina for a light blow, a finisher, a heavy or an arrow and no mana for a cast, and none is wanted, so the finisher and the heavy are there on an empty bar and no draw is winded. Stamina comes back through them as it does at rest. Each of them that lands on an enemy, once for a swing or a shot, takes 2.5 x that weapon's own windup and recovery off the Master Stroke's cooldown (about 1 s with a wand, 1.1 a sword, 1.4 an axe, 1.5 a bow, 1.6 a mace, 1.9 a staff), so it comes round three times in the 8 s with any of them, and never more than four. The Master Stroke itself is paid for and hurries nothing, nor does a miss or a blast alone; a dodge, a block and a sprint cost what they cost. With another weapon in hand nothing is free and nothing hurried, and the time runs on. Windup 0.15 s, recovery 0.25 s. |
  | Necromancer | Death Mark | Z | 3 | 300 | 16 mana | 12 s | A staff or a wand | A mark on the enemy looked at within 9 tiles, for 8 s, one mark at a time. Every blow on the marked, the player's and the raised's alike, deals 20% more (poison is no blow); the raised go for it before any nearer enemy; and if it falls with the mark on it, by whoever's hand, it rises for certain and not on Putrid Magic's chance: with as many standing as may, the one of them with least time left falls to make room. A sub-boss, a boss and what bursts are hurt more but stay down. The mark is no blow: it harms nothing and rouses no one. Windup 0.25 s, recovery 0.3 s. |
  | Necromancer | Unbind | X | 7 | 1,700 | 22 mana | 16 s | Anything | Every one of the raised bursts where it stands and is gone. Each burst reaches 1.8 tiles round it: every enemy there and in its plain sight takes what 1.5 s of attacking with the weapon in hand would deal (1.5 x that from one raised as an elite) and is driven straight away from it, 0.8 tiles for an ordinary enemy whose footing its impact of 30 breaks. One caught by two bursts takes both. They are blasts of the player's own, as a Nova is, so what they slay may rise in its turn. Props in a burst are struck as a bolt's blast strikes them. A deckhand is not one of the raised. Windup 0.3 s, recovery 0.4 s. |
  | Swashbuckler | Lunge | Z | 3 | 300 | 18 stamina | 6 s | A melee weapon or bare hands | A dash behind the point. Through its 0.25 s windup the player is carried up to 3 tiles the way they looked as it began, stopped by walls as a dodge is and by anything solid, and held up while an enemy within 20 degrees of that line is in the weapon's reach; blows reach them all the while. Then a thrust the way they look, at everything in the weapon's reach within 20 degrees: 1.5 x damage and 2 x impact, a light swing to the enchants. With a sword or a dagger, a Lunge that lands on an enemy is a landed blow to Seadog, its recovery 30% shorter, and the chain goes on from it: the next click is the second step. It inspires a Captain's deckhand as any landed swing does. A miss, a prop alone or any other weapon leaves the chain at its first step. Recovery the weapon's own. |
  | Swashbuckler | En Garde | X | 7 | 1,700 | 15 stamina | 12 s | A melee weapon or bare hands | The blade held up for 1 s, the player at half pace, and nothing cuts it short. Whatever comes from within 60 degrees of the front in that time is parried, whenever it comes: no damage, no stamina, and the attacker left open as by any parry. A blow from an attacker within 2.4 tiles is answered at once with a thrust at it for 2 x the weapon's damage (2.6 x on an ordinary enemy, which the parry has left reeling), with a finisher's knockback and impact and a finisher to the enchants; that ends the stance with a recovery of 0.2 s, and the chain stands at its finisher: the next click is the third step. It inspires a deckhand too. An arrow, a bolt, a blast, a gob, a burst and a hook thrown from further off are turned and not answered, and the blade stays up. A blow from behind lands as ever. If the second passes with nothing answered the recovery is 0.5 s. |
  | Rogue | Shadowstep | Z | 3 | 300 | 18 stamina | 9 s | Anything | A step to the back of the enemy looked at within 3.5 tiles: the player is put down just clear of it on the side away from where it faces, or as near that as there is room, never further round than its flanks, never in or beyond a wall nor in anything solid, and looking at it. That enemy loses them for 1 s and stands as one that never noticed them, as in a smoke bomb's smoke, so a blow at it is a blow at one unawares; a sub-boss or a boss is stepped behind but does not lose them, and no one else does. For 1.5 s the next blow of theirs to land leaves two doses of poison for one in everything it strikes, if there is poison on the blade, and any blow that lands spends it. It is instant (no windup, a recovery of 0.2 s). |
  | Rogue | Coup de Grace | X | 7 | 1,700 | 20 stamina | 14 s | A sword or a dagger | A stab at the one enemy looked at within the weapon's reach. First the poison in it is taken at once: all it had still to take (its strength a second times the seconds it had left) and half as much again, and the poison is gone. That part is no blow: no enchant, stagger or shield changes it. Then the stab itself, the weapon's own damage, a finisher to the enchants, which leaves a fresh dose as any hit does. With all five doses on, the poison's part is about 2.1 s of the weapon's damage before attributes. With no poison in the target it is only the stab; with no one there, a miss. Windup the weapon's, recovery 1.3 x. |

  The Barbarian's are for the press of bodies round a heavy hitter, the
  Ranger's are more arrows and a harder one, and the Mage's are room to
  breathe: a blast to clear it and a step to leave it. The Monk's turn the
  blows it takes into the one it gives; the Apprentice's are its one weapon,
  at once and then for nothing; the Necromancer's choose who rises and
  spend them; the Swashbuckler's open the flurry and punish the answer;
  and the Rogue's build its poison and cash it in.
  - **Using one.** A press starts the skill if it is ready (not cooling
    down), the right thing is in hand and there is the stamina or mana.
    Its cost is taken and its cooldown begins at once, and it takes the
    weapon as a swing does: a windup, the moment it takes effect, then a
    recovery, with the player slowed through them as the weapon in hand
    slows them (section 4.3). It drops a raised guard and lets go of a
    heavy being charged and of the chain, which starts again after it. If
    what it needs has left the hand by the time it would take effect, it
    comes to nothing. A time measured against the weapon's is quickened
    by whatever quickens the weapon. Skills work in [Town] as in the
    dungeon.
  - **Refused.** Otherwise it does not start, nothing is spent, and a line
    on the screen says why: "Whirl is not ready", "Volley needs a bow" (a
    crossbow is a bow for this, and for every perk and skill that asks for
    one),
    "Too winded for Whirl" (and the stamina bar flashes) or "Not enough
    mana for Nova" (and the cast fizzles as an empty cast does). A skill
    that asks for a blade or for the Apprentice's own weapon says so the
    same way ("Coup de Grace needs a sword or a dagger", "Master Stroke
    needs your own weapon"). A skill with no one to be done to says "No
    one for Death Mark": a Death Mark or a Shadowstep with no enemy
    looked at in its range, a Shadowstep with no room at that enemy's
    back, an Unbind with none of the raised standing. The cooldown is
    asked about first, then what is in hand, then whether there is anyone,
    then the cost. A Shadowstep whose enemy has fallen, or whose place has
    been taken, in the moment between the key and the step gives its
    stamina and its cooldown back and says the same.
  - **When.** A skill cannot start during a swing's windup or recovery,
    during a dodge, or with the guard broken. A press made while the
    weapon is busy or a dodge carries the player is kept for 0.3 s and
    goes as the weapon comes free, like a click of attack; the guard
    breaking forgets it. A dodge can cut a skill's recovery short as it
    can a swing's, never its windup, and the cooldown is not given back.
  - **Cooldowns.** Each key has its own, and it runs down whatever else
    is going on. Its length is set as it begins, by the skill's row and
    the character's Wisdom (above). A cooldown already running is not
    changed by Wisdom gained while it runs. Cooldowns are not saved
    (section 4.7).
  - **What the purse allows.** A skill is not part of what a layer must
    pay for (section 4.5): it is a choice against the merchant's stall.
    Over the same simulated runs the other figures come from, a cleared
    first layer always brings the level for the first skill, and with what
    the layer's valuables fetch at the jeweller's it is in reach with the
    perks the level allows and the potions in every run (36 of 36), at
    the cost of a piece of the merchant's gear. A
    cleared second layer always brings the level for the second, and it
    is in reach then in every run (36 of 36), with the last perk.
  - **On the command line**, `--skills` starts with the class's two skills
    trained and on their keys, ready, the character raised to level 7 if
    short of it, nothing paid and no perk trained with them. `--use-skill
    z` or `x` with `--screenshot` does the same, then presses that skill's
    key and lets the game run on for the `--attack` seconds if given (no
    attack is made), else half a second, before the picture is taken from
    where the player then stands. How a skill looks and sounds is in
    section 4.8.
    `--perks first` or `second` starts at level 20 with everything the
    class can learn trained, taking that one of each two that close one
    another.
- Three classes at 1.0: **Barbarian, Ranger, Mage**. **(proposed)** One per
  attack kind: Barbarian for melee, Ranger for ranged, Mage for magic.
  **(proposed)** Five more from the class ideas document are in beside
  them: the **Monk**, the **Apprentice**, the
  **Necromancer**, the **Swashbuckler** and the **Rogue**. The document's
  Bard, Cleric and Templar have a line each there and are left for later.

  | Class | Identity |
  |---|---|
  | Barbarian | Heavy hitter but slow. |
  | Ranger | Excels with bows, the crossbow among them. Its own guns come only with the Steampunk trait. |
  | Mage | A master of magic but physically incapable. |
  | Monk | Tanky, with limited weaponry. |
  | Apprentice | A master of one. |
  | Necromancer | Reanimates the dead. |
  | Swashbuckler | Excels with blades. |
  | Rogue | Conniving and tricky. |

  **(proposed)** The classes as they start:

  | Class | STR | VIT | AGI | DEX | INT | WIS | Leans on | Weapon | Off hand | Back |
  |---|---|---|---|---|---|---|---|---|---|---|
  | Barbarian | 15 | 14 | 8 | 9 | 5 | 6 | Strength, Vitality | Axe | Shield | Cloak |
  | Ranger | 9 | 10 | 14 | 15 | 7 | 8 | Dexterity, Agility | Bow | None | Quiver, cloak |
  | Mage | 5 | 5 | 8 | 9 | 15 | 14 | Intelligence, Wisdom | Wand | Focus | Cloak |
  | Monk | 12 | 15 | 11 | 10 | 5 | 7 | Vitality, Strength | Quarterstaff | None | Cloak |
  | Apprentice | 11 | 10 | 10 | 11 | 10 | 10 | Strength, Dexterity | The one picked | Shield, or a focus with a wand | Cloak |
  | Necromancer | 5 | 8 | 8 | 7 | 15 | 14 | Intelligence, Wisdom | Staff | Focus, with a wand | Cloak |
  | Swashbuckler | 13 | 10 | 11 | 14 | 6 | 6 | Dexterity, Strength | Sword | Shield | Cloak |
  | Rogue | 10 | 9 | 13 | 14 | 6 | 9 | Dexterity, Agility | Dagger | Shield | Cloak |

  Each sets out with its weapon in hand, a plain chest piece (a hauberk,
  a jerkin, a robe, a vestment), two health potions (the Mage a mana
  potion as well) and a torch in the pack. The off hand and the back are
  what its loot leans to. **(proposed)** The Monk's weapon is the
  **quarterstaff**: two hands, quick, a long reach, a wide arc and a light
  shove (reach 1.35 tiles, 65 degrees either side, windup 0.13 s, recovery
  0.34 s, knockback 0.16, impact 9), its loot leans to it, and no enemy
  carries one. Its bare hands deal 5 points more than anyone else's
  (before Strength), about a common sword's damage a second on the first
  floor, with a fist's reach and speed, so it can fight without one.
  **(proposed)** The Apprentice sets out with the weapon it has picked to
  specialise in, and a plain buckler beside a one-handed one (a focus with
  a wand). With a staff or a wand it wears a robe, has the Mage's mana
  potion, and its loot and the merchant's goods lean as a Mage's do; with
  a bow or a crossbow as a Ranger's. Only that one kind of weapon is what
  its loot leans to.
  **(proposed)** The Rogue's is the **dagger** (section 4.5), and it fights
  with swords too: both are light weapons, which its poison coats.

- **Traits**: at the start of a run the player may pick one trait for their
  class, or none. A trait is free, needs no training, and reshapes how the
  class plays, usually by trading one strength for another. It lasts the
  run, and what it has counted up is kept with the character.
- **(proposed)** Traits at 1.0, taken from the class ideas document. The
  numbers are that document's drafts, fitted to this game's scale (a point
  of Vitality is 10 health here), and will be tuned:

  | Class | Trait | What it gives | What it costs |
  |---|---|---|---|
  | Barbarian | Bloodinfused | Kills store rage, up to 150: 15 for an ordinary enemy, 30 for an elite, 75 for a sub-boss, 150 for a boss. R looses what is stored, once there is 30: it burns down at 15 a second, and while it burns gives up to 40% attack speed and gives back up to 25% of the damage dealt as health, both falling away as it burns. | Nothing |
  | Barbarian | Alexithymia | Each kill is a stack, up to 60. A stack is 2 maximum health, given as health on the spot; every ten stacks 4% walking and running speed; every twenty 6% attack speed. | Six seconds without a kill and the stacks begin to go, one every second and a half. |
  | Ranger | Big Game Hunter | 25% more damage to elites, sub-bosses and bosses. A layer's boss leaves a trophy with whatever else it had: a legendary piece for the trinket slot, named for the boss it was taken from, leaning on Dexterity and Agility, and worth five trinkets (about 575 coin sold on the first layer). The merchant never stocks one. | Nothing |
  | Mage | Powersurge | Each kill by magic (a bolt or its blast) adds 2 Wisdom and 1 Intelligence, for the first 20 such kills of the run. | 60% less maximum health |
  | Mage | Believer | Each point of Wisdom counts as 0.7 of a point of Vitality towards maximum health. | 40% less spell power |
  | Monk | Ironfist **(proposed)** | Each floor completed bare-handed, down its stairs or through its boss's portal, adds 2 Strength, up to 25 floors. A run with it sets out bare-handed. | No weapon can be equipped: the inventory refuses one, the merchant stocks none and loot leans to no kind of weapon |
  | Monk | Master's Disciple **(proposed)** | 100% more experience from everything. | 100% less coin found: none at all from kills, chests or secret rooms. Coin from selling is not found and still pays |
  | Apprentice | Well Disciplined **(proposed)** | 3 more of every attribute. | No medium or heavy armour: plate and mail are refused, and never among its loot or the merchant's goods. A shield is no armour and stays |
  | Apprentice | Spell Specialization **(proposed)** | 4 more Intelligence and Wisdom, and a kind of magic to specialise in. | Only the staff or the wand can be picked, and steel and string are 30% weaker and slower on top of the 40% any other weapon is |
  | Necromancer | Gravelord **(proposed)** | A quarter of those raised rise as elites. | 7 less Intelligence, and elites are 60% more common on every floor |
  | Swashbuckler | Captain **(proposed)** | A deckhand fights alongside (below). After each swing of the player's that lands, its next blow is followed straight by another. | Nothing |
  | Swashbuckler | Parrrley **(proposed)** | A flintlock on R (below), 5.5 seconds to reload. An enemy the bullet itself fells pays 40% more coin. | Nothing |
  | Rogue | Barter **(proposed)** | The merchant and the jeweller take treasure in place of coin, at the whole of its worth (section 4.5). Luck with everything found in the dungeon is 150% better, two and a half times anyone's: the first floor gives what others find on the thirty-first. Luck that grows with depth and this together stop at three times, where depth alone stops, so legendaries stay a real event. | 100% less coin found, as for a Master's Disciple. The trainer takes nothing but coin: selling gear, or treasure to the jeweller, pays for lessons |
  | Rogue | Thief **(proposed)** | The black market deals with them (sections 4.1b and 4.5): gear for three quarters of the honest price, and the smoke bombs and venom vials only a Rogue can use. | The merchant and the jeweller will not trade with them, and four of the black market's pieces of gear are unidentified |

  Attack speed here is the windup and recovery of melee and ranged
  weapons. A trait's shares work on top of the attributes' and the perks',
  outside the attributes' limits. Rage burning and the wait since the last
  kill are over in a moment and are not saved, nor is a flintlock's
  reload; rage stored, stacks,
  surges and Ironfist's floors are. Ironfist's 25 floors are five layers'
  worth, as Powersurge stops at 20 kills: layers are endless.
- **(proposed)** **Gear and growth** (section 4.5). Hardened hands' points
  are added to bare hands before Strength counts, so Strength grows them as
  it grows the rest; magic on hit is scaled by spell power, Wisdom and all that
  adds to it (Cracked the Books, Arcane Mastery, Believer's cost) included.
  Leeching's share adds to what Bloodinfused's burning rage gives back.
  Giant-slayer's share adds with the other enchants' on a blow, and Big
  Game Hunter's 25% multiplies on top of the lot.
- **(proposed)** **The flintlock** (`flintlock.rs`), a Swashbuckler's with
  Parrrley. R fires it, whatever is in the other hand, for no stamina: one
  bullet, straight ahead at 40 tiles a second for up to 18 tiles, stopped
  by the first wall, chest, prop or enemy, and passing allies by. It needs
  a hand: not in the draw of a blow or a cast, in a skill, behind a guard
  or in a dodge, though the recovery from a blow does not hold it up. A
  press made up to 0.3 s too early waits.
  - It deals what one second of light blows with the weapon in hand would,
    or with a common sword of the floor if that is more, so it grows with
    the character. That is 2.3 light blows of a sword on the first floor
    and 3.4 on the tenth, 0.37 to 0.53 of an ordinary skeleton's health and
    0.53 to 0.76 of a ghoul's: it finishes the wounded and never fells
    either whole. Fired whenever it is loaded it adds 18% to the blade's
    damage. Impact 20, knockback 0.5.
  - It is no item: it is never lost, found, sold or seen in the pack, and
    is held in view only for the half second it is fired in, in the left
    hand, or in the right beside a bow.
- **After 1.0**: the Ranger's *Steampunk* trait (guns, cogs as a second
  currency, upgrade stations in the dungeon, pricier merchants). Guns as
  weapons, to be found, bought and carried, come only with it: at 1.0 there
  are none but the Swashbuckler's flintlock.
- **(proposed)** **Starting passives**: what a class has from the start,
  whatever else is picked. The Mage's is *Cracked the Books*: 20%
  more maximum mana (spell memory, until that has a system of its own),
  spell power and casting speed. The draft's price, 7 Vitality, is already
  in the class's attributes: the Mage starts with 5. The Necromancer's is
  told under Allies, below, and the Barbarian, the Ranger and the Monk
  have none. **(proposed)** The Rogue's is *Poisoned Weapon*:
  every hit with a light weapon, a dagger or a sword, poisons, for 3 s at
  first and for longer and harder with each hit after (section 4.3), by the
  character's spell power. With it a Rogue with a dagger who keeps up
  brings a boss down in about nine tenths of the time a Barbarian with a
  sword takes, having to stand closer to do it.
- **(proposed)** **Weapon Specialization**, the Apprentice's passive
  (`mastery.rs`). One kind of weapon is picked with the class and kept for
  the run. With it in hand every level after the first adds 1% damage and
  0.5% attack speed, up to 20% and 10% at level 21. Any other weapon is 40%
  weaker and 40% slower. Bare hands are as they are. Measured on what a
  character who keeps up carries, its sword deals about 6% less than a
  Barbarian's on the first floor, 7% more on the eighth, and 27% more on
  the tenth, where its last perk comes in.
- **(proposed)** **Seadog**, the Swashbuckler's passive, for one-handed
  blades: the sword and the dagger (a weapon's row says whether it is one,
  `blade`). Every level after the first adds 0.5% attack speed, up to 10%
  at level 21. And blows chain: a light blow or a finisher that lands on an
  enemy saves 30% of its recovery, so the next follows at once. A miss, a
  prop, a heavy and a blow there was not the stamina to pay for save
  nothing, so a flurry lasts as long as the stamina does. Measured in the
  fight itself, against a Barbarian's sword it deals 23 to 33% more over
  the first four seconds and 3 to 12% more over half a minute.

- **(proposed)** **Allies** (`allies.rs`): two classes do not fight alone.
  - **The raised.** *Putrid Magic* is the Necromancer's passive: an enemy
    slain by its own blow has a 40% chance, and half a percent more for each
    point of its Wisdom, to get up where it fell, once the body has settled,
    and fight for it: 47% at the 14 it starts with. As many stand at once as
    a fifth of its Intelligence, and always one. One lasts 10 seconds, and
    half a second longer for each point of Intelligence (17.5 seconds at the
    15 it starts with), and a second longer for each kill of its own. It has
    60% of the health it had alive and strikes for 60% of the Necromancer's
    weapon's damage, more or less as its kind hits harder or softer than a
    skeleton. A sub-boss, a boss and anything that bursts stay down, and a
    bow or a staff is left where it fell.
  - **The deckhand.** A Captain's: a drowned skeleton with a sword, one and
    a half times as hardy as a skeleton of the floor, that strikes for 45%
    of the Captain's weapon's damage. Slain, it is back in 40 seconds, and
    at once on a new floor. It leaves alone what has not noticed anybody. It
    does not come to [Town]. The document's trait is about companions; there
    are no other players here, so the trait brings its own.
  - **How they fight.** An ally goes for the nearest enemy within 9 tiles of
    it and of the player that it can see or that the player is in a fight
    with and can see. It runs at it, whatever its kind at least a fifth
    faster than the player runs, and round walls, props and the player. Once
    it strikes it stays on the one it struck at: it turns with them and
    steps after them till the blow lands, and lets the blow go if there is
    nobody left to take it. With none to fight it keeps beside and behind
    the player, out of their view. It leaves a floor's boss alone while the
    player is out of the boss's room, and while the boss is on its way home
    or mending (section 4.4). The player's blows and shots pass it by and it
    always gives way to the player. An enemy goes for whichever is nearer,
    the player or an ally; a shot, a slam and a burst hurt an ally in their
    way, and a charge or a feat is always aimed at the player. What an ally
    slays is the player's kill: experience, coin and loot come as ever.
  - The raised glow a sickly green, which flickers in their last seconds,
    and the deckhand a cold blue. Allies are not saved: a deckhand comes
    back with the game, the raised do not.

### 4.7 Saves
- Required. The run in progress can be saved and resumed: floor seed and state,
  player, inventory, depth.
- **Each character has a save of its own**, so several runs wait alongside
  each other. A new character gets one the moment it sets out.
- **What is kept**: the run's seed and depth; the character, with name, race,
  level,
  experience, attributes, the trait and what it has counted up, what is
  trained, coin and everything worn and carried; which floor and which
  layer they last rested in, and the time each rest's buff has left
  (section 4.2a); the bargains still in force (section 4.1f); health, mana
  and stamina; where the player stands and looks;
  and what has become of the floor: who is left and where, with their
  health and whether they had noticed the player, which chests are open,
  whether its altar is spent and whether a Second Grave Ring has done its
  work there, what is smashed, what lies on the ground, what is on the map,
  which
  secret doors are found, which gates and barred doors are open, which
  traps the player knows of, which wall torches are out, and an open portal, a fallen boss's or one a
  waystone called up. In [Town], the merchant's goods and the
  jeweller's as they stand, with what each has been sold (and for a Thief the black market's, with which of them are unidentified), and on
  a visit by waystone the floor it goes back to (section 4.1c). What is over in a moment is not kept: a
  swing half made, an arrow or a trap's gas in the air, an enemy's raised arm, a door on
  its way open (it comes back open) and a plate that is down (every trap
  comes back armed), and **(proposed)** a skill's cooldown, so a character carried on finds
  their skills ready, with whatever a skill left running: Iron Body and
  the force it holds, Second Nature, a Death Mark, a Shadowstep's moment.
- **When it is written**: on arriving on a floor or in [Town], on getting up
  from a rest, on striking a bargain, every minute of play, on leaving for
  the characters screen, and when the game closes, however it closes.
- **The characters screen** is what the game opens on when anything is
  saved. It lists the saved characters by class, in the order the class
  screen has them, and within a class the one played last first: name, level and
  race, where they wait, coin, enemies slain and how long ago they were played, and after
  the name of one made without permadeath "No permadeath", or of one in a
  daily dungeon "Daily", small and dim.
  The one played last of all is picked to begin with, and on coming back
  from a run whoever was just played. Up and Down choose, round from the last
  to the first, Enter carries the character on, Delete or X deletes it after
  asking, and under the list are New character (to the race screen, section
  4.6), Daily dungeon (below), Leaderboard (the past runs, below), Settings
  (section 4.9) and Quit.
  With the mouse a click takes one of those five; a click picks a character
  and a second click carries them on.
  The small X at the end of a row asks, and deletes on a second click half a
  second later or more, so a double click deletes nobody. The wheel scrolls
  the list. With nothing saved the game opens on the race screen instead.
  Main menu on the pause screen (section 4.9) comes back here.
- The game's version ("V0.8.1") is written small at the foot of the
  characters screen's, the leaderboard's, the race screen's and the class
  screen's panel, where word of a newer one goes instead when there is one
  (section 4.11), and beside the seed on the pause screen. None of
  these screens takes a click in its first 0.3 s, so that a double click
  on the screen before it chooses nothing on it.
- **The daily dungeon** is a run whose seed comes from the date in UTC and
  nothing else, so everybody who plays that day gets the same dungeon, with
  nothing sent or fetched. The same class with the same choices sets out with
  the same kit, and finds the same goods, floors, enemies, altars and loot.
  The seed of a day never changes, in any version of the game.
  - Its plate on the characters screen leads through the race and class
    screens as New character does, and name, race, class and trait are a free
    choice. **(proposed)** Both say "Daily dungeon, 1 January 2027" at their
    top right, where the class screen tells of coin passed on otherwise. The
    day is the one it is when the class is picked.
  - It is always with permadeath: the switch is shown on and does not turn.
    How the player had it comes back with the next run that is not daily.
  - It sets out with no coin passed on, which waits for the next other run,
    and passes none on, so that the runs of a day compare. It takes no other
    run's seed.
  - There may be any number of tries a day. After a death the race screen
    leads to a run like any other.
  - The day is kept with the run, in its save and on the leaderboard: one
    carried on after midnight counts for the day it was begun. **(proposed)**
    The characters screen's status bar says the date.
- **The leaderboard** lists the past runs, best first. Every death that ends
  a character for good leaves a record of the run, kept on this computer
  only: nothing of it is sent anywhere.
  - **Only characters with permadeath count.** One made without it (section
    4.1a) is never on the leaderboard, however far they get.
  - **What is kept**: when the run ended; the character's name, race, class,
    trait and level; the floor reached, counted from the top; the enemies
    slain; the net worth, which is the purse and what everything worn and
    carried is worth; the time played; and what dealt the last blow.
  - **(proposed)** The deepest floor ranks first, then the highest level,
    then the greatest net worth, then the latest. Over the list stand the
    bests of all the runs: how many there are, the deepest, the richest, the
    most slain and the longest.
  - It has two tabs, Runs and Daily, turned to with Left and Right or a
    click, and opens on Runs. The runs of daily dungeons are under Daily and
    not among the others. There the latest day comes first, and the best
    first within a day; **(proposed)** the status bar and, where there is the
    room, each row say the date, and a run's place is among those of its day.
    The bests over the list are those of the tab's own runs.
  - Up and Down or a click choose a run, the wheel scrolls the list, and the
    status bar says more of the run chosen or under the mouse. Escape, Enter
    or the Back plate goes back to the characters screen, with Leaderboard
    still picked there.
  - **(proposed)** A character who was deleted is not on it. Runs that ended
    before there was a leaderboard are not on it either, and the time played
    counts from then on for a character who already existed.
  - **(proposed)** Each is a small text file of its own, ending `.run`, in
    the `saves` folder. One that cannot be read is skipped and left as it
    is, and deleting the file takes the run off the list. The headless runs
    neither read nor write them: `--leaderboard` in a `--screenshot`
    pictures the screen with runs made up, and `--daily` with it the Daily
    tab.
- **(proposed)** A character is played in one copy of the game at a time.
  Another copy still lists them, but will not carry them on or delete them,
  and says why: "Brakka is being played in another window". They are free
  again as soon as the copy playing them leaves for the characters screen or
  ends, however it ends. What keeps them is a lock on a file beside their
  save (`.lock`), which goes when they are let go of. One who died in the
  other copy since they were listed is said to be gone. A lock left behind
  by a crash holds nobody up, and where nothing can be locked the game plays
  on without.
- **(proposed)** The coin passed on is had once, however many copies of the
  game are open. A copy locks a file beside it (`carried.cfg.lock`, which
  stays there) while it adds to it or takes it, and another waits its turn,
  half a second at most: past that it leaves the coin as it is.
- **Carrying on** puts the character where they stood, their weapon at
  rest, the floor as they left it; it fades in as an arrival does.
- Because of permadeath, the save is a suspended run, not a checkpoint: it
  is deleted the moment the character dies, so a death cannot be undone by
  reloading or by closing the game on the death screen.
- The save of a character made without permadeath (section 4.1a) is kept
  when they die, and a death of theirs cannot be undone either: at the
  moment of death it is written as that of one who has fallen, where they
  lie, whole and with their coin gone, and a game carried on from it has
  them wake in [Town] at once, as Enter or a click on the death screen would
  have.
  Its file says `permadeath = 0`, and `fallen = 1` while they lie there;
  a file with neither line, as every file from before has, is of a
  character with permadeath who has not fallen.
- Saves are plain text files, one for each character, in a `saves` folder
  beside `settings.cfg` (section 4.9), with the coin passed on in
  `carried.cfg` beside them. A floor is not written out: it is made again
  from the seed, and the file says what has changed on it. If a later
  version of the game makes that floor differently, the character is kept
  whole and starts the floor afresh at its entrance, and is told so: "The
  floor has shifted since you were here". The secret doors, ways round,
  vaults and traps of section 4.1 changed every floor there is, so whoever
  was saved in the middle of one before they came in, or in [Town] on a
  visit from one by waystone, is met by that once. So is a floor whose
  enemies still standing would come back as others: each has a line with its
  kind (`kind = 9f3c21aa04e1b7d2 skeleton`), and a floor without them, as
  every floor from before is, takes its enemies as they come, the version
  unchanged. A file that cannot be read is left alone, and listed after all
  the others under "Cannot be read", greyed, by the name it says and with
  why; it can be deleted as any other can, and not carried on. The headless
  runs neither read nor write any of it. An item's enchants are written on
  its line, each as its key and its power (`leeching:5`); a save from
  before enchants reads as it always did, its gear with none, and the
  format's version is unchanged. A torch is written as an off-hand piece
  and a lantern as a kind of its own, in the lantern's slot, the last of
  the fifteen, so every other slot keeps the number it always had; a save
  from before lanterns, with fourteen, reads as it always did, and the
  version is unchanged. What is trained is written by each perk's or
  skill's key (`trained = thick-hide whirl heavy-hands`), so the trainer's
  lists can grow or change their order. A perk of a pick is written the same way;
  if a file has both of a pair, the first of the trainer's list counts.
  **(proposed)** The skills' keys
  are `whirl`, `war-cry`, `volley`, `piercing-shot`, `nova` and `blink`,
  and a skill read back goes on its own key, Z or X, as it was. A save
  from before, which wrote each perk's place in
  its list, reads as it always did, though a build of the game from before
  cannot read a newer save with anything trained, and leaves it alone. A
  weapon, a rarity, a potion, an enchant and a trait are each written by a
  save word of their own, kept apart from the name the screens show, so a
  name can change without a save noticing. **(proposed)** The Apprentice's
  pick has a line of its own (`specialty = sword`); a save without one
  reads as the first kind its trait allows. A race has a line of its own
  (`race = orc`), but a Human has none: a save without one, as every save
  from before races is, reads as a Human's, and the version is unchanged. A
  build of the game from before races drops the line. The rests have a line of their
  own once one has been taken (`rests = 8 2 123.5 456.25`): the floor of the
  last short rest and the layer of the last long one, 0 for none, then the
  seconds Rested and Well Rested have left. A save without one, as every
  save from before resting is, reads as no rest taken and no buff, and the
  version is unchanged. Each gate or barred door opened has a line with its
  tile (`opened = 7 1`), and so has each trap the player knows of, with its
  plate's (`trap = 5 9`); a floor with none says nothing of them, and the
  version is unchanged. Each bargain in force has a line with its key
  (`bargain = flesh`); a floor has one that says of its altar whether it is
  spent (`altars = 0`, `altars = 1`, or nothing after the sign with none
  there), and one more once a Second Grave Ring has done its work
  (`grave = spent`). A floor saved before there were altars has no such line
  and gets no altar, then or once it is saved again, and the version is
  unchanged. A relic is written as any
  other piece is, and known again by its name. A run of a daily dungeon has a
  line with its day, counted from 1 January 1970 (`daily = 20819`), in its
  save and in its `.run` file; any other has none, as every file from before,
  and the version is unchanged. Whether a floor is still made
  as it was is judged by its gates, levers, barred doors, traps and altar too.
- On the command line, asking for a class, a place to start or something
  to start with (`--name`, `--race`, `--class`, `--trait`, `--specialty`, `--depth`, `--pos`,
  `--town`, `--xp`, `--skills`, `--perks`, `--use-skill`, `--meet`, `--rested`,
  `--coins`, `--loot`, `--altar`, `--relic`, `--waystone`, `--light`,
  `--explored`, `--reveal`, `--open-doors`) skips all these screens and
  begins that run at once as a new character, saved like any other.

### 4.8 Presentation
- **Assets are generated in code**: procedural textures, low-poly meshes built
  in code, synthesised sound effects and a synthesised score. No painted
  art, no recorded music.
- **The look** is a PC role-playing game from around 2001: low-polygon
  models, small smoothed textures, a muted earth palette, small pools of
  warm torchlight in a deep, dark murk. [ART.md](ART.md) is the art direction
  and the source of truth for it.
- **The dungeon is never silent.** Under every other sound lie beds that
  go round without a seam: the air of the place, a draught that moans up
  and dies away, and a deep drone that grows with the floors (0.8 dB
  louder and 1.2% lower each floor down, to the eleventh). Each wall torch
  flutters and cracks, heard from where it hangs within 10 tiles, the
  nearest four at once. Water drips at fixed places on each floor (about
  one for every three rooms, never fewer than three, 7 tiles or more
  apart), each at its own pace, heard within 13 tiles. A creature that has
  not noticed the player shifts or breathes every few seconds, heard
  within 11 tiles, so it can be heard before it is seen. And every 8 to 22
  seconds something far off: stone settling, a chain shifting, a moan in a
  shaft, small claws on stone. All of it is duller and quieter through a
  wall, the beds sit under the footsteps, and none of it takes from the
  simulation's dice. `--sounds` writes the beds once round each and
  `ambience.wav`, most of a minute of the dungeon left to itself.
- **[Town] sounds like a safe place.** None of the dungeon's noise reaches
  it: no drone, no dripping, nothing stirring unseen, nothing far off that
  threatens. Under it lie open night air, a soft wind over the walls, and
  crickets in the dark; its braziers and wall torches are heard as the
  dungeon's torches are; and every 10 to 26 seconds something far off that
  means people live near: a tower bell, an owl, a shutter pulled to. An
  open portal, in [Town] or the dungeon, hums from where it stands: a slow,
  beating chord out of no scale, as loud close by as a torch, heard within
  14 tiles (about a tenth of its close level at 10), duller through a wall.
  One tears open where a layer's boss falls with a rip and a swell, and
  stepping through one is a rush that carries over the fade to black and
  back. Coin changing hands with the townsfolk clinks on the counter for a
  few (under 20) and pours for more, and more is never quieter (coin found
  is another sound, below); a lesson learned rings a small bronze bell;
  the merchant and the trainer greet the player without words, a pedlar's
  hum and an old soldier's grunt, low in the mix; the jeweller hums as the
  merchant does, a little higher, until there is a voice for it, and the
  black market's trader lower. A Thief is turned away with a grunt. A coffer
  struck sounds as wood does, dull and low, and a reliquary breaks as clay
  does, higher. `--sounds` writes
  `town.wav`: [Town] left to itself, then a greeting, buying and selling, a
  lesson, and a walk to the portal and through it.
- **(proposed)** **A score follows the fight.** Low music lies with the beds,
  in four layers. A quiet dungeon has one; a second comes in while something
  awake is hunting the player, a third in a real fight, and a fourth over it
  while a boss or sub-boss is awake. [Town] has one of its own, and the
  screens before a run have the quiet dungeon's alone.
  All of it is in F, where the drone lies. The quiet layer is low strings that
  come and go and one far voice with a few notes of a tune; the hunt is
  strings trembling a semitone apart; the fight is low strings digging in
  eighths at 100 beats a minute over a great drum; the boss's is low brass,
  men's voices and a drum on every bar; and [Town]'s is a lute over quiet
  strings. Each is a part for either ear, of different lengths, so a layer
  takes from a minute and a half to over three to come back to where it
  started. It plays at about -36 dB when quiet and -28 dB with a boss, where
  a blow landing is about -20. It has been measured and tested but not yet
  listened to by anyone.
  What brings them in is tension, from 0 to 1, out of who is after the player.
  Each counts 1, or its share of a pack for a kind that comes in packs; twice
  that if an elite; 4 for a sub-boss and 6 for a boss; in full within 4 tiles,
  falling to half at 12 and beyond. The sum `d` makes a tension of
  `1 - e^(-0.6 d)`: 0.16 for a rat close by, 0.45 for a skeleton, 0.83 for
  three and 0.97 for a boss. Under half health it is up to 0.15 more, but only
  while something is after them. It rises to its height in about 1.5 seconds,
  stays for 2 once the cause is gone, and takes 8 to fall all the way, so a
  lull between two enemies does not end the music. The hunt comes in from 0 to
  0.4, and drops to half from 0.5 to 0.9; the fight comes in from 0.25 to
  0.75; the quiet layer thins to a quarter from 0.15 to 0.7. The boss's takes
  3 seconds to come and 10 to go. When the player dies all but the quiet layer
  goes in 2.5 seconds. From one place to another the music goes in 1.5 seconds
  and the next comes in as long. In the dungeon every layer sinks in pitch
  with the drone, and those not heard go on unheard, so that the fight's and
  the boss's keep time. The music stays as it is while the game is paused, and
  takes nothing from the simulation's dice. `--sounds` writes `score.wav`: the
  score alone, from quiet through a hunt, a pack and a boss and back.
- **(proposed)** **Coin found rings**, and the more of it the better it
  sounds. What a kill, a chest or a secret room pays is heard by the player
  alone a moment after the deed: bright gold discs struck together, each
  with a clear note, a shimmer and a glint over it, tumbling loosely upwards
  to a last few that ring clear. There are seven sizes, from 1, 2, 5, 12, 35,
  100 and 250 coin: a single coin rings once and is gone in a third of a
  second; a couple, a few and a handful jingle; a purse, a trove and a hoard
  come down in a cascade, a hoard's some thirty coins over a second and a
  half. Each has more coins in it than the one before and is longer,
  brighter and a little louder, and within a size more is louder still, up
  to 1,000 coin, so more never sounds like less. A hoard stays under the
  level-up's bell, and its peaks well under a blow's. What several enemies slain at once pay is heard
  as one find, as big as all of it together. `--sounds` writes each and
  `coins.wav`, every size in turn and then coin as play pays it. These
  sounds have been measured and tested but not yet listened to by anyone.
- **(proposed)** **A blow is heard as what struck and what was struck.**
  Over the sound of flesh, bone or armour lies the weapon's own bite: an
  edge, an axe's head, a weight, a point or a fist. Each step of a chain is
  4.5% higher than the last, and a finisher or a heavy lower and louder. A
  heavy held back creaks as it is drawn. The blow that kills has a sound
  over it, lower and louder for an elite and more so for a boss, smaller for
  what comes in packs, once a tick however many fall, and never for poison.
  Under a loud sound the beds dip to 65% at the least, over 0.06 s, and are
  back within 0.7 s.
- **(proposed)** **Creatures are heard in pain and on their feet.** Each kind
  has its own cry when struck, no more than one in 0.65 s from the same
  creature (1.2 s from a boss), and none where its death or its stagger
  speaks for it. The feet of those walking nearest are heard, as bone,
  claws, boots, a patter or a giant's tread, and louder than the player's
  own close by.
- **(proposed)** **The player's body is heard.** Footsteps are of what the
  floor is laid with: stone, boards, grit in the caves and in ruined rooms,
  cinder in the burning deep, cobbles in [Town]; a sprint's are louder and a
  little higher. Plate and mail on the chest shift at every step and leather
  at every other, all louder in a dodge. Below 30% health the heart beats,
  every 1.15 s falling to 0.65 s near death, until health is back.
- **The player's voice is their race's**: the cry of being hurt and of dying,
  a War Cry and the breaths drawn. A Gnome's is 35% higher than a Human's, a
  Goblin's 25% and an Elf's 10%, and an Orc's 22% lower. A Skeleton has no
  throat to cry out with: hurt or slain, they rattle as the dungeon's
  skeletons do, but lower than any of those.
- **(proposed)** **Things handled, and finds.** A thing taken, put on, let
  fall or traded is heard as what it is made of: plate, mail, leather,
  cloth, a blade, wood, a jewel or glass. The pack opens and shuts with a
  sound, and on every screen the choice moving and something chosen are
  heard, short and dark, and dry: what is on a screen has no echo. A rare,
  epic or legendary thing laid on the floor lands with a sound 0.35 s after
  the deed, each longer and deeper than the one before; it is heard from
  the way it lies, and nearer than it is. A legendary lands like a great
  bell and opens into a chord with a shimmer over it. `--sounds` writes
  each. Everything in these four has been measured and tested but not yet
  listened to by anyone.
- **A boss is heard to be one.** Whatever has a throat among the bosses and
  sub-bosses speaks with more than one: a second a hair off the first, and
  another far down in the chest, the whole of it fluttering some fifty times
  a second where it is loudest, which an ear takes for a threat. They draw
  breath, open slowly and hold, all but the Broodmother, who screeches at
  once. The Guardian has no throat and is all mass and grinding stone, nor
  has the Slag Golem, which is a furnace's bellows, grate and iron; the
  Abbot is a choir of the dead and never roars. A
  sub-boss seeing the player is 3 dB over anything ordinary doing the same
  and a boss 5, and what they do before a plain blow is 1 dB over any lesser
  tell. No cry, tell or mutter of theirs is shared with a lesser enemy.
  These sounds have been measured and tested but not yet listened to.
- **Enemies show and sound what they are about to do.** Before a blow an
  enemy draws back, its weapon or claws raised high, with a tell in its own
  voice. Gathering itself to charge (section 4.4) it does the opposite: it
  goes low and raises nothing, gathering for the first third of the brace
  and set by the time its facing locks. A ghoul drops flat and crouches,
  quivering, its claws swept back, then leaps stretched out with its claws
  reaching and comes down skidding. The sub-boss rears and roars with its
  arms flung wide, then lowers its head and shoulder and paws the stone,
  and charges bent double behind them. The boss turns side on and draws its
  greatsword back low at its hip, point ahead, its left hand marking its
  prey, then lunges with the blade thrust out level. The brace is heard
  above any tell, so a player looking elsewhere knows what is coming: the
  ghoul's hiss rising into a shriek, the sub-boss's roar, the boss's breath
  drawn in its helm and turning to a growl under steel scraping on stone.
  Setting off is a rush of air and feet, a wall that stops a charge a body slammed into stone, and a
  ghoul springing aside from a shot a scrabble of claws. An enemy running
  down a player who stands off strides longer, pumps its arms and leans
  into it; the ghoul's lope is already its run. A boss that lets the player
  go (section 4.4) grumbles as it does when it has nobody in mind, but louder
  than a tell, and runs for home. There it stands bowed over itself, its
  breath coming hard, and draws itself up as its health comes back, which its
  health bar shows to a player who looks at it. `--pose` pictures each
  (`gather`, `brace`, `charge`, `run`).
- **(proposed)** **Shut doors, levers and traps are seen and heard**
  (section 4.1e).
  - *Seen*: a gate is dark boards bound, crossed and studded in iron, with
    nothing on it to take hold of. A barred door is plain old boards on the
    side that will not open, and on the other a stout bar across them in two
    iron brackets. Each leaf swings back into its doorway and stays there. A
    lever is an iron plate on the wall with an arm standing up from it, its
    pivot at 0.62 of a tile, that comes down as it is pulled and stays down.
    A plate is one whole slab standing a little proud of the paving in a
    dark joint, toned to the floor of its stratum; pressed, it lies at
    about a third of that height. A slit is an iron plate in the wall at
    the height the darts fly. Past the fog none of it is drawn.
  - *Grit and dust*: grit falls from over a door as it moves, and dust is
    kicked up at its foot as it stirs and as it comes to rest. Grit jumps
    from the joint of a plate that drops, old dust blows out of the slit
    ahead of each dart, and a dart that meets a wall chips it and strikes a
    spark.
  - *Heard*: a lever clanks where it is, and a bar comes off where its door
    is. A gate grinds open from the way it lies, and is heard for as far off
    as it is only up to 4 tiles: past that at 15% of the rest of the way,
    and up to twice as loud from 8 tiles on, so that it carries across a
    floor and says which way to go and look. It is duller with a wall
    between. A door that will not open is shoved and rattles in its frame.
    A plate clicks as it goes down, stone on stone with a hollow under it,
    which is the warning there is, and comes up armed with a short rub and
    a dull catch that cannot be taken for it; each dart is heard leaving
    the slit, a tight snap and a thin whistle, and again as it strikes a
    body or a wall. All of these are sounds of their own (nine of them),
    and `--sounds` writes each and a `hazards.wav` of them together. They
    have been measured and tested but not yet listened to by anyone.
- **(proposed)** **Spike plates, flame jets and gas vents are seen and
  heard**, each told from the others and from a dart trap's plate by what is
  done to its slab.
  - *Seen*: a spike plate is bored through nine times and bloodied, and iron
    0.55 of a tile high stands up out of it. A flame plate is burnt black
    round its edge; its fire is a tongue straight out of an iron nozzle in
    the wall, with soot above it, at the height the darts fly, and it throws
    one light. A gas vent is an iron grate in stone stained yellow; its gas is
    a low yellow-green cloud that swells out of the grate in about a second,
    ends where it stops hurting, can be seen through from inside and out, and
    thins away over its last second and a half.
  - *Heard*: spikes come up with a short shriek of iron in stone and a slam
    under it, and are left shivering. A jet lights with a whoomph, fullest at
    once, and roars for 1.2 s. A vent's grate jumps and the gas hisses out
    from hard to nothing for nearly two seconds. Gas going up is one wide
    thump with fire rolling after it, the loudest of them and still under a
    boss's slam. None of the air or fire in them swells.
  - A wall torch put out is left on its bracket with its head charred, and
    goes with a short wet hiss.
- **(proposed)** **Enchants are heard**, by the player alone, when they do
  their work (section 4.5), each a small sound set down by the footsteps,
  well under the blow, the parry or the death cry it rides on: a thin steel
  ring rising for Riposte, a dry splintering rasp for Thorns, a deep knock
  under an Ambush, a ratchet wound tight when Flurry's count is full, a
  breath drawn in for stamina given back (Slipstream and Reaver alike), a
  soft tone drawn upwards for Siphoning's mana, and a coin flicked and
  caught for Plunder. A Feint borrows Riposte's ring and Resolve the
  ratchet, each a tenth lower and slower; Practised borrows the ring a
  little higher, Brittle the rasp a little higher as a chilled footing
  gives way, and Bracing the breath a little lower, before the swallow.
  Rimed has the shimmer of a Powersurge, higher and softer, as the frost
  takes hold. What answers a kill waits for its
  death cry to begin, and a kill that gives coin, stamina and mana at once
  is heard as three small sounds one after another. Each is heard once a
  tick however many did it, and so are two that share a sound. Contagion
  adds nothing to the sound of the poison or the mark taking hold, nor
  Rending to the blood's. The steady enchants (Leeching, Cruel, Defiant,
  Pack and the like) make no sound, but are seen (Magic shows, below).
- **(proposed)** **The skills are heard**, each in a synthesised voice of
  its own (section 4.6). Whirl is a long round whoosh that starts with
  the skill and is paced by the weapon in hand to be loudest as the blow
  lands, its blows through a pack heard a little further apart than a
  plain swing's. War Cry is a deep breath drawn in as it starts and the
  player's own bellow as it lands, rough and open, and a pack it throws
  off its feet answers a moment later. Volley is the bow's own draw and
  then one thick release of three strings let go a hair apart. Piercing
  Shot is a longer, tighter draw and a harder, sharper release. Nova is a
  quick gathering rise, cut off as it bursts, then a bolt's burst made
  bigger and colder, smaller from a wand. Blink is the air snapping shut.
  A skill refused because it is not ready or wants another weapon gives a
  soft refusal; one refused for want of stamina or mana gives only the
  bar's own sound. In any tick, a pack staggered or felled at once is
  heard as three at most, one after another and the later ones softer, so
  a Whirl or a Nova among five neither clips nor rattles; one alone sounds
  as it always did. `--sounds` writes each new sound and `skills.wav`, the
  six used among a pack of five. These sounds have been measured and
  tested but not yet listened to by anyone.
- **(proposed)** **The later classes' skills are heard** the same way,
  twenty-six sounds of their own, the player's unless said otherwise.
  Palm Strike is a hard breath and the arm going out, fullest as the blow
  lands, then a flat crack where it struck, and a slam a body met with
  stone, heard where it happens. Iron Body is a low breath drawn, iron
  settling as it comes up, and the breath let go as it ends; the force it
  held goes out as a deep knock under the blow, louder and lower the more
  there was. Master Stroke with steel is one sure whistle paced to the
  weapon; with a bow, a staff or a wand it draws or gathers as ever, only
  quicker, and looses harder. Second Nature is a small tone coming up to
  its note, and the same note let down when its time is up. Death Mark is
  a cold whisper and then a dull toll at the one marked. Unbind is bones
  shaken, the hold let go, and at each of the raised bones flying apart
  on a sour breath, a hair after one another, with what they caught heard
  softer under them; three of them together stay under the bell of a new
  level. Lunge is cloth and feet and then the thrust and a stamp. En
  Garde is steel brought up with a scrape and a small ring; its answer a
  bright thrust just after the parry's own ring, and what it struck after
  that; a second passed with nothing turned is a sleeve let down. A
  Shadowstep is a soft rush and a muffled foot, darker and quieter than a
  Blink, and its moment lapsing a fold of cloth. Coup de Grace is the
  blade's own swing, a wet stab and twist where it goes in, and the
  poison coming out as a sour hiss, louder the stronger it was. A skill
  with no one to be done to gives the soft refusal. `--sounds` writes
  `later_skills.wav`, all ten in order. None of these has been listened
  to by anyone yet either.
- **A rest is seen and heard** (section 4.2a). The eyes close over 0.6 s,
  the dungeon going nearly black, and the view sinks as the player sits
  down (0.38 of a tile); both come back over the last 0.6 s, and "Resting"
  or "Sleeping" stands in the middle of the dark, coming and going with
  the eyes. Neither map can be opened meanwhile. Six sounds, all the
  player's own and none from anywhere in the world: sitting down to a
  short rest is cloth, a creaking belt, a seat taken on stone, a buckle
  knocking twice and one long breath let out (1.9 s); lying down to a long
  one is straps off, a pack set down and settling, and breath slowing into
  sleep (3.7 s), each done before the player is up. Getting up is a breath
  drawn in over a warm tone rising a fifth, and from a long rest a deeper
  breath with a note, its fifth and its octave coming in one after
  another: no bell, and well under the new level's. A buff wearing off is
  a small soft tone sinking, lower and longer for Well Rested, quieter
  than a blow. A rest refused is the quiet deny. The player is told in
  words what the rest gave ("Rested  all attributes 10% higher for 5
  minutes") and when a buff is over ("Well Rested wears off: you are
  Rested still").
- **An altar is seen and heard** (section 4.1f). Its fire crackles from where
  it stands as a wall torch does, and lets an ember go more often. Turning to
  it is a hand on cold stone, and low voices answering out of the block. A
  bargain is struck with an iron weight let down on it and one grave toll,
  with all of a Purse's coin pouring out over that, and the Bell is a
  tower's, slow and loud. A spent altar is dark and silent.
- **A Second Grave is heard** (section 4.5). As it gets the player up there is
  a lid shut, earth straining under a breath dragged in, and then it breaks
  and notes open upwards out of it: louder than the blow that killed them.
- **(proposed)** **The flintlock is seen and heard.** It comes up into the
  free hand as it fires, kicks hard, and goes back under the coat within
  half a second or so; a torch in that hand is out of view meanwhile, though
  its light stays. It is the biggest thing a hand can do and looks it: a torn
  star of fire off the muzzle and a smaller flame up out of the pan, gone in
  an eighth of a second; a light that fills the room and falls at once to
  embers; burning grains thrown down the hall; and a cloud of powder smoke
  that rolls off to the pistol's side and thins over a couple of seconds,
  never over the middle of the view. The bullet is a thin hot streak that
  knocks chips, sparks and dust off the wall it strikes, and sparks off
  whoever it hits. The pan spits, the charge cracks, and after a breath of
  nothing comes a low boom that rolls on for a third of a second and runs off
  down the halls: the loudest sound there is, and the most of it in the room.
  Two small iron clicks say it is loaded again, and a press while it is not
  gives the soft refusal of a skill that is not ready.
- **(proposed)** **Magic is seen in the hand.** A weapon that carries an
  enchant shimmers there, in that enchant's own colour of light
  (`Enchant::light`: blood for Leeching, frost for Siphoning,
  old gold for Plunder, and so on). Two things, both faint, since the
  weapon is an arm's length from the eye for the whole of the game. A
  wash of the colour lies over the whole weapon, breathing slowly: a
  tinge on the steel, seen in the dark and all but lost in torchlight,
  that leaves the weapon its own paint. And now and then a glint runs its
  length from the hand to the tip, a soft band of the colour about a
  fourteenth of the weapon wide, taking 0.9 seconds over it; then nothing
  for some seconds. A weapon of one enchant glints every 4.6 seconds, of
  two every 3.8 and of three every 3.1, each glint in the colour of the
  next of its enchants in turn, and the wash turns from one to the next
  every six seconds. Both lie on the weapon's own surface and nowhere
  else: they are strongest on its steel and weak on wood and leather,
  throw no light on anything, and a plain weapon has neither. A staff or
  a wand gathers a bolt's cold light at its head through the windup of a
  cast, faster as it goes, and it is gone as the bolt leaves. `--clock`
  pictures the world with its clock at a given second in a
  `--screenshot`, to catch a glint part way along.
- **(proposed)** **The skills are seen in the hand.** While a skill is
  under way the held weapon shows it in place of a swing. Whirl draws the
  weapon far back to the right and sweeps it across the whole view and on
  round out of sight to the left, and the view itself never turns. War
  Cry throws whatever is held out wide and up, shaking with the bellow,
  and the view shudders, strongest as the bellow comes. Volley is drawn
  with the bow canted far over and three arrows on the string; Piercing
  Shot drawn upright, tighter to the eye and harder. A crossbow holds its
  Volley low and flat, the quarrel fanning out into three, and its Piercing
  Shot tight under the eye, and is spanned again after either. Nova raises the staff
  or wand high as it gathers and brings it down hard as it bursts. Blink
  dips the hand. In the world, a Nova throws a cold burst of light bigger
  than a bolt's, with a ring going out along the ground to the blast's
  edge, and a Blink leaves a small flash where the mage was and where they
  now stand. `--pose` with a skill's name (`--pose whirl`, `--pose
  war-cry`) and `--swing` pictures the held weapon that far through the
  skill in a `--screenshot`.
- **(proposed)** **The later classes' skills are seen.** In the hand: a
  Palm Strike draws whatever is held in to the hip and drives it straight
  out, a staff's foot first; Iron Body draws it in close across the chest
  and holds it there. A Master Stroke with steel is the weapon's own
  heavy, and with a bow, a staff or a wand its own shot, drawn in close to
  the eye and kicking as it goes; Second Nature brings the weapon up
  before the face as in salute. A Death Mark runs it straight out at the
  one marked, head tipped down onto them; an Unbind hauls it up high and
  snatches it down. A Lunge runs the arm out long behind the point; En
  Garde brings the blade up across the view and holds it, and thrusts if
  it answers. A Shadowstep dips and turns the hand; a Coup de Grace is
  drawn back to the hip, driven in to the hilt and turned there. Bare
  hands show none of it, as they show no blow. In the world:
  - **A Death Mark** hangs over the head of the one marked: three thin
    slivers of deep green meeting in a point just above it, turning
    slowly, with a faint green light under them, and the body gone grey,
    dim and cold, which is neither poison's brighter, warmer green nor the
    glow of the raised. It drops into place with a small green light and
    a few motes, sheds a mote or two a second, fades over its last 2 s
    and is gone the moment its bearer falls.
  - **An Unbind** bursts each of the raised in a green flash, with two
    rings of green motes that run out to the burst's edge, one at the
    belly and one sinking to the floor, and a scatter of what the body
    was made of.
  - **A slam** after a Palm Strike throws a ring of brown dust along the
    floor and dust off the body, and chips off the wall if it was a wall;
    **the force Iron Body held** flies off the enemy struck as dull
    copper streaks, more the more there was.
  - **A Shadowstep** leaves near-black scraps with no light in them where
    the Rogue was, and a few low to either side where they arrive, the
    enemy's back left clear; one that fails shows nothing.
  - **A Coup de Grace** brings the poison out towards the player as a
    gout of green drops, more the stronger it was, in a dull yellow-green
    light. **En Garde's answer** strikes sparks off the enemy's near
    side, or a little dust from a bare hand.
  A Lunge, a Master Stroke and Second Nature show nothing in the world
  beyond the hand.
- **[Town] has a sky.** A fine night: near black overhead paling to a
  grey-blue horizon, a scatter of fixed stars that thin out low down, and
  a moon over the lane to the south with a soft ring of light round it.
  A little thin cloud drifts slowly across in torn streaks, some
  minutes for one to pass the moon: it hides the stars behind it, shows pale
  near the moon and dims the moon a little as it passes, never hiding
  it, and thins to nothing at the horizon. The moon's light is cool, falls
  fullest on what faces it (the ground and the roofs more than the
  walls), reaches round to what is turned from it, and casts no shadows.
  With the ambient it is enough to see the far side of the square and to
  tell a roof from the sky, never enough to dull a fire. The dungeon has
  no sky and is drawn as before.
- **Particles.** Blows, spells and breakage throw up small flecks that fly,
  fall and are gone. Flesh struck bleeds, along the blow and by how much of
  its health the blow took, and twice as much when it kills. A drop that
  lands leaves a splat on the floor or on the wall it meets (not on a door,
  nor over a torch or a lever), and the larger ones on dressed stone run
  down it. A body with blood in it leaves a pool, however it died, that
  spreads for 1.5 seconds: about a tile across for a ghoul, less for a rat,
  more for a troll. One that bleeds leaves a trail of drops. All of this
  stays until the player leaves the floor; past 900 marks the oldest shrink
  away to make room, and one on a secret door goes as it opens. What an enemy sheds is in its row (section
  4.4): blood, bone chips (the skeleton), ichor (the bloat, and a ring of
  it as it bursts, both of which mark the floor as blood does), stone chips (the Tomb Guardian) or cold wisps (the Bone
  Abbot). The player's own blood falls ahead of them, low in the view. A
  block, a parry or a melee weapon that meets only a wall throws sparks; a
  smashed barrel splinters, an urn sheds clay; an arrow chips the wall it
  strikes; a magic bolt leaves a trail and bursts; a dodge, a charge, a
  sidestep, a crash, a slam and a boss turning for home raise dust; a secret
  door lets grit fall, and so does a gate or a barred door as it swings.
  Motes rise at a new level, at a potion drunk (in its colour) and off an
  open portal. Unasked, a torch lets an ember fall now and then and a few
  motes of dust hang in its light, and epic and legendary loot on the floor
  glints. They are for the eye alone: they roll dice of their own, no save
  keeps them, and the fight never reads them. There are never more than
  512 in the air and 1000 marks, none is thrown beyond 12 tiles or behind a wall, and they hold still
  while the dungeon is paused. The art direction (`docs/ART.md` 2.4) says
  how little is enough.
- **(proposed)** **Magic shows** as it is done: a few small glowing motes in
  its own colour, for an enchant the colour of its light
  (`Enchant::light`), each gone in about half a second.
  - *What a blow did* comes off the enemy it was done to: five motes for a
    Riposte or an Ambush, four as Flurry's count fills, three as Thorns
    bite an attacker back, as a blow dodged costs its dealer some footing
    (Feint), as frost takes hold of whoever struck (Rimed) and as one enemy
    catches another's Contagion, beside the motes of the poison or the mark.
    Rending has none but the blood's own. The steady enchants let go a mote or two off a
    blow they had a hand in: Cruel on the staggered, Giant-slayer on elites
    and bosses, Berserk from half its full share, Steady at its full
    share (for a shot, as it is loosed), Defiant while a Ward holds, Brittle
    as it breaks a chilled enemy's footing, and Pack off an ally's blow.
  - *What it gave back* is drawn in to the player, low in the view, from
    whoever it was won from: a mote or two of Leeching while there is health
    to mend, and three each for a kill's stamina (Reaver), mana (Siphoning)
    and coin (Plunder), a tenth of a second and a hand's breadth apart as
    they are heard. A Powersurge's kill draws in four of its violet.
    Three of Resolve's come in off whoever's blow was blocked, and three to
    the player for a skill used (Practised) and a potion drunk (Bracing).
    Slipstream's four stream by low, against the dash.
  - *What stands*: Vigil lets a mote rise low before the player every other
    second while it mends them; a secret door a sight elixir has shown
    glimmers in the elixir's green for as long as the elixir lasts; and an
    enchanted thing on the floor lets go a mote every two or three seconds
    in the light of one of its enchants, beside the glints of an epic or a
    legendary.
  - *What enemies do*: the Bone Abbot gathers cold motes before a fan of
    bolts, pale light comes up out of the floor round it as it calls, and
    the dead it calls come up in that light. (A staff or wand in an enemy's
    hand has its gathering light already.) A boss mending at home (section
    4.4) lets motes rise from about its body in Vigil's green, about 14 a
    second, and 8 at once as it is whole again.
  - Each enchant is seen once a tick, on whoever of those it touched is most
    nearly ahead, however many it touched. Modifiers show nothing: they
    always count, so there is no moment to light.
- **The player's light is what they equip.** A torch held in the off hand
  lights the dark round the player, and a lantern at the belt a bit more,
  with both hands free (section 4.5). With neither, the dungeon is lit by
  its wall torches and a faint ambient, nothing else. `--light torch` or
  `--light lantern` on the command line starts with one equipped, whatever
  was in its way put in the pack.
  - The torch's light is warm and wavers, a pool about three tiles across
    (strength 1.35, gone at 4.6 tiles); the lantern's is a shade paler,
    steady, and reaches about a tile further (1.65, gone at 5.8). Both are
    weaker than a torch on a wall (3.7, gone at 5.9). With both equipped
    only the lantern's counts. A held torch is seen burning low on the left
    of the view; a lantern at the belt is out of sight.
  - **The dungeon is dark.** The ambient is very faint: without a fire near,
    a wall across a room is only just told from the dark, and a creature is
    a dim shape. No corridor has a wall torch, and about two rooms in five
    have none either; the room the player arrives in and a boss's or a
    sub-boss's room always do. The art direction (`docs/ART.md` 2.4) holds
    the look.
- HUD: health, stamina and mana bars with a slim experience bar under
  them and the level beside ("LV 3"), equipped weapon, floor depth.
  Experience just gained shows by the bars for a moment ("+12 XP"). A new
  level is written across the view ("LEVEL 3") for four seconds and rung
  in by a low bronze bell, and while there are attribute points to spend
  the HUD says so ("I  SPEND 3 POINTS"). A trait that keeps a count has a
  small gauge over the level: what is counted ("RAGE", "KILLS", "SURGE",
  "IRON", or "SHOT" for a flintlock, filling as it reloads, with the seconds
  left),
  a slim bar in a colour of its own and the count, brighter while it is at
  work, with the key beside it ("R") when it can be loosed. Loosing the
  rage is heard as a rush of blood, too little rage as a dull beat, and
  each Powersurge kill as a small shimmer. **(proposed)** Each trained
  skill has a small iron-framed well at the bottom of the screen, right of
  the belt past the room the belt keeps for the sight elixir's mark, in key
  order, with the skill's sigil in it and its key's letter over it as the
  belt numbers its cells. Ready, the picture is in full colour. Cooling
  down, it is dimmed, a shade lies over the part not yet back and drains
  away from the top as it comes back, and the whole seconds left stand in
  the middle. Unable to start for want of stamina, mana or the right thing
  in hand, it is dimmed. Under way, the well is lit in brass. The letter
  is plain while the skill can be had and barely there while it cools
  down or cannot start. A skill not trained has no well, so a character
  with none sees nothing there. While what a skill left behind it is
  still running, its well's edge stays lit in brass, a word stands over
  its key's letter with the time left under it as a rest's buff shows it
  ("0:04"), and a thin brass bar along the foot of the well runs out with
  that time: IRON for Iron Body's 4 s and then FORCE, in copper, while
  what it kept off is still held, with a second, thinner copper bar over
  the first as full as the force is of the most it can be; FREE for
  Second Nature's 8 s; UNSEEN for a Shadowstep's moment; GUARD while En
  Garde's blade is up. The full map, open, may cover the word and the
  time, never the bars or the lit edge. The two rests (section 4.2a) have a small
  iron well each in the bottom right corner, level with the skill wells,
  T and B over them: a low fire for the short rest and a moon and star
  for the long, in full while the rest is still to be had here and a dark
  shape of it once it is spent, and in [Town], where there is none. A
  well's edge is lit in brass while its key is held, and the rest's name
  stands over a bar filling to where it begins, bottom centre between the
  prompt and the belt. Over the wells, while a buff counts, are its
  picture, its name and its time left ("Well Rested", "8:12"), Well Rested
  in bright brass and Rested in duller amber. Left of the wells, while a
  bargain struck at an altar is in force, is a small box with the bargains'
  sigil in it, and over it how many there are if there is more than one. In
  the inventory a line under the header says the same ("Well Rested
  +20% attributes",
  "8:12 left"), each raised total is in the buff's colour, and the small
  figures under it end with what the rest adds ("15 +3"); the character
  screen has the same line in its header, and every number the rest has
  moved in the buff's colour. The coin held
  shows small under the minimap, or the side map when that is up; coin just gained shows under it in old
  brass ("+12") and coin just spent dimmer ("-40"), fading as the
  experience gain does. In [Town] the floor depth reads "Town".
  Screens: inventory, character, pause, death, an altar's card, and in
  [Town] the merchant's and the trainer's; before a run, the characters
  screen, the leaderboard, the race screen and the class screen (sections 4.7 and 4.6),
  which have the picture to themselves but for the card that tells
  of a newer release (section 4.11).
  In a window under 1280 x 720 the inventory, character, race and
  class screens are shrunk to fit it. Everything else over the view is shrunk only in a
  window under the least it is laid out at: 760 x 520 for the HUD, the map
  and the death screen, 800 x 480 for an altar's card, 800 x 400 for the
  characters screen and the leaderboard, 640 x 348 for the trainer's, the
  panel for the pause screen, and 906 x 542, 790 x 600 or 674 x 658 for the merchant's, whichever
  shrinks it least.
  The death
  screen says the level reached, the race and the class ("Level 4 Orc
  Barbarian") and the coin that passes on, and Enter on
  it leads to the race screen. Over a character made without permadeath
  (section 4.1a) it says "You fell" in place of "You died" and the coin lost
  in place of the coin that passes on, and Enter on it wakes them in
  [Town]. The screens letter their text as the HUD
  does (art direction 2.7).
- **The merchant's screen** has two tabs on the left, each with how many it
  holds: "For sale", the merchant's goods, which it opens on, and "Buyback",
  what the player has sold there this visit (section 4.5). A row each: the
  item in its rarity's colour, a line about it, and the price, in red with
  what the purse is short by when it cannot cover it.
  The list scrolls, by the mouse wheel too. On the right are the pack and
  the belt, and the worn gear, which is not for sale until it is taken off.
  The purse is in the header. The item selected or under the mouse, goods or the player's own,
  shows the inventory's card beside it (section 4.5) with all there is to
  know of it and how gear compares with what is worn; it goes away when the
  mouse is off everything. The status bar names the item and its price: the
  asking price for goods, what was paid for a thing sold, what the merchant
  pays for the player's own. Arrows or WASD move within a side and cross at
  its edge, Space crosses at any time, Tab goes to the other tab, as a click
  on it does, and Enter or E buys or sells; with the mouse a click selects
  and a second click, or a right click, buys or sells. **The jeweller's screen** is the same one
  with the jeweller's goods and prices, headed "Jeweller";
  what the jeweller will not take says so where its price would be. **The black market's screen** is the same one again, headed
  "Black Market"; the card of an unidentified piece says what sort of thing
  it is and that the rest shows once it is bought.
- **The trainer's screen** lists everything the class can learn, in order,
  a row each: its sigil, its name and what it does, whether it is learned,
  ready to train or locked, the level it needs and its price. **(proposed)**
  A skill's row carries a small "Skill" tag and its key in a box after its
  name, and says what it costs to use, its cooldown as this character's
  Wisdom has it, to the half second, and what it needs in hand if
  anything: "30 stamina", "8.5 s cooldown", "needs a melee weapon", dotted
  apart. On a narrower window these go to the line under the name, and
  on the narrowest the cooldown is shortened to "8.5 s". The status bar
  names it a skill with its key ("Skill, key Z") and gives what it does
  with the same facts. Up and Down choose, Enter or E trains; the mouse
  works as at the merchant's.
- **The character screen** is three pages, Stats, Perks and Bonuses, which
  with the inventory stand under one strip of tabs, at the same place on all
  four. Tab goes on to the next, round and round, and a click on a tab to
  that one. C puts up whichever of the three was last looked at, in play and
  in [Town] alike, with the same thing chosen; I puts up the inventory from
  any; and C, or I in the inventory, Escape or the close button takes them
  down. M puts the full map up in their place. While one is up the dungeon
  stands still and the mouse is free, and an item being moved when the page
  is turned is let go in the cell it never left. **(proposed)** Each page is
  made of the inventory's pieces, two plates of leather on its boards: a
  list on the left, and on the right all there is to say of one thing in it,
  in the body lettering.
  - **Stats**: all twenty numbers in two columns under their headings
    (section 4.6), the figure at the right. What
    comes back a second, attack time, skill wait, pace, experience and coin
    are green when they are better than plain and red when they are worse.
    On the right the figure again, what it is, "Made up of" and "Works on".
  - **Perks**: in one column the skills, what is learned, and the trait and
    the passive; in the other what is ready to train, with its price, what
    comes later, with its level, and what is closed by the other of its pair
    having been learned. On the right what it does, for a skill its key, its
    cost, its cooldown and what it needs in hand, for one of a pair what the
    other does, and for a trait what it gives, what it costs in red and
    where its count stands.
  - **Bonuses**: a row each, with a mark, its name, and
    where it comes from at the right. The mark is the sigil of a trait, a
    relic, a bargain, a race, a passive, a perk or a skill, the picture of a
    piece of gear, a glint for
    an enchant, and the fire or the moon for a rest. A piece's name is in
    its rarity's colour, and a relic's in its own. One that is idle is
    dimmed, its mark a dark shape, and says so. The list scrolls, by the wheel or its two buttons. On the
    right where it comes from, why it is idle if it is, "Gives",
    "Works on", and "Feeds" for any number it moves that "Works on" has not
    already named.
  - What helps is green and what costs is red. A long list on the right
    is set smaller, all of it alike, and if it still does not fit, says how
    many more there are.
  - Up and Down (or W and S) go through a list, Left and Right (A and D)
    across to what lies level in the other column. A click chooses. Pointing
    at a row only shows what there is to say of it, for as long as the mouse
    is on it, and a mouse at rest leaves the page to the keys. The mouse wheel
    scrolls the bonuses, three rows a notch; a touchpad's scrolling counts
    as parts of a notch.
  - `--character` with `--screenshot` pictures it, on the page `--page` names.
- **Sigils.** Every perk, every skill, every trait, every race and the Mage's passive
  has a small picture of its own, all relics share one and all bargains
  another, and each is carved and lit in code at startup (a
  stretched hide for Thick Hide, a winged boot for Fleet Foot, a ring bursting
  outward for Nova, a stroke of lightning for Powersurge). The class emblems
  and the signs on the info tiles and of the two rests are made the same way. The trainer's rows and the
  inventory's character sheet show it beside the name: in its own colours once
  the perk can be had, a dim silhouette while it is locked. The character
  screen lists only what is trained, and there the silhouette is for what is
  idle. A skill's is
  the picture in its well on the HUD as well, and a race's is its emblem on
  the race screen.
- The window carries the game's own mark in its title bar and on the
  taskbar: a torch burning in the dark, framed in brass. The program file
  carries the same mark, for Explorer and shortcuts: `icon/soulink.ico`, by
  way of `icon/soulink.res`, which is made ahead. If the picture changes,
  write it out with `cargo test -p game the_icon_as_a_picture -- --ignored`,
  make the `.ico` of it again (16, 32, 48, 64 and 256 pixels), then the
  `.res`, with
  `rc.exe /fo soulink.res soulink.rc` in `icon/`.
- Map: a minimap on the HUD, and on M a side map, then a full map, then
  neither; Escape closes either. All show only what the player has explored.
  The side map is the whole floor laid over the right of the view in the
  minimap's place, see-through (its floors and walls less than half solid,
  its marks more, the player's mark wholly), with no frame. It takes a
  quarter of the screen's width at most, clear of the middle and of the rest
  of the HUD, and the purse goes under it. It stays up from floor to floor
  and comes back when a screen that took its place closes; the full map does
  not. A rest or a death closes either. Under the full map, which hides what
  it would be used on, the use key does nothing and is not prompted for; what
  just happened ("The pack is full") is told over the map, on a dark plate at
  its foot. An open portal shows as a ring and
  each of the townsfolk as a dot. **(proposed)** A gate or a barred door still shut is
  marked in rust, redder and darker than the bronze of a door that is open;
  a lever is a dot of worn iron against its wall, dull once it is pulled;
  and a trap the player knows of is a small cross in dried-blood red where
  its slab lies, so that the side it leaves clear shows. An altar is a slab on
  its foot in the purple of old blood, duller once it is spent. A secret
  door not yet found is drawn as wall.

### 4.9 Pause and settings
- Escape puts up the pause screen, unless it is closing the inventory, the
  character screen, a map or an altar's card. Escape again, or Resume,
  takes it down; Main menu leaves the run for the list of characters;
  Quit ends the game.
  Both save the run on the way out, and a small line under the rows says so,
  but not over one who has died for good. It comes up with Resume picked,
  wherever the mouse is: only a mouse that moves picks a row.
  The run's seed is written small in the top left corner while the screen
  is up ("SEED 7"), a little see-through: what to give `--seed` to walk
  the same dungeon again. The game's version is beside it.
- **Settings on the characters screen** (section 4.7) puts up the same
  screen, headed Settings, with Back in the place of Resume and Main menu;
  Escape goes back too. What is changed there is kept in the same way.
  While it is up the dungeon stands still (nothing ticks) and the mouse is
  free. The click that closes it never reaches the fight.
- **Going to another window pauses.** When the game's window loses the focus
  (Alt+Tab, a click on another window or monitor, minimising it), or opens
  without it, the pause screen goes up over a run being played: in the
  dungeon or [Town], under a map, on a rest, and in the fade between
  floors. A screen that has stopped the dungeon already (the inventory, the
  character screen, one of the townsfolk's, an altar's card, or the pause
  screen itself), the menus before a run and the death screen stay as they
  are. Coming back does not resume: the player does, as after Escape. The click that brings the
  window back does nothing else, on any screen or menu.
- From the top: Resume, the settings, Main menu, Quit.
- The settings, each applied at once:
  - **Frame rate**: VSync (the default), 30, 60, 90, 120, 144, 165 or 240
    frames a second, or Unlimited. A number or Unlimited presents without
    vsync. The world ticks 60 times a second whatever it is set to.
  - **Screen lines**: Native (the default), 720, 540, 480 or 360 lines of
    pixels, for the look of a screen of around 2001 (art direction 2.10).
    The world is drawn that many lines tall and as wide as the window's
    shape asks, then stretched over the window: its pixels stay square and
    crisp, and the seams between them are blended over one pixel of the
    screen, so they look even at any size of window. As many lines as the
    window has, or more, looks the same as Native. The HUD, the screens,
    the map and all lettering are drawn over it at the window's own
    sharpness; textures are smoothed as ever and the field of view does
    not change. A fade that dims the world's light goes coarse with the
    world; the darkening laid over the screen does not. At Native the world
    is drawn as it always was.
  - **Fullscreen**: On or Off (the default). On is borderless: the window
    loses its title bar and border and covers the whole of the monitor it
    is on. The display's mode is not changed, so going to another program
    and back (Alt+Tab) is as quick as from a window. Off puts the window
    back as it was. With Screen lines at Native the world is drawn at the
    monitor's own size.
  - **Mouse sensitivity**: 0.20x to 3.00x the default turn rate (0.0025
    radians per unit of mouse motion), in steps of 0.05.
  - **Volume**: master volume, 0 to 100% (default 100%). The slider follows
    loudness rather than raw gain (half way is 10 dB down), and 0% is
    silence. A short sound plays as it moves.
  - **Music**: the music's own volume under the master's, 0 to 100%
    (default 100%), by the same taper, so it can be turned down or off
    without losing the sounds that warn of things. No sound plays as it
    moves: what is heard is the music.
  - **Discord**: On (the default) or Off: whether Discord is told what
    the player is doing (4.10). Off takes the game off their profile at
    once, and On puts it back.
  - **Check for updates**: On (the default) or Off: whether the game looks
    for a newer release when it starts (4.11). It counts from the next
    start.
- F11 or Alt+Enter flips Fullscreen from anywhere, with no need of the
  pause screen: in play, in [Town], and on any screen or menu. Neither
  press reaches the game as anything else, so Alt+Enter does not also take
  the row that is chosen. It is the same setting, and is kept the same way.
- However it starts, in a window or in fullscreen, the window is not shown
  until its first frame is drawn: nothing is seen while the game loads, and
  then the game, at its full size, in front and with the keyboard. It is
  never seen empty (white on Windows), and a game that starts in fullscreen
  is never seen as a window first. Should no frame be drawn within a second
  of loading, it is shown regardless.
- A window opens at 1280 x 720 times the display's scaling, or as much of
  that as leaves it whole on its monitor, clear of the taskbar.
- Mouse: click a row, the arrows of the frame rate, the screen lines,
  Fullscreen, Discord or Check for updates, or a slider, and drag a slider.
  Keyboard: Up and
  Down (or W and S) choose a row, Left and Right (A and D) change it (held,
  a slider keeps going; Left is Off and Right is On for those that are one or
  the other), Enter takes Resume, Main menu or Quit, steps the frame rate or
  the screen lines or flips one that is On or Off, Escape resumes.
- Kept between runs in `settings.cfg`, plain `key = value` lines
  (`fps_cap`, `screen_lines`, `fullscreen`, `mouse_sensitivity`, `volume`,
  `music`, `discord_presence`, `check_for_updates`; the screen lines as `native` or the
  number, the last two and fullscreen as `on` or `off`, read too as true, yes
  or 1 and
  false, no or 0, in any case), in the folder of the executable, on every
  system. Written as each change is made, and a game left in fullscreen
  starts in fullscreen. A missing or broken file is the defaults;
  unknown keys are ignored and values out of range are clamped, and a
  number of screen lines that is not one of the choices is taken to the
  nearest. The headless runs (`--screenshot`, `--map`, `--sounds`,
  `--textures`) neither read nor write it; `--lines` gives a `--screenshot`
  run its number of screen lines.
- With neither `settings.cfg` nor a `saves` folder beside the executable,
  both are copied there at the start from `%APPDATA%\Soulink`, or failing
  that from `%APPDATA%\Dungeon Engine`, where 0.4.0 and older keep them. The
  old ones are left as they were, and the two go separate ways from then on.
  If the saves cannot be copied, the old folder is used where it is, and the
  next start tries again. With no old folder either, and the game's own not
  one that can be written to, nothing is kept, and the game says "The game
  could not be saved".
- The file may also hold `discord_app_id`, a number: a Discord application
  id of the player's own (4.10). It is never shown or changed on a screen,
  and the line is written only while there is one. It must be a whole
  number above zero that fits in 64 bits; anything else is no id at all.

### 4.10 Discord
- The game can tell the Discord running on the same machine what the
  player is doing (Rich Presence), and Discord shows it on their profile
  under the game's name, to whoever the player's own Discord settings let
  see what they play.
- It goes by a Discord application id, which is what names the game there.
  One is built in (`presence::APP_ID`); `discord_app_id` in the player's
  settings file is used in its place.
- Two lines, a clock and a picture:
  - The first says where: "Choosing a character", "Looking over past runs"
    at the leaderboard, with nothing of the runs themselves, or, at the race
    and the class screen alike, "Choosing a class" before a run; "In Town";
    "Trading with the merchant",
    "Learning from the trainer" or "Trading with the jeweller" while their
    screen is up; "Weighing an altar's bargain" while its card is;
    "Layer 2: Floor 3/5" on a floor, with "(sub-boss floor)" or "(boss
    floor)" after it on those; "Died on Layer 2: Floor 3/5" or "Died in Town" while the
    death screen is up.
  - The second says who, by level, trait, race and class: "Lv. 12 Captain
    Skeleton Swashbuckler", or "Lv. 12 Skeleton Swashbuckler" with no
    trait. It is left out at the screens before a run, where nobody is
    being played.
  - The clock counts from when the game was opened and does not start
    again with a floor, a run or a death.
  - The picture is the class's while somebody is being played, dead or
    alive, and the application's own icon at the screens before a run. The
    game sends only the address of `assets/rpc/<class key>.png` in its
    public repository, which Discord fetches, with `?v=` and a checksum of
    the pictures after it. Discord keeps a picture by its address, so a
    redrawn one needs a new address: the checksum is
    `presence::PICTURES_SUM`, which a test holds to the files. Those files
    keep their names and place, since every game already out looks for them
    there.
- Nothing else is sent, and nothing that says who the player is: no
  character or save name, no seed, no path. Discord's answers are read and
  thrown away.
- Told once when the game opens and again whenever either line changes.
  Discord takes five changes in twenty seconds, so one that comes within 4
  seconds of the last waits, and only the latest is sent. What stands is
  said again every 30 seconds, which is how a Discord that was closed and
  opened again is noticed and told afresh.
- The game talks only to Discord's own pipe on the machine
  (`\\.\pipe\discord-ipc-0` to `-9`), never to the network, and on a thread
  of its own, so a Discord that is slow, stuck or not there costs no
  frame. With no Discord running it is looked for every 15 seconds. Turned
  off, or with the game closed, the pipe is hung up, which takes the game
  off the profile.
- An id Discord does not know is reported once on stderr and not tried
  again until the game is next opened. Nothing else is reported.
- The headless runs never open it, nor do the tests.
- `cargo run -p engine --example discord -- <application id>` shows two
  lines on one's own profile for half a minute, to try an id out.
- The socket other systems use is looked for too, but the game is built
  and tried on Windows only (section 6).

### 4.11 Updates
- A released game looks, once as it starts and on a thread of its own, at
  whether the latest release on GitHub is newer than it is. If so a card says
  so in the middle of the characters screen, the leaderboard, the race screen
  or the class screen, whichever is up, with Install (U, or a click) and
  Later (Escape, or a click). With no answer, or nothing newer,
  nothing is said.
- Nothing is fetched or replaced unless the player asks. The card takes no key
  or click in its first half second, Enter does nothing on it, and while it is
  up the screen under it hears neither keys nor mouse.
- While the release is fetched the card shows how much has come, in a bar and
  a percentage, with Hide (Escape, or a click), which does not stop it. If it
  fails the card says why, with Try again (U, or a click) and Later.
- Put away, the card leaves a line at the foot of the screen's panel that
  says the same, the percentage too, and stays away until the next start,
  unless there is something new to say: U gets the release and brings the
  card back up, and so does a fetch that fails. More of it having come does
  not.
- The new program is put in the place of the old one, which is kept beside it
  as `Soulink.exe.old` until the next start; then the game closes and the new
  one starts. There is a program in place at every moment of this, but on a
  disk without hard links (exFAT). Saves and settings are not touched. If
  anything fails the old program stays.
- **Only what is signed is taken.** Each release has a signature made with a
  key kept off GitHub and out of the repository, over the program and its
  version both. The game has the public half (`release/soulink.pub`) and
  checks the whole download before writing any of it. A program from someone
  else is refused, whoever holds the GitHub account, and so is an old release
  under a new number. It never goes to an older version.
- What it looks at first is the signature alone, a few hundred bytes. Nothing
  about the player, their characters or their machine is sent, though GitHub
  sees an address, as any site does. "Check for updates" turned off (4.9), the
  game never uses the network at all.
- Only a build made by `release/package.ps1` does any of this: one made with
  cargo never looks, nor do the headless runs or the tests. `--update out`,
  `getting` or `failed`, with `--race-select`, `--class-select`, `--saves` or
  `--leaderboard` in a `--screenshot`, pictures the card, made up.
- Making a release: `release/package.ps1`, then `release/sign.ps1`, which asks
  for the key's password. The zip, `Soulink.exe` and `Soulink.exe.minisig` go
  on the GitHub release `v<version>`, which must not be marked a pre-release,
  or the game does not see it.

## 5. The engine's job

The engine exists for this one game. It is not a general-purpose engine and has
no editor. It provides:

- A window, input handling (keys, the mouse and its wheel) and a
  fixed-timestep game loop.
- A 3D renderer for grid-based dungeons, enemies, items and UI.
- Audio playback for synthesised sounds.
- Telling Discord what the player is doing, over its pipe on the machine.
- Save and load.

## 6. Tech

- **Language**: Rust (stable toolchain).
- **Platform**: Windows.
- **Graphics**: wgpu (Direct3D 12 on Windows).
- **Borrowed libraries**: thin ones for plumbing only: window and input,
  graphics API, audio output, maths, serialisation, fetching over HTTPS and
  checking signatures.
- **Ours**: renderer, dungeon generator, combat, enemies, loot, character
  growth, saves.

### Layout

| Crate | Kind | Job |
|---|---|---|
| `crates/dungeon` | library | Floor generation. Pure logic, no graphics, fully testable. |
| `crates/engine` | library | Window, input, game loop, renderer, audio, the link to Discord. |
| `crates/game` | binary | The game itself, built on the two above. |

The program's icon is in `icon/`, and `crates/game/build.rs` links it in.

Rules that keep it testable:

- Game logic never depends on the renderer. Anything that decides an outcome
  (generation, combat, loot rolls) runs without a window and has tests.
- All randomness comes from seeded generators, so runs can be reproduced.
- The game can render a frame to an image file and exit, so the look can be
  checked without a person at the keyboard.

### Content tables

Each kind of thing the game is made of is kept as one row in one table, and
everything else that asks about it reads the row. A table is a single
`def()` with an arm for every kind and no catch-all, and a row names every
field, so a new kind without a row, or a new field a row has not been
given, does not compile. Each table's list of its kinds is tested
to hold every one, in the order they are declared. All of it is in
`crates/game/src`.

| Thing | Where | A new one takes |
|---|---|---|
| Enemy | `bestiary.rs`, `EnemyKind::def` | A kind and its row: stats, charge, sidestep, the burst it goes off in when slain, its feats if it has any (a slam, a spell, a summons), the one trick of an ordinary kind that has one (a shield, a skirmish, a lob, a hook), the trophies a boss leaves, whether it takes up weapons, rank (ordinary, sub-boss, boss), share of its rank's spawns in each stratum, the size of its pack if it comes in one (what a kill of it is worth follows from that, `EnemyKind::kill_share`), experience, pay, loot luck, rig, what it sheds when struck and voice. Then the art the row asks for: a rig in `models` (model, joints, body, elite gear), a skin as a row of the texture layers, its sounds. And its arm in each pose in `anim.rs`, which the compiler lists. |
| Class | `classes.rs`, `Class::def` | A kind and its row: name, save word, what it is known for, starting attributes and the two it leans on, the attribute its damage comes from, its weapon, off-hand piece and back pieces, what its bare hands add, the base its starting chest piece is made as, its potions, whether it spends mana, its passive, and the perk numbers of saves from before keys (none for a new class). Then its weapons (a row's `class`), its traits, its perk list in `training.rs` and the enchants that do not suit it, each in its own table, and its emblem and its sigils' pictures in a file of its own under `sigils/`. The class screen's list has room for eleven classes, and the number keys reach the first nine. |
| Race | `races.rs`, `Race::def` | A kind and its row: name, save word, what it is known for, what it adds to the attributes and takes off them (which must come to nothing), its gift, its cost and the dungeon in words, sigil, effects and rules as a trained perk has them, how far off it is noticed, what mending, experience, coin and prices are worth to it, whether it finds secret doors or passes over plates, how high its eyes are, its voice and eight names. A row names only what is not plain. Then the sigil's picture. A test holds it to about a tenth of a Human of each class. |
| Weapon | `weapons.rs`, `WeaponKind::def` | A kind and its row: name, save word, attack, handedness, whether it is a one-handed blade, class, name words, damage per second, how it handles in the player's hand and in an enemy's, how often an enemy carries it, model, icon, grip, sound and how it moves in the player's hands. Then a model, an icon and its moves (`moves/`): a set for one that is swung, in `one_handed.rs` or `two_handed.rs`, or its ways of shooting, in `shooting.rs`. `--hold <name> --moves <file.png>` pictures them all. A new grip or sound family only if none fits. |
| Weapon form | `forms.rs`, `Form::def` | A kind and its row: name, the kind of weapon it is, how often it is made, its share of the kind's damage, the attribute it favours. Then its model, in `models/arsenal/`, about the size of the kind's others, with what a better one has by the rule in `models/finery.rs` (its fittings of `Art::fitting`, a stone, inlay): it is built once for each rarity. Its picture and its place in the hand follow from that. |
| Enchant | `enchants.rs`, `Enchant::def` | A kind and its row: name, key, prefix, suffix, unit, range, cap, what it says it does, the classes it does not suit. The colour of its light (`light`), its sound, if it makes one (`enchant_cue`), how it shows at its work (`particles/hooks/magic.rs`, `tell`) and where it fits. One that only scales a number the fight already reads needs no more; a new effect also needs its number in `Gear` and the line in `combat.rs` that reads it. |
| Modifier | `modifiers.rs`, `Modifier::def` | A kind and its row: name, key, unit, range, cap, whether it grows with depth, what it says it does. Then where it fits (`fits`), whose it is (`suits`, and `works_for` if only some could ever use it) and the `Effect` it has (`effect`). One that moves a number no `Boons` field holds needs that field and the line that reads it. |
| Relic | `relics.rs`, `Relic::def` | A kind and its row: name, with its make's in it (a save knows it by that, so it is never changed), the word `--relic` knows it by, what it is made as, its rule and its catch in a line each, effects and rules as a trained perk has them. Then who could make use of it (`suits`). What no row can say is a `Twist::Relic`, asked for where it does its work, in `combat/relics/`. Its model and its picture are its make's. |
| Bargain | `altars.rs`, `Bargain::def` | A kind and its row: name, save word, its gift and its price in a line each, how long it lasts, effects. Then who is never offered it (`offer`), what may refuse it (`terms`), and what one that is over at once does (`strike`), which the compiler lists. |
| Rarity | `items.rs`, `Rarity::def` | A kind and its row: name, save number, colour, shine, damage and armour, bonuses, modifiers, enchants, name words, drop and stock weights, worth, and what a valuable of it is made of and is worth. Then how a weapon or a piece of armour of it is made: its row in `textures/makes.rs` (`Make::of`: how worn, how polished, how much it shines), the metal of its fittings in `models/finery.rs` (`Art::fitting`), and whether it carries a stone or inlay. Every finish and sheet in `layer::MADE` is then painted for it, and every weapon, armour and shield built for it, by themselves. |
| Base piece of gear | `gear.rs`, `Base::def` | A kind and its row: name, where it goes, its make if it is armour, its share of the usual armour, the attribute it favours, how often it is made. Then its model (armour in `models/wardrobe/`, the rest in `models/regalia/`); armour and shields are built once for each rarity, with what a better one has by the rule in `models/finery.rs`. Its picture follows from that. The four makes of armour are a table beside it, `Make::def`: name, share of armour, the attributes it is for. |
| Valuable | `valuables.rs`, `Valuable::def` | A kind and its row: name, save word, worth, how often it turns up, picture, and the model it lies on the floor as. Then the picture. |
| Trove | `loot.rs`, `Trove::def` | A kind and its row: name, how many things it holds, the share of them that are valuables, what the rest are rolled as, its luck. Then the prop that stands for it. |
| Prop | `decor.rs`, `PropKind::def` | A kind and its row: name, model, what it is made of, radius, blows to smash, what its loot is rolled as, how it sounds struck, its letter on the printed map. Then a model, and where it stands (`Placer::furnish`, or `Theme::trove` for a trove). |
| Keeper | `shop.rs`, `Keeper::def` | One of the townsfolk who trade, and their row: name, a few words on their trade, the heading over their goods, what share of its worth they pay for a thing or that they will not take it, what they say then, their markup, and what they lay out. Then who they will trade with (`trades_with` in `black_market.rs`), and someone to stand in [Town] for them (`town.rs`), with a model. |
| Potion or other consumable | `items.rs`, `Consumable::def` | A kind and its row: name, key, worth, what it says it does. Then the one class that can use it if it is not for all, what using it does (`potions.rs`, or `world.rs` for what is thrown), a model, an icon, and where it is found and sold. |
| Lasting effect | `poison.rs`, `Lasting::def` | A kind and its row: how long the first dose lasts, what each more adds, the longest it runs, how many doses it grows by, how often it takes its toll. Then whatever gives a dose of it (`Ails::dose`), its tint in `anim.rs` and its sounds. |
| Trained perk | `training.rs`, a `PerkDef` in its class's list | One row: key, name, what it says, sigil, level, price, effects, and the rules it brings to the fight (`combat/rules.rs`: when, what, how often). What no rule can say is a `Twist`, asked for by name where it does its work. Two rows at one level are a pick. And the sigil's picture. The class screen has room for four perks to level 9 and two skills to a class, each skill's description in two lines, and six weapons for a class that picks one to specialise in. |
| Skill | `skills.rs`, `Skill::def` | A kind and its row: name, what it says, key, cost in stamina or mana, cooldown, what it needs in hand, windup and recovery, sigil. Then what it does as it lands, its arm in `Combat::land_skill`, which the compiler lists (the later classes' skills are each written in their class's own file under `combat/`), and its arm in `Combat::lacking` if it is done to someone; a row in its class's training list (`training.rs`) with its save key, level and price; the sigil's picture, which is its well on the HUD too; its sounds, its arms in `skill_started_cue` and `skill_landed_cue` in `sound/mod.rs`, which the compiler lists; and its motion in the hand in `moves/` (`skill_overlay`, or the melee, bow or staff pose it changes), which the compiler does not list, since a skill with no motion of its own is left at the weapon's. Each class has one skill to a key. |
| Particle effect | `particles.rs`, `Effect::def` | A kind and its row: how many flecks, how fast, how far they spread and from how wide a place, gravity, drag, life, size, shape, whether they gather out of nothing, three colours, whether they are lit or glow, and whether they lie on the floor, mark it (and the walls) or are gone when they reach it. Then whatever sets it off, with one call to `Particles::burst`: an event of the fight in `particles/hooks.rs`, or anywhere else that has the world. |
| Stratum | `strata.rs`, `Stratum::def` | A kind and its row: name, the stone of its passages (three walls and three floors that fit beside each other, a ceiling, a tint, whether beams cross it), its ambient, fog and torch colours, how often a room was each thing, and its litter. Then the texture layers it names, and its column in each enemy's `share` (`bestiary.rs`). |
| Trait | `traits.rs`, `Trait::def` | A kind and its row: name, key, class, what it gives and costs, sigil, effects. Then its arm in what a kill, a tick and the gauge do, which the compiler lists. The class screen has room for two to a class, and three lines for what one gives and costs. |
| Texture layer | `textures/mod.rs`, `LAYERS` | A number and a row: name, what paints it, whether it is a patched picture or a finish that must tile. |

Not in a table yet: anything else that lasts on the player (a slow, a potion
that wears off), for which there is no system beyond the sight elixir's
one timer, a venom vial's and barbed oil's counts of hits and the buffs of the two rests,
whose numbers are a row each in `rest.rs` (`Kind::def`). Nor are traps:
where one goes is worked out in `crates/dungeon/src/works.rs`, with the
numbers for the ways round and the vaults; the plate and the darts are in
`traps.rs`, and the other kinds (`TrapKind`) in `traps/hazards.rs`, with how
likely each is a column of the stratum's row. Gates, levers and barred doors
are in `doors.rs`.

What the character screen says is worked out in `sheet.rs`, pure logic that
asks every figure of the code the fight goes by, and is laid out, worked and
drawn in `character_ui.rs`. A new number there is a kind of `Stat` with its
heading, its name, what it is, its value (`value_of`) and its parts
(`reckon`). A new perk, trait, passive or enchant is listed by itself, but one
that moves a number in a new way needs its part in that number's line too: the
tests fail when the parts no longer come to what the fight has.

## 7. Never **(proposed)**

- Multiplayer or any netcode.
- Accounts, telemetry, or anything that contacts a server but the check for
  updates (4.11).
- Hand-built dungeon levels ([Town] is the one hand-laid-out place).
- A mod or scripting API before 1.0.
- General-purpose engine features this game does not use.

## 8. What 1.0 means

Stated goal: every system works alongside the others successfully.

**(proposed)** Testable form, given that layers are endless: with each of the
eight classes, a run plays through the whole first layer, beats its boss,
takes the portal to [Town], trains and trades there, and carries on into the
second layer with no known crashes. Along the way floors
generate, the player fights, loots, levels up, finds secret rooms, descends,
and can save and resume at any point. Dying ends the run and passes 5% of the
currency to the next one.

## 9. Open questions

- The town's real name. "[Town]" stays for now.
- Can the Barbarian and the Mage use any weapon, or only their own kind? (The
  Ranger is settled: bows only, the crossbow among them.)
- What does "spell memory" (Intelligence) mean in play? It has no system yet.
- Whether the sixteen skills proposed in section 4.6, two for each class at
  levels 3 and 7, are the ones, and their numbers: what each costs, how
  long each waits and how hard each hits. The class ideas document has
  none to take them from; the nearest thing to one there is
  Bloodinfused's rage, loosed on a key.
- Starting passives for the Barbarian, the Ranger and the Monk, who have
  none.
- Whether the Apprentice's 27% over a Barbarian's sword on the tenth floor
  is the reward for mastering one weapon or too much of one, and whether a
  flintlock should cost the Swashbuckler something.
- Whether Second Nature should give stamina back through its free
  attacks, as it does, or only spare it; and whether a Shadowstep and a
  Thief's smoke bomb are too much alike.
- Whether the Monk's fists should grow with depth as a weapon does, or
  Ironfist's Strength is growth enough.
- Whether the Mage's Vitality should be raised and Cracked the Books made
  to take its 7 points openly, so the sheet shows the price.
- Whether a door should ever shut again, and whether an enemy should ever
  open one. Neither happens now. (A gate on the way to the stairs is
  settled: there is none.)

## 10. Build order

| Milestone | Delivers |
|---|---|
| M0 Foundations | Workspace, window, renderer, walking through a generated floor in first person. |
| M1 Dungeon | Doors, secret rooms that can be found, stairs, multiple floors with depth. |
| M2 Combat | Melee, ranged and magic attacks, enemies with behaviour, health, death and permadeath. |
| M3 Loot | Generated items, equipment slots, inventory screen. |
| M4 Growth | Experience, levels, stats, classes with their perks and skills. |
| M5 Run structure and saves | Endless layers of five floors, sub-bosses, bosses, currency and its carry-over; save and resume a run. |
| M5b [Town] | The hub, both portals, training, buying and selling. |
| M6 Look and sound | Procedural textures, lighting, synthesised sound, HUD polish. |
| M7 Hardening | Full-run testing, balance, bug fixing toward 1.0. |
