# Prompts: fight backgrounds and app icon

Written 9 Dec 2026.

## Fight close-up backgrounds (7)

The fight close-up shows two fighters standing on the ground in front of a wide backdrop. Today that backdrop is drawn in code (plain sky, hills, simple castle hall). One image per region replaces it.

**Layout rules (all 7):**
- Wide 16:9 landscape, about 1920 x 1080.
- Ground horizon at about 60% of the height from the top. The fighters stand there, at the left and right thirds.
- The lower 35% is mostly covered by the battle panels, so keep it simple ground.
- The centre stays open and calm: no tall objects in the middle, where the fighters clash.
- No characters, no text.

**Setup:** open a new chat and attach **"Pixel Art RPG Landmark Sprite Sheet.png"** as the style reference.

**Style line (start every prompt with it):**
```
STYLE REFERENCE: Match the attached sheet's pixel art style: same outline, shading with
light from the top-left, colour brightness and level of detail. Do NOT copy its objects.

Pixel art battle background for a tactics RPG fight scene, wide 16:9 landscape (about
1920x1080), side view at ground level. The ground horizon sits at about 60% of the
height; two fighters will stand on it at the left and right thirds, so the middle stays
open and calm with nothing tall in the centre. Foreground ground fills the lower part
and stays simple (it is mostly covered by the interface). Depth: detailed near ground,
softer and lighter distant layers. Detailed 32-bit era pixel art, no anti-aliasing,
no blur, no characters, no animals, no text, no border, no UI.
```

| # | Region | Prompt body (after the style line) |
|---|---|---|
| 1 | Meadow | `Scene: sunny green meadow; flat grassy ground with a few flowers and a dirt path; gentle rolling hills and scattered round trees in the distance; a small village roof far away on one side; bright blue sky with soft white clouds.` |
| 2 | Autumn | `Scene: autumn countryside; golden-green grass with fallen orange leaves; distant hills covered in orange, red and gold trees; a warm late-afternoon sky with soft peach clouds.` |
| 3 | Snow | `Scene: winter mountains; flat snowy ground with small drifts; distant snow-covered pine forests and tall white peaks; pale blue sky with light falling snow.` |
| 4 | Marsh | `Scene: misty swamp; dark muddy grass with puddles and reeds; drooping willow trees and twisted swamp trees in the mist behind; still murky water far back; grey-green overcast sky.` |
| 5 | Ash | `Scene: volcanic wasteland; dark ashen ground with cracks and faint glowing embers; burnt dead trees and a smoking volcano in the distance; dark red-orange sky with drifting ash.` |
| 6 | Desert | `Scene: desert; warm golden sand with gentle dunes; tall orange sandstone mesas and a few palm trees in the distance; hot pale yellow-blue sky with a bright sun.` |
| 7 | Castle hall | `Scene: inside a stone castle throne hall; flat grey flagstone floor with a red carpet running across the middle; tall stone walls with arched windows letting in light; red and blue banners and lit wall torches; pillars at the far left and far right only.` |

Files when added: `assets/backgrounds/fight_<region>.png`, plus its line in `BACKGROUNDS` (ui/portraits.rs). The game lines the image's 60% line up with the fighters' ground, so the horizon must be there.

| Region | Status |
|---|---|
| Meadow | Done (10 Dec): "Pixel Art Countryside Battle Meadow.png" |
| Autumn, Snow, Marsh, Ash, Desert, Castle hall | Done (10 Dec). Castle hall is used indoors and for arena bouts. All saved with a 256-colour palette (about 0.7 MB each) |

## App icon (1)

For the phone home screen and Google Play. Must read at a tiny size.

**Setup:** new chat, attach **Kael's portrait** (`assets/portraits/kael.png`).

```
App icon for a fantasy tactics RPG called Emberfall Tactics, square 1024x1024, pixel art
matching the attached portrait's style. The hero from the attached portrait shown from
the chest up, holding his sword raised, with a glowing orange ember / flame behind him,
on a deep royal blue background with a subtle gold border. Bold, simple, high contrast,
readable when shrunk to 48x48. Centred, no text, no letters, no rounded corners (the
phone adds them), no transparent background.
```

File when added: `assets/icon-512.png` (resized).
