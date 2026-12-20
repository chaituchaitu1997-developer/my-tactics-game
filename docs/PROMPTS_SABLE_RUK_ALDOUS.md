# Prompts: Sable and Ruk portraits, Aldous's own sprite sheet

Written 19 Dec 2026.

| # | Image | Chat | Attach (in this order) | Save as (Downloads) | Goes to |
|---|---|---|---|---|---|
| 1 | Sable + Ruk portraits (one sheet, 2 busts) | New chat | `assets/portraits/varga.png`, then `assets/portraits/grell.png` | "Sable Ruk portraits (final).png" | `assets/portraits/sable.png`, `assets/portraits/ruk.png` |
| 2 | Aldous sprite sheet, 13 poses | New chat | `~/Downloads/Pixel-Art Bishop Sprite Sheet.png` (the generic Bishop you chose), then `assets/portraits/aldous.png` | "Aldous sheet (final).png" | `assets/units/aldous/` (his own set; everyone else keeps the generic Bishop) |

Never ask the tool to edit an image; for a broken pose or face, ask for just that one again and it gets spliced in.

## 1. Sable and Ruk portraits

Who they are:
- **Sable** (Chapter 3, Mercenary, sword): leads the Legion vanguard that comes to burn Hollowmere. Line: "Burn the village. Leave nothing the boy can use." Cold, professional, cruel.
- **Ruk** (Chapter 12, Warrior, axe): holds the Cinder River bridges for the Legion. Line: "Hold them at the river!" A loud, huge, brutal field captain.

Check before using:

| Good | Ask again |
|---|---|
| Same painting style, framing and size as Varga / Grell | Different style, full body, or tiny head |
| Legion colours: dark red and black cloth, steel | Blue cloth (these are personal portraits, not recoloured) |
| Clear space between the two busts, transparent background | Busts touching; drawn checkerboard |

```
STYLE REFERENCE: Match the attached portraits exactly: same pixel-art painting style,
same bust framing (head and shoulders, facing slightly right, like the references),
same lighting, outline, colour brightness, level of detail and canvas size. Do NOT copy
those people; draw the two new characters described below.

Two portraits side by side on one sheet, clear empty space between them, both the same
size and scale. Each: a bust (head and shoulders) on a plain transparent background,
about 256x256, centred, no frame, no border, no text, no name. Real transparency, NOT a
drawn checkerboard (if transparency is impossible, plain flat magenta #FF00FF).

They are officers of the Ashen Legion: their cloth is DARK RED and BLACK, armour is dark
steel, no blue anywhere.

1. SABLE, Legion vanguard captain and sell-sword (sword user). A lean woman in her
   thirties, sharp cold features, short black hair swept back with one grey streak,
   a thin scar through one eyebrow, narrow unimpressed eyes, thin mouth. Black leather
   jerkin over a dark red tunic, one dark steel pauldron on the left shoulder with a
   small ember-shaped Legion badge, the grip of a sword visible over her shoulder.
   Expression: calm and merciless, like she is giving a routine order.

2. RUK, Legion field captain (great axe user). A huge, broad man in his forties, shaved
   head, thick neck, heavy brow, short dark beard braided into one tie, a broken nose,
   small fierce eyes, mouth open as if shouting an order. Dark steel plate collar and
   massive shoulder guards over a dark red surcoat with black fur trim, the head of a
   big double-bladed axe rising behind one shoulder.
   Expression: loud, aggressive, sure of himself.
```

## 2. Aldous: new portrait (chosen 19 Dec instead of a sprite sheet)

Sable and Ruk: DONE 19 Dec. For Aldous the owner chose to make his portrait match the
generic young Bishop sprite instead of drawing him his own sprites. On install, change the
two "old" lines in `src/logic/stories.rs` (support talk and bio).

New chat. Attach `assets/portraits/brenna.png` first, then `~/Downloads/Pixel-Art Bishop Sprite Sheet.png`.

```
STYLE REFERENCE: The FIRST attached image (the portrait) is ONLY the style reference.
Match it exactly: same pixel-art painting style, same bust framing (head and shoulders,
facing slightly right), same lighting, outline, colour brightness, level of detail and
canvas size. Do NOT copy that person.

The SECOND attached image (the bishop sprite sheet) is the character to draw: the same
young man with the same face, hair, outfit and colours, painted as a detailed portrait.

One portrait: a bust (head and shoulders) on a plain transparent background, about
256x256, centred, no frame, no border, no text, no name. Real transparency, NOT a drawn
checkerboard (if transparency is impossible, plain flat magenta #FF00FF).

Character: ALDOUS, the young abbot of a remote mountain monastery and keeper of its
chronicle. A man in his late twenties with the same face and hair as the sprite, calm
thoughtful eyes, a gentle but serious expression, a scholar more than a fighter.
He wears the same tall BLUE bishop's mitre with gold edging, WHITE robes with GOLD trim,
and the BLUE stole over both shoulders as in the sprite. The golden sun-topped staff
rests against his shoulder, its top visible at the side.

Colours: the mitre and stole are solid royal blue (#2F5FD0) with lighter and darker
shades of that same blue. Nothing else blue: eyes brown or hazel, no blue glow or gems.
```
