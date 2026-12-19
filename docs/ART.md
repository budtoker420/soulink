# Dungeon Engine: art direction

This is the source of truth for how the game looks. It sits under section 4.8
of [SPEC.md](SPEC.md). Everything is still generated in code; this document
says what that code should aim at.

## 1. The look in one paragraph

A PC role-playing game from around 2001: low-polygon models with angular
silhouettes, small soft textures stretched over them and smoothed by the
graphics card, a muted palette of earth and stone, and light that comes from
fire. It is grim and worn rather than clean or cute. Small warm pools of
torchlight sit in a deep, brown-black murk. Nothing is pixel-art and nothing
is glossy.

The reference set is a folder of screenshots from games of that period, kept
out of the repository in `references/art-direction/`. They set the mood, the
palette, the level of detail and the craft: how much a texture shows, how a
character is built and shaded. We match that standard and copy none of their
characters, places, costumes or assets.

## 2. Rules

### 2.1 Texture and filtering
- Textures are **smoothed, not blocky**: bilinear filtering with blended mip
  levels. Up close a surface goes soft and slightly smeared, never into
  visible square pixels.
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
  800 to 1,600 triangles, a boss up to 2,000, a prop or weapon up to 500.
- Anything grown or worn round (limbs, skulls, bellies, cloth, turned
  wood) is **smooth-shaded**, so light rolls round it; anything cut or
  forged (stone blocks, plate edges, blades, boxes) keeps hard edges.
- Proportions are natural, not toy-like: a man is about seven heads tall,
  with shoulders, a waist, knees and elbows where they belong. Weapons are
  slightly over-thick so they read at a distance; bodies are not.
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
| Deep murk | `#15130f` | Fog and the far dark: what distance fades into |
| Night | `#232b3a` | Magic in shadow, moonlit accents |
| Frost | `#6f9fd0` | Magic, mana, moonlight accents |

### 2.4 Light and atmosphere
- **Darkness is the rule; firelight is the exception.** Fire is amber and
  lights a small pool, a few tiles across, that turns the brown stone gold.
  Everything outside it falls to a faint olive-brown ambient, never blue and
  never pure black: an unlit wall is a dim shape, not a hole, and the whole
  frame reads warm. The far field and the unlit stretches are near black.
- Fixed torches on the walls make pools of light with real dark between
  them: by four tiles from a torch its light is down to a few times the
  ambient. The player carries no light of their own by default: between
  the torches there is only the ambient, and a torch seen down a corridor
  is somewhere to make for. (A carried light, when the player is given
  one, is weaker and shorter than a wall torch.)
- Figures stay readable in the dark: creatures and loot get two and a half
  times the ambient of the walls, so away from the torches a figure is a
  dim shape against a darker wall, and in a torch's pool it is plainly
  lit. (A carried light reaches figures further than it reaches the walls.)
- Fog is the deep brown-black "Deep murk", never pure black: distance fades
  to dark rather than cutting off, and it is never brighter than an unlit
  wall, so the distance reads as deeper dark, not as a glowing haze.
- Flames flicker a little. Nothing else pulses or glows without a reason.

### 2.5 Creatures and gear
- Undead are pale, grey-green and stained; bone is tan and old, never white.
- Living enemies wear layered leather, cloth and dull plate in earth
  colours, with one accent colour that marks what they are.
- Tiers read at a glance from silhouette first (size, horns, pauldrons,
  crown) and accent colour second, not from a glow or an outline.
- Metal is dull. Steel is grey with a soft sheen, iron dark and rusty; no
  mirror highlights.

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

### 2.7 Interface
- The HUD is small and stays out of the way: slim bars in a dark, worked
  metal frame, a deep red fill for health and a cold blue for mana.
- Panels are dark and warm (aged wood, leather, tarnished bronze trim) with
  bone-coloured text. Item rarity is the only strong colour.
- Labels in the world are small and widely spaced.
- One lettering everywhere, HUD and full screens alike: the built-in pixel
  font, always in capitals, spaced by role. Small labels and notes two
  font pixels apart; numbers and lines of text one apart; titles and
  headings twice the size and wider still, as the arrival banner. The
  full screens set names and values at twice the labels' size, and an
  attribute's total at three times.

## 3. Never

- Blocky, nearest-neighbour pixel texturing in the 3D world.
- Bright saturated primaries, neon, or clean flat colour.
- Pure black fog or shadow, or pure white highlights.
- Bloom, lens flare, glossy reflections or any other modern post-effect.
- Recognisable characters, places, costumes or assets from an existing game.
