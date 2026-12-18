# Dungeon Engine: art direction

This is the source of truth for how the game looks. It sits under section 4.8
of [SPEC.md](SPEC.md). Everything is still generated in code; this document
says what that code should aim at.

## 1. The look in one paragraph

A PC role-playing game from around 2001: low-polygon models with angular
silhouettes, small soft textures stretched over them and smoothed by the
graphics card, a muted palette of earth and stone, and light that comes from
fire. It is grim and worn rather than clean or cute. Warm pools of torchlight
sit in a cold, murky dark. Nothing is pixel-art and nothing is glossy.

The reference set is a folder of screenshots from games of that period, kept
out of the repository in `references/art-direction/`. They set the mood, the
palette and the level of detail. We copy none of their characters, places,
costumes or assets.

## 2. Rules

### 2.1 Texture and filtering
- Textures are **smoothed, not blocky**: bilinear filtering with blended mip
  levels. Up close a surface goes soft and slightly smeared, never into
  visible square pixels.
- Textures are small for what they cover (about 128 px for a whole wall tile),
  so detail is broad: big shapes, stains and worn edges, not fine grain.
- Textures look **painted**: soft-edged shapes, shading painted into the
  texture (darker joints, lighter worn edges, grime gathering low down), and
  slow drifts of hue across the surface. No per-pixel static, no hard
  one-pixel outlines.
- Detail on characters and gear is painted into the texture (straps, rivets,
  mail, trim) in preference to modelling it.

### 2.2 Shape
- Low polygon counts, flat facets, strong and readable silhouettes. Limbs
  and weapons are slightly over-thick so they read at a distance.
- Stonework is big, irregular, hand-cut blocks, not even brick. Timber is
  heavy, rough and weathered. Rock is layered and broken.

### 2.3 Colour
- Earth and stone carry the image: umber, ochre, olive, moss and slate. Keep
  them desaturated and in the low-to-middle of the brightness range.
- Saturated colour is rare and means something: fire, blood, magic, a
  rarity colour on an item, a faction or rank colour on cloth.
- No pure black and no pure white anywhere in the world. The darkest dark
  has a cold tint; the brightest bright is the heart of a flame.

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
| Night | `#232b3a` | Cold ambient light, deep fog, magic in shadow |
| Frost | `#6f9fd0` | Magic, mana, moonlight accents |

### 2.4 Light and atmosphere
- **Warm against cold.** Fire is orange and lights a small pool. Everything
  outside it falls to a cold blue-grey ambient, dim but not black: shapes
  stay faintly readable in the dark.
- Fixed torches on the walls make pools of light with dark between them.
  The player's own light is weaker than a wall torch, so the lit and unlit
  stretches of a floor feel different.
- Fog is a murky dark colour, never black: distance fades to haze rather
  than cutting off.
- Flames flicker a little. Nothing else pulses or glows without a reason.

### 2.5 Creatures and gear
- Undead are pale, grey-green and stained; bone is tan and old, never white.
- Living enemies wear layered leather, cloth and dull plate in earth
  colours, with one accent colour that marks what they are.
- Tiers read at a glance from silhouette first (size, horns, pauldrons,
  crown) and accent colour second, not from a glow or an outline.
- Metal is dull. Steel is grey with a soft sheen, iron dark and rusty; no
  mirror highlights.

### 2.6 Interface
- The HUD is small and stays out of the way: slim bars in a dark, worked
  metal frame, a deep red fill for health and a cold blue for mana.
- Panels are dark and warm (aged wood, leather, tarnished bronze trim) with
  bone-coloured text. Item rarity is the only strong colour.
- Labels in the world are small and widely spaced.

## 3. Never

- Blocky, nearest-neighbour pixel texturing in the 3D world.
- Bright saturated primaries, neon, or clean flat colour.
- Pure black fog or shadow, or pure white highlights.
- Bloom, lens flare, glossy reflections or any other modern post-effect.
- Recognisable characters, places, costumes or assets from an existing game.
