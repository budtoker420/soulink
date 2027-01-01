# Soulink: art direction

This is the source of truth for how the game looks. It sits under section 4.8
of [SPEC.md](SPEC.md). Everything is still generated in code; this document
says what that code should aim at.

## 1. The look in one paragraph

A PC role-playing game from around 2001: low-polygon models with angular
silhouettes, small soft textures stretched over them and smoothed by the
graphics card, a muted palette of earth and stone, and light that comes from
fire. It is grim and worn rather than clean or cute. Small warm pools of
torchlight sit in a deep, brown-black murk. Nothing is pixel-art and nothing
is glossy. The player may ask for the frame in fewer lines of pixels, as a
screen of the period had it (section 2.10); it is off by default.

The reference set is a folder of screenshots from games of that period, kept
out of the repository in `references/art-direction/`. Between them they show
the dungeon's kin (caves, crypts, cellars), a town by day, by night and in
the rain, open country, rooms people live in, and the period's interface.
They set the mood, the palette, the level of detail and the craft: how much
a texture shows, how a character is built and shaded, how a sky, a mist or
a rug is done with so little. We match that standard and copy none of their
characters, places, costumes, interface art or assets.

Rules marked **(proposed)** describe things the references show and the
game does not draw yet. They stand until overruled, as in the spec, and
say what to aim at when that thing is built.

## 2. Rules

### 2.1 Texture and filtering
- Textures are **smoothed, not blocky**: bilinear filtering with blended mip
  levels. Up close a surface goes soft and slightly smeared, never into
  visible square pixels of its own. (A frame drawn in fewer lines, section
  2.10, has square pixels; the texture seen through them is still smooth.)
- Textures are 256 px: one for a whole wall tile, one for a whole creature.
  That is small for what it covers, so up close it blurs, as it did then.
- Textures look like **photographs of real surfaces, painted over**: fine
  grit everywhere (pores, pitting, crumbling mortar, wood fibre, the weave
  of cloth) under broad stains, damp and wear, with slow drifts of hue
  across the surface. Local contrast is strong and edges are crisp where
  the real thing has an edge: a crack, a joint, a plank's end. Never soft
  airbrushed blobs, and never a cartoon outline: a joint between stones is
  an uneven shadowed recess with crumbs of mortar in it, not a dark line of
  one width.
- Shading is painted into the texture: darker joints and undersides,
  lighter worn edges and tops, grime gathering low down and in corners.
- Creatures and gear carry their detail in a **skin**: one picture per
  creature, laid over its parts, with everything painted where it belongs.
  A face, ribs, sinew, wounds, straps and buckles, rivets, the rows of a
  mail shirt, the edges of plates, stitching, trim. Model the big shapes
  and paint the rest.

### 2.2 Shape
- Low polygon counts and strong, readable silhouettes: a creature is some
  800 to 1,600 triangles, a boss up to 2,000 (2,600 for one with wings), a
  prop or weapon up to 500.
- Anything grown or worn round (limbs, skulls, bellies, cloth, turned
  wood) is **smooth-shaded**, so light rolls round it; anything cut or
  forged (stone blocks, plate edges, blades, boxes) keeps hard edges.
- Proportions are natural, not toy-like: a man is about seven heads tall,
  with shoulders, a waist, knees and elbows where they belong. Weapons are
  slightly over-thick so they read at a distance; bodies are not.
- Scale: one tile is one unit. A man (a skeleton, a townsman) stands about
  0.95 to 1.0, his eyes about 0.8 to 0.9 up; the player's eyes are at
  0.82, or from 0.62 (a Gnome) to 0.88 (an Orc) by their race. Doorways are
  1.1 high, ceilings 1.5.
- Stonework is rough, irregular, hand-laid blocks, not even brick. Timber is
  heavy, rough and weathered. Rock is layered and broken.

### 2.3 Colour
- Earth and stone carry the image: umber, ochre, olive, moss and slate. Keep
  them desaturated and in the low-to-middle of the brightness range.
- Saturated colour is rare and means something: fire, blood, magic, a
  rarity colour on an item, a faction or rank colour on cloth.
- No pure black and no pure white anywhere in the world. The darkest dark
  is a brown-black murk; the brightest bright is the heart of a flame.

Base palette (sRGB). Variation around these is expected; they are anchors.

| Name | Hex | Used for |
|---|---|---|
| Soot | `#14130f` | Deepest joints and shadow painted into textures |
| Umber | `#3a2f24` | Dark timber, leather, earth |
| Bark | `#5b4530` | Wood, hide, worn leather |
| Ochre | `#8a7448` | Dry stone, straw, bone stains, brass in shadow |
| Olive | `#5c5a38` | Mossy stone, sickly skin, old cloth |
| Moss | `#3f4a2c` | Moss, damp, mould low on walls |
| Slate | `#4c4f4a` | Wall and floor stone, iron |
| Ash | `#8b8a7e` | Pale stone edges, worn steel, old bone |
| Bone | `#c2b592` | Bone, parchment, text |
| Blood | `#7a1a14` | Blood, health, rank cloth, danger |
| Ember | `#e8862a` | Fire, torchlight, glowing metal |
| Flame core | `#ffd98a` | The centre of a flame only |
| Murk | `#2a2722` | Stone in shadow; the faint ambient light is this hue |
| Deep murk | `#0e0d0b` | Fog and the far dark: what distance fades into |
| Night | `#232b3a` | Magic in shadow, moonlit accents |
| Frost | `#6f9fd0` | Magic, mana, moonlight accents |
| Portal | `#5fd8c0` | A portal's light only: cold, pale sea-green |

Measured across the references, every material (ground, wood, stone,
leaf, water, cave, crypt) sits within reach of the anchors above. What
they add is sky, weather and a few lights, **(proposed)** until something
uses them:

| Name | Hex | Used for |
|---|---|---|
| Day sky | `#5469ac` | Overhead on a clear day; it pales to near Frost at the horizon |
| Haze | `#425289` | Far hills by day, and what daylight distance fades into |
| Overcast | `#626464` | A sky of flat cloud, and the light under it |
| Cloud | `#8c96b6` | The lit side of cloud by day |
| Cloud shade | `#3c496c` | The far side of cloud by day |
| Night cloud | `#575774` | Cloud near the moon, and the sky low down on a moonlit night |
| Moon ring | `#6b698c` | The moon's ring where it meets the disc, as the references have it; ours takes its own sky's hue |
| Mist | `#4f4a45` | Ground mist at its thickest: a warm grey a little above the ground it lies on |
| Molten | `#b95532` | The glow of molten rock: redder and duller than Ember |
| Madder | `#4d2a17` | A rug taken as a whole, faded red cloth |
| Page | `#d4d0cc` | The paper of an open book, on a screen only |

How dark and how dull the references are, as numbers to hold our own
frames against (brightness on a scale of 0 to 255, with the HUD cropped
off):
- A frame averages about 40, with half of it under 37 and only its
  brightest twentieth over 80 to 95. About a fifth of it is near black
  (under 16). Mean saturation is about 0.45.
- By kind of place: outdoors by day about 50, a little cool; under rain
  about 46; a fire-lit room about 36 and the warmest of all; a cave or
  crypt about 36; outdoors at night about 28, neither warm nor cool,
  with its brightest twentieth still over 60.
- **Light is relative.** The palest plaster in a daylight street measures
  a dark olive-grey (`#37362a`) and reads as white because the timber
  beside it is near black. Reach for contrast between neighbours, not for
  bright paint.

### 2.4 Light and atmosphere
- **Darkness is the rule; firelight is the exception.** Fire is amber and
  lights a small pool, a few tiles across, that turns the brown stone gold.
  Everything outside it falls to a faint olive-brown ambient, never blue
  (the Town's moonlight is the one exception, section 2.8) and never pure
  black: an unlit wall is a dim shape, not a hole, and the whole
  frame reads warm. The ambient is very faint: without a fire near, a wall
  across a room is only just told from the dark, and the far field and the
  unlit stretches are near black.
- Fixed torches on the walls make pools of light with real dark between
  them: by four tiles from a torch its light is down to about the
  ambient. Not every room has one. About two rooms in five hang no torch
  at all (never the room the player arrives in, nor a boss's or a
  sub-boss's), and no corridor does, so whole stretches of a floor are
  dark, and a torch seen down a corridor or across a dark room is
  somewhere to make for.
- The player has no light of their own unless they carry one. A **torch**
  held in the off hand throws a warm, wavering pool about three tiles
  across, weaker and shorter than a wall torch's; a **lantern** at the
  belt gives a bit more and a bit further (about a tile), a shade paler
  behind its panes and steady where the torch's flame wavers, and still
  weaker than a torch on a wall. With both, only the lantern's light
  counts. Neither turns the dungeon bright: past its pool the dark is as
  deep as ever.
- The faint ambient has a shape: floors take about a third more of it,
  ceilings a third less, and walls a little more or less by which way they
  face, so an unlit corner is told by its planes and not by its outline.
- What the player holds is in front of their eyes, which are used to the
  dark: it takes thirteen times the ambient of the walls (under three in
  the Town), so a weapon away from a torch is worn wood and dull steel and
  never a black shape.
- Figures stay readable in the dark: creatures and loot get two and a half
  times the ambient of the walls, so away from the torches a figure is a
  dim shape against a darker wall, and in a torch's pool it is plainly
  lit. (A carried light reaches figures further than it reaches the walls.)
- Fog is the deep brown-black "Deep murk", never pure black: distance fades
  to dark rather than cutting off, and it is never brighter than an unlit
  wall, so the distance reads as deeper dark, not as a glowing haze.
- Fire is light, not a thing: it is painted on black and added over what is
  behind it, so it is never flat and never has an outline. Three tongues,
  yellow-white at the root through gold to a deep amber at their tips,
  tear and close again; scraps come off the top, with a spark now and then
  and a thread of smoke. It is the same fire on a wall, in the hand and in
  a brazier, bigger or smaller.
- Flames flicker a little. Nothing else pulses or glows without a reason.
- **What flies off a blow is small and dull, and all but blood is soon
  gone.** Blood, chips, splinters, sparks and motes are flecks: flat,
  hard-edged scraps a few pixels across, never soft puffs, and never larger
  in the view than a sixtieth of its height however near they come. The one
  exception is black powder: a pistol blows out a soft cloud, warm from its
  flash and then a faint grey, that parts first in the middle of the view
  and is gone in about two seconds, and burning grains in thin streaks, and
  its bullet knocks a puff of dust out of a wall. What is not flesh does not
  bleed: old bone chips, stone chips, a bloat spills a sickly olive, and
  what is held together by cold light lets a little of it go. A fleck that
  glows is added light, as fire is, and throws none on anything. Dust hangs
  in a torch's light as a few faint motes, seen when looked for. If an
  effect hides an enemy drawing back to strike, or is noticed before the
  blow that threw it, it is too much.
- **Blood is spilt freely, and stays.** A blow throws a dozen or two drops
  of uneven sizes along the way it went, so that they come down behind
  whoever took it; a killing blow throws twice as many, and a pool spreads
  under the body in a second and a half, wider than the body was. Where a
  drop lands it leaves a splat, on the floor and on the walls, and the big
  ones on dressed stone run. The splats are flat, hard-edged shapes, a
  handful of them, turned, sized and drawn out so that no two look stamped;
  on rock they are smaller and lie along it. All of it stays until the
  player leaves the floor. It is the palette's Blood and darker, never
  bright: wet in the air, duller where it has landed, darkest in a pool. A
  bloat's ichor does the same in its sickly olive. It is blood only: no
  parts of bodies, and none of it on the view itself. In the air no drop is
  larger in the view than any other fleck, so none of it hides a blow
  coming.
- **Magic shows as a few motes in its own colour, where it is done.** Whatever
  magic does has a tell, and the tell is small: added light, never white or
  near it, a hundredth of a tile or so across, and gone in about half a
  second. What happens at every blow gets a mote or two; what happens once
  in a while gets three to five; what stands gets one every second or so.
  It comes off whoever it was done to (what is handed on, off whoever
  catches it), or is drawn in low towards the player, always under the
  middle of the view. Several at once are several small things a moment and
  a hand's breadth apart, never one burst, and together they are less than
  the blood of the same blow. The colour says which magic it is, so no two
  enchants share one. A trained passive that answers the fight shows as
  magic does, in the colour of its own sigil's light; a blast it sets off
  is one pale ring along the floor, out to where it reaches.
- **What ails a creature colours the whole of it**, for as long as it lasts
  and fading as it runs out: poison a sick green, bleeding a dull blood red
  with a drop or two let fall twice a second, a chill a cold blue. Each is
  told from the others, from the pallor of a Death Mark and from the
  brighter flash of a blow at a glance, and none hides what it is on.
- **(proposed)** A place may have one light that is not fire, and then it
  owns the place: the red glow of molten rock coming up from the floor of
  a burning cavern, or a cold blue shaft standing over a thing of power.
  It is done with paint and geometry, not a post-effect: the surfaces
  round it are lit in its colour, and the shaft is a see-through column
  of thin vertical streaks, brightest at its heart. One such light to a
  place, and fire stays amber beside it.
- **(proposed)** Mist is not fog. Fog is distance; mist lies on the
  ground from the knee to the waist, a warm grey ("Mist") only a little
  lighter than what it lies on, thickest over water and in hollows, thin
  enough to see the ground through, drifting slowly.
  A figure wades in it. It belongs to still water, graves and cold
  nights, not to every place.
- **(proposed)** Rain is long, thin, pale streaks, sparse and a little
  aslant, with no splashes. Under it the sky is a flat slate grey, the
  warm goes out of everything and wet stone shows a little more of its
  colour, never a shine.

- **Each stratum has its own air** (SPEC section 4.1d), and all keep the
  rules above: dark, never blue, the fog darker than an unlit wall. The
  Cellars are the brown murk described here. The Crypt is nearly neutral
  and its fire palest; the Caves lean green and close in sooner; the
  Burning Deep's own light is the heat in the ground, so its dark is red
  and its torches redder.

### 2.5 Creatures and gear
- Undead are pale, grey-green and stained; bone is tan and old, never white.
- Living enemies wear layered leather, cloth and dull plate in earth
  colours, with one accent colour that marks what they are.
- Tiers read at a glance from silhouette first (size, horns, pauldrons,
  crown) and accent colour second, not from a glow or an outline.
- Metal is dull. Steel is grey with a soft sheen, iron dark and rusty; no
  mirror highlights.
- **A better thing is better made and better kept**, and its rarity is
  seen in it before its colour is read. Every weapon, piece of armour and
  shield is made five ways, one to a rarity, each step cleaner, finer and
  more of a prize than the last:
  - *Common* is what the dungeon leaves lying: rust blooming on dull
    steel, a notched edge, pitted iron, grey cracked wood, leather gone
    dark and stiff. Nothing on it shines.
  - *Uncommon* is plain and sound: worn but looked after, the rust kept
    to the corners.
  - *Rare* is ground bright and kept oiled, its fittings (guard, pommel,
    ferrule, rim, buckle) of bright steel in place of iron.
  - *Epic* is fine work: clean steel, fittings of brass, and one cut
    stone set where the eye goes (a pommel, the middle of a guard, the
    eye of an axe, a helm's brow, a shield's boss).
  - *Legendary* is as it left its maker's hand: flawless steel with a
    crisp bevel, fittings of old gold, the stone, and a line of inlay
    (its maker's letters down a fuller or up a haft, a thread round a
    rim).
  The form does not change: a legendary falchion is a falchion by its
  outline still. Rust is a dull brown, never orange paint; gold is old,
  deep and warm, never yellow.
- The stone and the inlay are the rarity's colour on the thing itself.
  They glow as a gem on a ring does, softly, and a legendary one's
  breathes slowly, as a waystone's rune does. They throw no light.
- **Magic on a thing is a shimmer, not a lamp.** An enchanted weapon in
  the hand is before the eye for the whole of the game, so what says it is
  enchanted is nearly nothing most of the time: a tinge of the enchant's
  colour on its steel that breathes, and every few seconds a soft band of
  that colour running its length, gone in under a second. It lies on the
  thing's own surface, strongest on its metal, and never round it as a
  halo, never as sparks, and never white. It throws no light: a player
  with no torch is still in the dark. The weapon's own paint, its rarity
  and its rust, is what is seen; if the colour of the magic is what is
  seen first, it is too much. Each enchant has one colour of light, and
  whatever shows that enchant, in the hand or in the world, shows it in
  that colour.
- **Shine is painted, and it is soft.** What a thing of some rarity is
  made of says, texel by texel, how much it shines: polished steel and
  gold a good deal, oiled wood and bone a little, rust, leather and cloth
  not at all. By that much it takes a broad, dull sheen from the torches
  near it and from the carried light, so a fine blade catches the fire as
  it turns in the hand and a rusted one does not. It is the sheen of worn
  steel by firelight, a soft lightening over a whole flat; never a small
  hard highlight, and never a reflection of anything.
- **A thing is what its name says**, and is known by its outline: a rapier
  by its cup and its thin blade, a sickle by its hook, a flail by its ball
  on a chain. Two names never share a model.
- Named things take their detail from three painted sheets of patches, one
  each for weapons (`arsenal`), armour (`wardrobe`) and everything else
  (`regalia`). Neutral patches are tinted; the rest are painted in the
  colour they are seen in. At most 500 triangles to a thing.
- Small brass and steel things have a little light and shade painted on, or
  they read as pale wood.
- What glows (a gem, a flame, eyes) takes the rarity's colour and is a mesh
  of its own, standing just proud of its setting.
- A weapon at rest in the hand is turned so that its flat shows, the wide
  side of an axe or the bend of a bow, and turns its edge forward as it is
  drawn back to strike.
- A weapon in the hand moves by its weight. A light one is drawn back a
  little and carries clean through; a heavy one is slow to lift, falls all at
  once, and stops, sticks or bounces where it lands.
- No hands are drawn, so a weapon must never seem to fly on its own: it
  stays within an arm's length, and the butt of a long one stays out of the
  picture. A thrust straight away from the eye hardly shows; cock the point
  up and close first, so that it is seen to go out.
- The inventory pictures a pole by its head, large, not as a thin line from
  corner to corner.

### 2.6 Furnishings and litter
- The dungeon is an abandoned place, not an empty one: old woodwork left to
  rot (barrels, crates, tables, chairs, bookshelves), clay urns, and the
  litter that gathers where nobody sweeps (cobwebs, dust, fallen stone, old
  bones).
- Everything is broken a little: a sprung board, a rusted-through hoop, a
  missing spindle, a fallen shelf. Nothing is new and nothing matches.
- What can be smashed stands out a little from the murk, as creatures and
  loot do; litter sits in it, lit as the walls are.
- Cobwebs are cut out, not blended: grey with dust, never white, and seen
  through between the strands.
- A cave is rock, not building: no courses, a floor of gravel and trodden
  earth, walls and roof that lean, swell and hang, flat only where a door,
  a torch, a lever or a trap's slit is fixed to them. Dead roots hang
  through the roof here and there, dark and cut out like the cobwebs. **(proposed)** Its rooms are
  not square either, and whatever people brought into it (a shelf, a rug, a cask) stands on the
  bare rock, at odds with it.
- **(proposed)** A crypt is the opposite, dressed stone built to last and
  laid out in order: niches round the wall with a stone coffin in each, a
  carved band running round above them, and a floor inlaid with a pattern
  centred on the room, pale bands through dark crazy paving. Its torches
  hang in pairs, either side of what matters.
- A room people lived in has a floor of wide, worn boards, whatever the
  layer: brown in the Cellars, grey in the Crypt, gone green in the Caves,
  charred in the Burning Deep.
- **(proposed)** A room people live in is the warmest and best-lit kind of
  place: walls of upright planks or of rubble stone, a floor of wide
  boards worn pale along the grain, low beams. Its furniture is heavy,
  dark and carved: cupboards on a plinth with iron strap hinges, a box
  bed, a wing chair in cracked leather, a bookcase whose spines are dull
  reds and browns with no two standing alike. Its lights are small and
  near: a candle on a table, a lamp on the wall, a hearth whose fire
  turns the stones round its mouth gold.
- **(proposed)** A woven rug is such a room's one rich note: a madder red
  ground, a pattern of borders and lozenges in bone and soot, laid askew
  and overlapping the next. It is the reddest thing that is not blood,
  and is still dulled by dirt and wear.
- **(proposed)** **A shut door says by its face how it opens.** Every leaf
  hangs behind the posts of the timber frame any doorway has (0.83 of a tile
  wide, 1.02 high), of five upright boards, no two alike in width or colour,
  with dark between them. It swings back into its doorway (82 degrees)
  and stands open there for good.
  - A *gate's* boards are the darkest, shut in an edging of iron and crossed
    on both faces by three iron bands and two uprights, with a stud wherever
    they meet. There is nothing on it to take hold of: it is opened from
    somewhere else, and looks it.
  - A *barred door's* two faces are not the same. The far one is plain
    boards and the heads of nails, with nothing to work at. The near one is
    nailed to two ledges and has a stout, paler bar right across it in two
    iron brackets, the first thing seen on it.
- **(proposed)** **A lever** is a dark iron plate, taller than wide, bolted to
  the wall by its corners, with an arm turning on a pin between two cheeks:
  a square bar of worn iron, a grip of pale wood and an iron knob, all a size
  too stout so that it is picked out across a room. It leans out a little
  from upright until it is pulled, and hangs down after. Iron that hands have
  touched is worn bright; the rest is dull.
- **(proposed)** **A trap is there to be seen by whoever looks, and does not
  shout.** It is picked out by its shape and its edge, never by its colour.
  - The *plate* is the one whole thing in broken paving: a single dressed
    slab, 0.56 of a tile across, cut from the middle of one flag so that no
    joint runs over it, its edge broken all round and one corner chipped off.
    It stands 0.036 of a tile proud in a thin dark joint, and drops to about
    a third of that. It is the floor's own stone toned to each stratum, and
    dimmed, since its flat top takes a torch where worn stones do not:
    lighter than the paving round it, it is wrong.
  - The *slit* is a small plate of old iron pinned to the wall by its corners
    (0.24 of a tile wide, 0.14 high), at the height a shot flies (0.62), with
    a narrow mouth between two lips and only black inside.
  - The *dart* is a spike of dark steel ground bright at its four-sided point,
    on a short wooden stock with three stub vanes of tin. It is a third of a
    tile long and stouter than an arrow, to be seen coming.
- **(proposed)** **Each kind of trap is known by its plate.** All are the one
  slab, and what has been done to it says what it springs, by shape first and
  then by stain, so that it is told from 3 to 4 tiles off in poor light.
  - The *spike plate* is bored through nine times in three rows, black in the
    holes, a ground point standing just proud in each and old blood run over
    the stone. The *spikes* are bars of iron with long bright points, the
    middle one 0.55 of a tile high and the rest a little under it.
  - The *flame plate* is baked pale in the middle, burnt black all round its
    edge and cracked inward by the heat. Its *nozzle* is a round iron flange
    with a short flared pipe out of it, on the wall where a slit would be,
    and soot climbs the wall nearly half a tile above it.
  - The *gas vent* has an iron grate let into it, four bars in a square frame
    over black, and the stone round that is eaten a sulphur yellow.
  - The *jet* is a drake's fire kept to a pipe: small and orange at the
    mouth, 0.6 of a tile wide and dull red at the end, never white. The *gas*
    is yellow-green, low and dim, heaped over the vent and thin at its edge,
    which is where it stops hurting. It glows a little and lights nothing,
    and what stands in it or behind it can always be made out.
- **A torch that is out** is the same bracket and stick with its head eaten
  thin and everything from the cup up charred black.

- **An altar is the one furnishing with something still in it.** It is worked
  stone, waist high and nearly twice as wide as it is deep, its back to the
  wall: a step, three worn courses laid a little out of true between squat corner
  posts, and a heavy slab with one corner broken off. It is cut from the
  Crypt's pale stone whatever the stratum, and dimmed. A skull is walled into
  a niche in its front. A shallow bowl stands on the slab, black inside, and
  what was poured into it has run over the edge and down the front: the
  palette's Blood, dark and long dry.
  - Until it is spent a low fire burns on coals in the bowl, two thirds the
    size of a torch's. Its light is redder and weaker than a torch's, a pool
    some two tiles across, and more embers leave it than so small a fire
    should have.
  - Spent, it is the same altar cold: no fire, no coals, no light. Nothing on
    it is broken or moved.

### 2.7 Interface
- The HUD is small and stays out of the way: slim bars in a dark, worked
  metal frame, a deep red fill for health and a cold blue for mana.
- Panels are dark and warm (aged wood, leather, tarnished bronze trim) with
  bone-coloured text. Item rarity is the only strong colour.
- A panel is a made thing, painted as the world is and never a flat
  rectangle: old planks with staggered, nailed joints, in a hammered iron
  frame with a bronze bead inside it and a bossed plate at each corner.
  On it lie plates of dark leather, bound in worn bronze and
  saddle-stitched. A cell is a well sunk in the leather, darkest under its
  upper edge; a thing in it has a metal rim of its rarity's colour and a
  breath of the same light behind it. What is pressed is raised bronze;
  what is chosen has a fine brass frame with a haze of light round it. All
  of it is lit from the upper left. The pieces are on one sheet
  (`textures/panels.rs`) and laid by one module (`trim.rs`), so every
  screen has them alike.
- Labels in the world are small and widely spaced.
- **(proposed)** A thing the player faces is named in small pale letters
  floating just over it, and nothing more: no box, no outline, no
  marker.
- **(proposed)** Something written (a book, a note, an inscription) opens
  as the thing itself: an open book filling the screen, pale pages
  ("Page") in a worn binding of leather and tarnished metal, the text in
  dark ink in two columns. It is the one screen that is light, not dark.
- An item's icon is a picture of the very thing: the model that lies on the
  floor and is held in the hand, taken once at startup by a warm light from
  the upper left, with a soft dark edge to part it from the leather. So a
  thing looks like its name, and like itself, wherever it is seen. Weapons
  are laid on the slant with the point up. Its gem, glow or rune takes the
  item's rarity colour and nothing else does, but for a waystone's rune,
  which is lit with a portal's light. An empty slot shows what belongs
  there as the same picture in one dim tone.
- The inventory's paper doll is a wayfarer in blue, carved and lit like the
  marks below: a deep cowl with nobody seen in it, a pleated mantle, a cloak
  blown to one side, a tunic and hose, with plain dark leather gloves, belt
  and boots and a little dull brass. One fist is raised to hold what the main
  hand holds, the other hand hangs open. It is the same whoever the hero is
  and whatever is worn, and darker than the things laid over it. The
  equipment cells lie over the part of the body each is for, and an empty one
  lets the figure show through.
- A perk, a trait, a passive or a race is marked by a sigil, and a class by an
  emblem: a small thing carved in relief out of worn steel, tarnished brass,
  old bone, hide, wood and stone, and lit by the same fire as the pictures of
  items, so that the two sit together. It has at most one light of its own,
  which means something: ember for stamina, force and heat, red for blood and
  rage, frost for mana and cold, green for venom, sea-green for spirits and
  the dead. The class emblems are a set, led by bone and brass. It names the
  thing, plainly: a battlement for Bulwark, a well for Deep Well, one bold
  shape that is known at the size of a list's row. One not yet in reach is
  the same picture as a single dim silhouette. The two of a pick stand side
  by side, so they must part at a glance: another shape and, where there is
  a choice, another colour. In a fight a passive's sigil lights beside the
  skills for a moment as it works, on a dark ground in a brass rim.
  Two sigils stand for things found and not learned, one for all relics and one
  for all bargains. A relic's is a cut garnet lit from inside, held in the claws
  of a broken brass ring; a bargain's is a stone altar with a fire on it and
  blood down its face.
- A relic is the one item with a colour that is not its rarity's: a garnet
  red, for its name, its rim and its glint, pinker than Blood so that it is
  never taken for a loss or a danger.
- One lettering everywhere, HUD and full screens alike: the built-in font,
  always in capitals, spaced by role. Its letters are planned on a grid of
  five by nine; at the size of a small label they are shown as that, and
  above it they are written with a pen, round at the corners and flared at
  the ends. Small labels and notes two font pixels apart; numbers and lines of text one apart; titles and
  headings twice the size and wider still, as the arrival banner. The
  full screens set names and values at twice the labels' size, and an
  attribute's total at three times.

### 2.8 The Town
- **The Town is the one place that is not the dungeon, and nothing of the
  dungeon is in it.** It is a walled market square at night, under the
  open sky: no ceiling, no wall torches, no rot. It must read as a town at
  a glance, by its roofline against the sky, before anything in it is
  made out.
- Houses of two storeys stand shoulder to shoulder round the square, each
  its own building, two to four tiles wide: a ground storey of rubble or
  of dark timbers and limewashed plaster, and an upper storey jettied out
  over the square on brackets. Above that is a steep roof of grey shingles
  or old thatch, its ridge along the street or its gable to it, so the
  roofline is ragged with gables and chimneys. Plaster is washed in faded
  bone, ochre, madder or grey and has flaked to the daub in places. Doors
  are shut and windows leaded and shuttered; only a few glow a deep amber
  from a fire within, and those throw no light on the square.
- The north side is the town's wall, taller than any roof and topped with
  merlons, with a great pointed gate of iron-bound oak, shut, between two
  square towers. The portal stands before it.
- The square is cobbled in small mixed field stones, dark and dull so the
  ground does not out-shout what stands on it, with a ring of big setts
  round the well and a gutter running down to a lane of packed earth.
  Moss and weeds grow where nobody walks: along the foot of the houses
  and the wall, round the well and in the corners. It fills the joints
  and comes up over the low stones in ragged patches, a dull olive no
  brighter than the stone, with the stones' crowns left bare. The
  trodden middle is bare.
- **The sky** is a fine night: "Night" overhead paling to a grey-blue
  horizon, which is what distance fades into here, a scatter of small
  fixed stars, and a pale moon with a bite of shadow out of it, wearing
  its ring (section 2.9). A little thin cloud drifts across in torn
  streaks: pale where it comes near the moon, brightest on the edge
  towards it, and elsewhere hardly more than a patch with no stars in
  it. It thins to nothing at the horizon. No pure white: the moon is old
  bone, not a lamp.
- **The town goes on beyond the square.** Over its roofs stands a black
  line of far roofs and trees: further roofs and gables at odd angles,
  chimneys, a steeple, the crowns of big trees, and over the north wall
  only crowns and a far tower top. They are near-flat dark shapes with
  nothing lit in them, strongest as a ragged outline just over the
  square's roofline, and the further off they stand the more they take
  the horizon's colour. Nothing stands in front of the moon.
- **Moonlight is the Town's ambient, and it is cool.** This is the one
  exception to "never blue": under the sky, what the fires do not reach
  is a dim blue-grey, fullest on the ground and the roofs, so the fires,
  the lanterns and the lit windows are the only warm things and each is
  somewhere to make for. It casts no shadows; what light cannot do is
  painted in (dark under the jetties and eaves, at the foot of walls and
  in the corners).
- The square is furnished as a place in daily use: a round well of
  hand-laid stone at its middle, capped with dressed slabs, its windlass
  and bucket under a little shingled roof; plank benches by the well;
  merchants' heaps of casks, crates and slumped sacks against the houses;
  a handcart left in the lane, tipped forward on its shafts. These are a
  poor town's things, weathered, mended and kept: the same casks and
  crates as below, but their wood warmer and fresher, iron blackened
  rather than rusted through.
- Lanterns on posts are the square's own light: an iron lantern with
  panes of horn hung from a bracket above head height, glowing warm yellow
  at the heart. Their light is in the torch's family but steadier, a
  little weaker and a little yellower, a pool about three tiles across: a
  flame shut in from the wind hardly flickers. Between the lanterns and
  the braziers the square is left to the moon.
- The townsfolk are the only living people in the game, and they must
  read as people at a glance, by a brazier's light across the square: warm
  weathered skin and warm cloth (russet and mustard wool, brown leather, a
  faded madder red), against the grey flesh and old bone of everything
  that attacks. They are built and painted to the same standard as the
  creatures: about a skeleton's height, a face, hands and clothes painted
  on their skins, darned and patched, worn but cared for.
- Each is told apart by silhouette first: the merchant a stooped old
  pedlar under a hood, a great pack and bedroll humped on his back; the
  trainer a broad, bald, grey-bearded old soldier standing square with
  his arms folded, mail at his shoulders and a sword at his hip.
- They are not statues: they breathe, shift their weight now and then,
  and turn their heads (and look down a little) to a player who comes
  within a few tiles in front of them. A player behind them is let be.
- The Town's things are working things, used every day: the merchant's
  stall (a counter of goods under a striped awning faded by the sun), the
  trainer's practice dummy (stuffed sacking on a stake, hacked about, a
  target rubbed on its chest in charcoal), and iron braziers on three
  legs.
- The braziers by the well are the Town's open fires. Their fire is the
  wall torch's, bigger: three tongues of flame over a bed of glowing
  coals, flickering a little quicker and deeper, and their light a shade
  deeper amber than a torch's, stronger and reaching further.
- A portal is a ring of old standing stone, runes cut round its face, on
  a rough plinth: about a tile wide and a little taller than a man. Inside
  it turns a sheet of light, deep in the middle and wound with brighter
  arms, a pale rim where it meets the stone. It opens by rising out of the
  floor and tearing open inside, a slit of light that widens to a disc and
  flares, then settles to a slow pulse.
- A portal's light is its own colour, cold pale sea-green ("Portal"), and
  nothing else in the game uses it but the waystone that opens one: it is
  far from firelight, from a bolt's blue-white and from every rarity's
  colour, so a portal is known at once across the dungeon's murk or the
  Town's moonlit square. It is the one light that pulses without being
  fire; it does so slowly.
- A waystone is a small piece of a portal: a rough standing stone of the
  ring's grey on a rough slab, the rune for a journey (raidho) cut in
  both its faces and lit from within by the portal's sea-green, whatever
  the stone's rarity, breathing slowly where it lies. Its icon is the same
  stone, the rune a stroke of the same light.

### 2.9 Open air **(proposed)**
The references spend as much time out of doors as under ground. The game
has one outdoor place, the Town at night; these rules are for the next.
- **Daylight is still restrained.** No postcard blue and no lawn green.
  The day sky is a hazy grey-blue, deeper overhead; an overcast one is
  flat slate with darker bellies; dusk is a rose-brown low down under
  grey. Under any of them the ground stays olive, ochre and umber.
- **Cloud is thin and torn**: long combed streaks and ragged banks, pale
  on the side toward the sun or moon and lost against the sky on the
  other, never a tidy puff. At night it shows only near the moon. The
  moon wears a soft ring of its own light, brightest against the disc
  and gone a little over a radius out, cooled to the hue of the sky
  round it. It is painted into the sky, not a bloom. (The Town's sky
  has both.)
- **Distance is layers of flat colour.** Far hills are plain silhouettes
  the colour of the haze, each layer paler than the one before, and a
  ridge is topped with a black line of trees cut out against the sky. The
  world fades into the horizon's colour, as the Town's does.
- **Trees are a trunk and cards.** A trunk of a few sides, thick and
  leaning, in dark furrowed bark; leaves as cut-out cards crossed through
  one another, dense clusters with sky showing between, dark olive in
  shade and a dull yellow-green where the light catches. A fir is a pole
  with stacked ragged skirts. Up close they are plainly flat, and that is
  right for the period.
- **Ground is painted, plants are cut out.** Grass is a texture, olive
  with straw in it, not blades; ferns, reeds, tall grass and weeds are
  cut-out cards standing at its edges and along walls. A path is packed
  earth that frays into the grass with no edge to it, and where carts go
  it is two ruts.
- **Water is dark and still**: an olive-black sheet, hardly see-through,
  with weed and lily pads lying on it as flat cards and reeds standing at
  its edge. It takes no mirror image; mist may lie on it (section 2.4).
- **Things stand in the open as they do in the square**: a statue on a
  plinth, a banner on a pole above the roofs, a sign hung out over a
  door, a great tree with a bench under it. Each is a silhouette first.

### 2.10 The frame
- The games of the period ran at 640x480 to 1024x768, so their pictures
  had far fewer lines of pixels than a window has now. The player may ask
  for that: the pause screen's Screen lines (spec section 4.9) draws the
  world in 720, 540, 480 or 360 lines and stretches it over the window,
  so its pixels show. It is off by default, and the look must hold up
  without it.
- **A coarse frame is not blocky texturing.** The frame is drawn smaller;
  what is drawn in it does not change. Textures are smoothed in it as
  ever (section 2.1), and a surface up close is still soft and smeared,
  only seen through bigger pixels. Blocky textures stay under "Never".
- Only the world goes coarse. The HUD, the screens, the map and all
  lettering are drawn over it at the window's own sharpness, and the field
  of view and the framing do not change.
- Its pixels stay square and crisp whatever the window's shape, and the
  seams between them are blended over one pixel of the screen, so no row
  or column looks wider than the next. That is all: no scanlines, no
  blur, no bent glass, no fringes of colour.

## 3. Never

- Blocky, nearest-neighbour pixel texturing in the 3D world. (A frame
  drawn in fewer lines, section 2.10, is allowed; blocky textures are not.)
- Bright saturated primaries, neon, or clean flat colour.
- Pure black fog or shadow, or pure white highlights.
- Bloom, lens flare, glossy reflections or any other modern post-effect.
  (The soft sheen of kept metal, section 2.5, is none of these.)
  Drawing the frame in fewer lines is of the period, not one of these.
- Recognisable characters, places, costumes, interface art or assets from an
  existing game.
