//! Character profile ("Status") screen: portrait, stats with bars, items, traits and bonds.
//! Shared by the battle screen and camp.

use macroquad::prelude::*;

use super::gfx::{self, rgb, UnitLook};
use super::widgets::*;
use crate::logic::unit::{Team, Unit, STAT_CAPS, STAT_NAMES};

/// The right panel's tab (0 = Items, 1 = Skills & Class), kept while paging units.
static PROFILE_TAB: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub enum ProfileExit {
    Stay,
    Prev,
    Next,
    Close,
}

/// The character's description: written for named characters, generic for the rest.
fn character_bio(un: &Unit) -> String {
    if let Some(b) = crate::logic::stories::bio(&un.name) {
        return b.to_string();
    }
    let class = un.class.name().to_lowercase();
    let a = if class.starts_with(['a', 'e', 'i', 'o', 'u']) { "An" } else { "A" };
    match un.team {
        Team::Player => format!("A hired {} who fights for pay and a share of the spoils. Loyal so long as the gold holds.", class),
        Team::Ally => format!("An allied {} fighting beside the March. Not under your command, but on your side.", class),
        Team::Enemy => format!("{} {} of the enemy forces.", a, class),
    }
}

/// Draws the profile for `un` full-screen. `bonds` are lines like "Brenna  B".
/// `paging`: show previous/next arrows.
pub fn draw(un: &Unit, bonds: &[String], input: &mut Input, time: f32, paging: bool) -> ProfileExit {
    let (w, h) = (screen_width(), screen_height());
    let u = ui_unit();
    let m = u * 0.6;
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.1, 0.72));
    let ink_team = if un.team == Team::Player { ALLY } else { BAD };

    // Left: portrait + name plate + level.
    let lw = (w * 0.3).max(u * 13.0);
    let left = Rect::new(m, m, lw, h - m * 2.0 - u * 3.2);
    window(left, 0.97);
    // Record lines under HP (healers get a healing line; arena fighters a medal):
    // the portrait gives up room for each extra line.
    let kinds = un.class.info().kinds;
    let heals = kinds.contains(&crate::logic::unit::WeaponKind::Staff);
    let extra = if un.team == Team::Player { 1 + (un.record.arena_wins > 0) as i32 } else { 0 };
    // Everything under the portrait needs about 11.4 units plus the record lines;
    // the portrait takes what is left (so nothing drops out of the panel).
    let below = u * 9.8 + extra as f32 * u * 1.0;
    let ps = (left.w - u * 2.4).min(left.h * 0.55).min(left.h - u * 1.2 - below).max(u * 3.0);
    let px = left.x + (left.w - ps) / 2.0;
    gfx::draw_portrait_of(&un.name, Some(UnitLook::of(un)), px, left.y + u * 1.2, ps);
    let mut y = left.y + u * 1.2 + ps + u * 0.6;
    let plate = Rect::new(left.x + u * 1.0, y, left.w - u * 2.0, u * 2.0);
    gradient(plate, Color::new(0.36, 0.5, 0.92, 1.0), Color::new(0.18, 0.26, 0.66, 1.0));
    draw_rectangle_lines(plate.x, plate.y, plate.w, plate.h, 2.0, Color::new(0.82, 0.88, 1.0, 1.0));
    text_centered(&un.name, plate.x + plate.w / 2.0, plate.y + u * 1.42, u * 1.1, Color::new(1.0, 1.0, 1.0, 1.0));
    y += u * 3.1;
    let lx = left.x + u * 1.3;
    let lr = left.x + left.w - u * 1.3;
    let role = if un.is_lord && !un.class.name().contains("lord") && !un.class.name().contains("Lord") {
        format!("{} (Leader)", un.class.name())
    } else if un.is_boss {
        format!("{} (Boss)", un.class.name())
    } else {
        un.class.name().to_string()
    };
    text(&role, lx, y, u * 0.85, ink_team);
    y += u * 1.2;
    text(&format!("Lv {}", un.level), lx, y, u * 0.95, INK);
    if un.team == Team::Player {
        text_right(&format!("EXP {}/100", un.xp), lr, y, u * 0.85, DIM);
    }
    y += u * 0.7;
    hp_bar(lx, y, lr - lx, u * 0.6, un.hp, un.stats.hp);
    y += u * 1.6;
    text(&format!("HP {}/{}", un.hp, un.stats.hp), lx, y, u * 0.9, INK);
    text_right(&format!("Mov {}", un.mov()), lr, y, u * 0.9, INK);
    if un.team == Team::Player {
        let r = un.record;
        y += u * 1.15;
        let ink = rgb(190, 214, 255);
        // Healers lead with their heals; everyone shows kills, battles and MVP.
        let line = if heals {
            format!("Heals {}  Kills {}  Battles {}  MVP {}", r.heals, r.kills, r.battles, r.mvp)
        } else {
            format!("Kills {}   Battles {}   MVP {}", r.kills, r.battles, r.mvp)
        };
        let size = (u * 0.72).min(u * 0.72 * (lr - lx) / text_w(&line, u * 0.72).max(1.0));
        text(&line, lx, y, size, ink);
        if r.arena_wins > 0 {
            // Arena trophy: rank and bouts won.
            let rank = crate::logic::unit::arena_rank(r.arena_wins);
            let col = [rgb(205, 127, 50), rgb(200, 205, 215), rgb(250, 204, 70)][rank];
            y += u * 0.95;
            draw_circle(lx + u * 0.3, y - u * 0.25, u * 0.3, col);
            text(&format!("Arena: {} ({} {})", crate::logic::unit::ARENA_RANKS[rank], r.arena_wins, if r.arena_wins == 1 { "win" } else { "wins" }), lx + u * 0.9, y, u * 0.68, col);
        }
    }

    // Middle: stats as a clean two-column grid (value and growth), then battle numbers.
    let mx = left.x + left.w + m;
    let mw = ((w - mx - m) * 0.52).floor();
    let mid = Rect::new(mx, m, mw, left.h);
    window(mid, 0.97);
    text("Stats", mid.x + u * 1.2, mid.y + u * 1.8, u, ACCENT);
    let st = un.stats.to_array();
    let inner_x = mid.x + u * 1.2;
    let inner_w = mid.w - u * 2.4;
    let col_gap = u * 1.0;
    let half = (inner_w - col_gap) / 2.0;
    let rh = ((mid.h - u * 13.0) / 3.0).clamp(u * 1.5, u * 2.1);
    let rows_top = mid.y + u * 2.6;
    // Two columns of three: Str/Mag, Skl, Spd | Lck, Def, Res. Name left, value right.
    for k in 0..6 {
        let i = k + 1;
        let (c, row) = (k / 3, k % 3);
        let cx = inner_x + c as f32 * (half + col_gap);
        let ry = rows_top + row as f32 * rh;
        let stripe = Rect::new(cx, ry + rh * 0.08, half, rh * 0.84);
        draw_rectangle(stripe.x, stripe.y, stripe.w, stripe.h, Color::new(0.05, 0.07, 0.2, if row % 2 == 0 { 0.55 } else { 0.35 }));
        let base = ry + rh * 0.66;
        let name = if i == 1 { un.pow_label() } else { STAT_NAMES[i] };
        // Stat icon, then the name.
        let is = (rh * 0.62).min(u * 1.3);
        let drawn = crate::ui::sprites::stat_icon(name).is_some_and(|n| crate::ui::sprites::draw_ui_icon(n, cx + u * 0.3, stripe.y + (stripe.h - is) / 2.0, is, WHITE));
        let nx = if drawn { cx + u * 0.3 + is + u * 0.3 } else { cx + u * 0.5 };
        text(name, nx, base, u * 0.85, rgb(170, 186, 230));
        // A capped stat shows in gold.
        let capped = st[i] >= STAT_CAPS[i];
        text_right(&st[i].to_string(), cx + half - u * 0.5, base + u * 0.05, u * 1.1, if capped { ACCENT } else { INK });
    }
    let mut y = rows_top + 3.0 * rh + u * 0.6;
    // Battle numbers with the equipped weapon (open ground, no foe), as small boxes.
    {
        let (atk, hit, avo, crit) = crate::logic::combat::sheet(un);
        let f = |v: Option<i32>| v.map_or("-".to_string(), |n| n.to_string());
        // Healers who can't attack show how much their staff heals instead.
        let heal = un.staff().map(|st| crate::logic::combat::heal_amount(un, &st));
        let cells: Vec<(&str, String)> = match (atk, heal) {
            (None, Some(hp)) => vec![("Heal", hp.to_string()), ("Avo", avo.to_string())],
            (Some(_), Some(hp)) => vec![("Atk", f(atk)), ("Hit", f(hit)), ("Avo", avo.to_string()), ("Heal", hp.to_string())],
            _ => vec![("Atk", f(atk)), ("Hit", f(hit)), ("Avo", avo.to_string()), ("Crit", f(crit))],
        };
        text("Battle", inner_x, y + u * 0.2, u * 0.8, ACCENT);
        y += u * 0.7;
        let gap = u * 0.5;
        let n = cells.len().max(1) as f32;
        let bw = (inner_w - gap * (n - 1.0)) / n;
        let bh = u * 2.7;
        for (k, (name, v)) in cells.iter().enumerate() {
            let b = Rect::new(inner_x + k as f32 * (bw + gap), y, bw, bh);
            draw_rectangle(b.x, b.y, b.w, b.h, Color::new(0.05, 0.07, 0.2, 0.75));
            draw_rectangle_lines(b.x, b.y, b.w, b.h, 1.5, Color::new(0.6, 0.7, 1.0, 0.35));
            // Label on top, value below, like a character sheet.
            draw_rectangle(b.x, b.y, b.w, u * 0.95, Color::new(0.3, 0.38, 0.75, 0.35));
            text_centered(name, b.x + b.w / 2.0, b.y + u * 0.7, u * 0.62, rgb(190, 206, 245));
            text_centered(v, b.x + b.w / 2.0, b.y + u * 2.15, u * 1.1, ACCENT);
        }
        y += bh;
    }
    let battle_end = y;

    // Under the stats: who this character is. It uses the room left below the
    // battle boxes, shrinking (and at worst cutting with "...") rather than overlapping.
    let bio = character_bio(un);
    let room_top = battle_end + u * 1.3;
    // The last line ends clear of the frame (long French / Russian bios touched it).
    let text_bottom = mid.y + mid.h - u * 1.1;
    let room = text_bottom - room_top;
    let mut size = u * 0.74;
    let mut lines = wrap(&bio, mid.w - u * 2.4, size);
    while size > u * 0.56 && lines.len() as f32 * size * 1.28 > room {
        size -= u * 0.04;
        lines = wrap(&bio, mid.w - u * 2.4, size);
    }
    let lh = size * 1.28;
    let fit = ((room / lh).floor() as usize).max(1);
    if lines.len() > fit {
        lines.truncate(fit);
        if let Some(l) = lines.last_mut() {
            l.push_str(" ...");
        }
    }
    let mut ty = text_bottom - size - (lines.len() as f32 - 1.0) * lh;
    draw_line(mid.x + u * 1.2, ty - size * 1.55, mid.x + mid.w - u * 1.2, ty - size * 1.55, 1.0, rgb(90, 110, 170));
    for l in lines {
        text(&l, mid.x + u * 1.2, ty, size, rgb(200, 218, 255));
        ty += lh;
    }

    // Right: two tabs, Items (5 fixed slots + weapon ranks) and Skills & Class
    // (skill, class notes, bonds), so a full bag or a long skill never overflows.
    use std::sync::atomic::Ordering;
    let rx = mid.x + mid.w + m;
    let right = Rect::new(rx, m, w - rx - m, left.h);
    window(right, 0.97);
    let tab = PROFILE_TAB.load(Ordering::Relaxed);
    let tab_h = (u * 2.0).floor();
    let tab_w = (right.w - u * 2.4 - u * 0.3) / 2.0;
    for (k, label) in ["Items", "Skills & Class"].iter().enumerate() {
        let r = Rect::new(right.x + u * 1.2 + k as f32 * (tab_w + u * 0.3), right.y + u * 0.8, tab_w, tab_h);
        let on = tab == k as u8;
        if !super::sprites::ui_tab(r, on) {
            let (top, bot) = if on { (rgb(96, 128, 226), rgb(50, 70, 160)) } else { (rgb(60, 66, 110), rgb(36, 40, 74)) };
            gradient(r, top, bot);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, if on { rgb(230, 210, 140) } else { rgb(120, 126, 170) });
        }
        let size = super::widgets::shrink_to(label, r.w - u * 0.8, u * 0.8);
        text_centered(label, r.x + r.w / 2.0, r.y + r.h * 0.66, size, if on { INK } else { DIM });
        if input.tapped_in(r) {
            PROFILE_TAB.store(k as u8, Ordering::Relaxed);
        }
    }
    let x0 = right.x + u * 1.2;
    let x1 = right.x + right.w - u * 1.2;
    let tw = x1 - x0;
    let top = right.y + u * 0.8 + tab_h + u * 1.2;
    let bottom = right.y + right.h - u * 0.6;
    if tab == 0 {
        // Five fixed slots: the layout never moves, empty ones say so.
        let kinds = un.class.info().kinds;
        let ranks_h = u * 1.3 + kinds.len() as f32 * u * 1.25;
        let ih = ((bottom - top - ranks_h - u * 0.8) / crate::logic::items::MAX_ITEMS as f32).clamp(u * 0.95, u * 1.25);
        let eq = un.weapon_index();
        let mut y = top + u * 0.4;
        for slot in 0..crate::logic::items::MAX_ITEMS {
            let base = y + ih * 0.55;
            if slot > 0 {
                draw_line(x0, y - ih * 0.12, x1, y - ih * 0.12, 1.0, Color::new(0.6, 0.7, 1.0, 0.12));
            }
            match un.items.get(slot) {
                Some(it) => {
                    let c = if Some(slot) == eq { ACCENT } else if un.can_use(it.id) { INK } else { DIM };
                    let mark = if Some(slot) == eq { "* " } else { "" };
                    let label = format!("{}{}", mark, super::i18n::tr(&it.name()));
                    let icon = (ih * 0.9).min(u * 1.25);
                    gfx::draw_item_icon(it.id, x0 - u * 0.2, base - icon * 0.8, icon);
                    // Right columns: rank needed, then uses; the name shrinks to fit before them.
                    let uses_w = text_w("60/60", u * 0.75);
                    if it.id.unbreakable() {
                        // Never breaks: an infinity sign in the uses column.
                        let r = u * 0.2;
                        let (ix, iy) = (x1 - uses_w / 2.0, base - u * 0.27);
                        draw_circle_lines(ix - r * 0.95, iy, r, 2.0, c);
                        draw_circle_lines(ix + r * 0.95, iy, r, 2.0, c);
                    } else {
                        text_right(&format!("{}/{}", it.uses, it.id.info().uses), x1, base, u * 0.75, c);
                    }
                    let rank_w = text_w("(E)", u * 0.75) + u * 0.5;
                    if it.weapon().is_some() {
                        let need = crate::logic::unit::RANK_NAMES[crate::logic::items::rank_needed(it.id)];
                        text_right(&format!("({})", need), x1 - uses_w - u * 0.5, base, u * 0.75, if c == DIM { DIM } else { rgb(150, 170, 230) });
                    }
                    let name_x = x0 + icon + u * 0.3;
                    let room = (x1 - uses_w - rank_w - u * 0.6) - name_x;
                    // Shrink a long name a little, then shorten it with ".." rather than go tiny.
                    let size = (u * 0.85).min(u * 0.85 * room / text_w(&label, u * 0.85).max(1.0)).max(u * 0.66);
                    let mut shown = label.clone();
                    if text_w(&shown, size) > room {
                        let chars: Vec<char> = label.chars().collect();
                        let mut n = chars.len();
                        while n > 3 {
                            n -= 1;
                            let cut: String = chars[..n].iter().collect::<String>().trim_end().to_string() + "..";
                            shown = cut;
                            if text_w(&shown, size) <= room {
                                break;
                            }
                        }
                    }
                    text(&shown, name_x, base, size, c);
                }
                None => {
                    let msg = if slot == 0 && un.items.is_empty() { "No items" } else { "(empty)" };
                    text(msg, x0 + u * 1.4, base, u * 0.7, Color::new(0.6, 0.65, 0.85, 0.6));
                }
            }
            y += ih;
        }
        // Weapon ranks for every weapon type the class uses.
        let mut y = (y + u * 0.8).min(bottom - ranks_h);
        text("Weapon Ranks", x0, y, u * 0.85, ACCENT);
        y += u * 1.1;
        for k in kinds {
            let r = un.rank(*k);
            // Weapon icon, name, then the rank letter on its badge (bronze to gold).
            use crate::logic::unit::WeaponKind as W;
            let icon = match k {
                W::Sword => "w_sword",
                W::Lance => "w_lance",
                W::Axe => "w_axe",
                W::Bow => "w_bow",
                W::Magic => "w_tome",
                W::Staff => "w_staff",
                W::Fist => "w_fist",
                W::Dragon => "w_dragon",
                W::Siege => "w_siege",
            };
            let is = u * 0.95;
            let has_icon = crate::ui::sprites::draw_ui_icon(icon, x0, y - is * 0.78, is, WHITE);
            let nx = if has_icon { x0 + is + u * 0.25 } else { x0 };
            text(k.name(), nx, y, u * 0.75, INK);
            let letter = crate::logic::unit::RANK_NAMES[r];
            let (badge, tint) = match letter {
                "S" => ("badge_s", WHITE),
                "A" => ("badge_a", WHITE),
                "B" => ("badge_b", WHITE),
                "C" => ("badge_c", WHITE),
                "D" => ("badge_d", WHITE),
                _ => ("badge_d", Color::new(0.6, 0.6, 0.65, 1.0)),
            };
            let bs = u * 1.15;
            let bxr = x0 + u * 5.0;
            if crate::ui::sprites::draw_ui_icon(badge, bxr, y - bs * 0.75, bs, tint) {
                text_centered(letter, bxr + bs / 2.0, y - bs * 0.75 + bs * 0.68, u * 0.75, WHITE);
            } else {
                text(letter, x0 + u * 4.4, y, u * 0.9, ACCENT);
            }
            let bx = x0 + u * 6.5;
            let bw = x1 - bx;
            draw_rectangle(bx, y - u * 0.5, bw, u * 0.4, rgb(14, 18, 40));
            match un.rank_progress(*k) {
                Some((cur, need)) => draw_rectangle(bx + 1.0, y - u * 0.5 + 1.0, (bw - 2.0) * cur as f32 / need.max(1) as f32, u * 0.4 - 2.0, rgb(120, 200, 255)),
                None => draw_rectangle(bx + 1.0, y - u * 0.5 + 1.0, bw - 2.0, u * 0.4 - 2.0, rgb(250, 200, 80)),
            }
            y += u * 1.25;
        }
    } else {
        // Skill, class notes and bonds; anything that would run past the panel is cut
        // with an ellipsis rather than drawn outside it.
        let sz = u * 0.7;
        let lh = u * 0.85;
        let mut lines: Vec<(String, f32, Color, bool, bool)> = Vec::new(); // text, size, colour, bullet, indent
        if let Some(sk) = un.skill {
            lines.push((format!("Skill: {}", sk.name()), u * 0.85, ACCENT, false, false));
            for l in wrap(sk.description(), tw, sz) {
                lines.push((l, sz, INK, false, false));
            }
            lines.push((String::new(), u * 0.4, INK, false, false));
        }
        // The class name, level and Move are on the left panel; here only what the class can do.
        lines.push(("Class abilities".into(), u * 0.85, ACCENT, false, false));
        for note in un.class_notes() {
            for (k, l) in wrap(&note, tw - u * 0.6, sz).into_iter().enumerate() {
                lines.push((l, sz, INK, k == 0, true));
            }
        }
        if !bonds.is_empty() {
            lines.push((String::new(), u * 0.4, INK, false, false));
            lines.push(("Bonds".into(), u * 0.85, ACCENT, false, false));
            // Partners on wrapped lines ("Brenna B · Tamsin C"), at most three lines.
            let joined = bonds.iter().map(|b| b.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(",  ");
            let mut wrapped = wrap(&joined, tw, sz);
            if wrapped.len() > 3 {
                wrapped.truncate(3);
                if let Some(last) = wrapped.last_mut() {
                    last.push_str(" ...");
                }
            }
            for l in wrapped {
                lines.push((l, sz, GOOD, false, false));
            }
        }
        let mut y = top + u * 0.2;
        for (k, (t, size, c, bullet, indent)) in lines.iter().enumerate() {
            let step = if *size >= u * 0.85 { u * 1.05 } else { lh };
            if y + step > bottom && k + 1 < lines.len() {
                text("...", x0, y, sz, DIM);
                break;
            }
            if *bullet {
                draw_rectangle(x0, y - u * 0.4, u * 0.25, u * 0.25, rgb(150, 170, 230));
            }
            if !t.is_empty() {
                text(t, if *indent { x0 + u * 0.6 } else { x0 }, y, *size, *c);
            }
            y += if t.is_empty() { *size } else { step };
        }
    }

    // Bottom bar: < Close >
    let bh = u * 2.3;
    let by = h - m - bh;
    let bw = u * 6.0;
    let mut out = ProfileExit::Stay;
    if paging && button(input, Rect::new(m, by, bw, bh), "<", ButtonStyle::Normal, u * 1.2) {
        out = ProfileExit::Prev;
    }
    if button(input, Rect::new((w - bw * 1.6) / 2.0, by, bw * 1.6, bh), "Close", ButtonStyle::Primary, u) {
        out = ProfileExit::Close;
    }
    if paging && button(input, Rect::new(w - m - bw, by, bw, bh), ">", ButtonStyle::Normal, u * 1.2) {
        out = ProfileExit::Next;
    }
    let _ = time;
    out
}
