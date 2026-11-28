//! Character profile ("Status") screen: portrait, stats with bars, items, traits and bonds.
//! Shared by the battle screen and camp.

use macroquad::prelude::*;

use super::gfx::{self, rgb, UnitLook};
use super::widgets::*;
use crate::logic::unit::{Team, Unit, STAT_CAPS, STAT_NAMES};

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
    let ps = (left.w - u * 2.4).min(left.h * 0.5);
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
        text(&format!("Kills {}   Battles {}   MVP {}", r.kills, r.battles, r.mvp), lx, y, u * 0.72, rgb(190, 214, 255));
    }

    // Middle: stats with bars.
    let mx = left.x + left.w + m;
    let mw = ((w - mx - m) * 0.52).floor();
    let mid = Rect::new(mx, m, mw, left.h);
    window(mid, 0.97);
    text("Stats", mid.x + u * 1.2, mid.y + u * 1.8, u, ACCENT);
    let st = un.stats.to_array();
    let gr = un.growths.to_array();
    let mut y = mid.y + u * 3.3;
    let bar_x = mid.x + u * 5.2;
    let bar_w = mid.w - u * 9.6;
    let row = ((mid.h - u * 4.2) / 6.6).min(u * 1.9);
    for i in 1..7 {
        let name = if i == 1 { un.pow_label() } else { STAT_NAMES[i] };
        text(name, mid.x + u * 1.2, y + u * 0.3, u * 0.9, DIM);
        text_right(&st[i].to_string(), bar_x - u * 0.5, y + u * 0.3, u * 0.95, INK);
        let frac = (st[i] as f32 / STAT_CAPS[i] as f32).clamp(0.0, 1.0);
        draw_rectangle(bar_x, y - u * 0.25, bar_w, u * 0.55, rgb(14, 18, 40));
        gradient(Rect::new(bar_x + 1.0, y - u * 0.25 + 1.0, (bar_w - 2.0) * frac, u * 0.55 - 2.0), Color::new(0.98, 0.86, 0.42, 1.0), Color::new(0.82, 0.56, 0.18, 1.0));
        if un.team == Team::Player {
            text_right(&format!("{}%", gr[i]), mid.x + mid.w - u * 1.1, y + u * 0.3, u * 0.7, rgb(150, 170, 230));
        }
        y += row;
    }
    // Battle numbers with the equipped weapon (open ground, no foe).
    {
        let (atk, hit, avo, crit) = crate::logic::combat::sheet(un);
        let f = |v: Option<i32>| v.map_or("-".to_string(), |n| n.to_string());
        let cells = [("Atk", f(atk)), ("Hit", f(hit)), ("Avo", avo.to_string()), ("Crit", f(crit))];
        // Spread the four cells over the width, but never let one run into the next.
        let widths: Vec<f32> = cells.iter().map(|(n, v)| text_w(n, u * 0.75) + u * 0.35 + text_w(v, u * 0.85)).collect();
        let room = mid.w - u * 2.4;
        let gap = ((room - widths.iter().sum::<f32>()) / 3.0).max(u * 0.6);
        let by = y + u * 0.2;
        let mut cx = mid.x + u * 1.2;
        for ((name, v), wdt) in cells.iter().zip(&widths) {
            text(name, cx, by, u * 0.75, DIM);
            text(v, cx + text_w(name, u * 0.75) + u * 0.35, by, u * 0.85, ACCENT);
            cx += wdt + gap;
        }
    }

    // Under the stats: who this character is.
    let bio = character_bio(un);
    let lines = wrap(&bio, mid.w - u * 2.4, u * 0.74);
    let mut ty = mid.y + mid.h - u * 0.9 - (lines.len() as f32 - 1.0) * u * 0.95;
    draw_line(mid.x + u * 1.2, ty - u * 1.15, mid.x + mid.w - u * 1.2, ty - u * 1.15, 1.0, rgb(90, 110, 170));
    for l in lines {
        text(&l, mid.x + u * 1.2, ty, u * 0.74, rgb(200, 218, 255));
        ty += u * 0.95;
    }

    // Right: items and bonds.
    let rx = mid.x + mid.w + m;
    let right = Rect::new(rx, m, w - rx - m, left.h);
    window(right, 0.97);
    text("Items", right.x + u * 1.2, right.y + u * 1.8, u, ACCENT);
    let mut y = right.y + u * 3.2;
    let eq = un.weapon_index();
    for (i, it) in un.items.iter().enumerate() {
        let c = if Some(i) == eq { ACCENT } else if un.can_use(it.id) { INK } else { DIM };
        let mark = if Some(i) == eq { "* " } else { "  " };
        let label = format!("{}{}", mark, it.name());
        let size = (u * 0.85).min(u * 0.85 * (right.w - u * 7.6) / text_w(&label, u * 0.85).max(1.0));
        gfx::draw_item_icon(it.id, right.x + u * 1.0, y - u * 1.0, u * 1.25);
        text(&label, right.x + u * 2.6, y, size, c);
        text_right(&format!("{}/{}", it.uses, it.id.info().uses), right.x + right.w - u * 1.2, y, u * 0.8, c);
        if it.weapon().is_some() {
            // The weapon rank this item needs.
            let need = crate::logic::unit::RANK_NAMES[crate::logic::items::rank_needed(it.id)];
            text_right(&format!("({})", need), right.x + right.w - u * 4.4, y, u * 0.8, if c == DIM { DIM } else { rgb(150, 170, 230) });
        }
        y += u * 1.25;
    }
    if un.items.is_empty() {
        text("No items", right.x + u * 1.2, y, u * 0.8, DIM);
        y += u * 1.25;
    }
    y += u * 0.6;
    text("Weapon Ranks", right.x + u * 1.2, y, u * 0.85, ACCENT);
    y += u * 1.15;
    for k in un.class.info().kinds {
        let r = un.rank(*k);
        text(k.name(), right.x + u * 1.2, y, u * 0.75, INK);
        text(crate::logic::unit::RANK_NAMES[r], right.x + u * 5.6, y, u * 0.95, ACCENT);
        let bx = right.x + u * 7.0;
        let bw = right.w - u * 8.2;
        draw_rectangle(bx, y - u * 0.5, bw, u * 0.4, rgb(14, 18, 40));
        match un.rank_progress(*k) {
            Some((cur, need)) => draw_rectangle(bx + 1.0, y - u * 0.5 + 1.0, (bw - 2.0) * cur as f32 / need.max(1) as f32, u * 0.4 - 2.0, rgb(120, 200, 255)),
            None => draw_rectangle(bx + 1.0, y - u * 0.5 + 1.0, bw - 2.0, u * 0.4 - 2.0, rgb(250, 200, 80)),
        }
        y += u * 0.95;
    }
    let bottom = right.y + right.h - u * 0.5;
    let sz = u * 0.68;
    let lh = u * 0.82;
    let tw = right.w - u * 2.4;
    // Personal skill.
    y += u * 0.5;
    match un.skill {
        Some(sk) => {
            text(&format!("Skill: {}", sk.name()), right.x + u * 1.2, y, u * 0.85, ACCENT);
            y += u * 1.0;
            for l in wrap(sk.description(), tw, sz) {
                if y < bottom {
                    text(&l, right.x + u * 1.2, y, sz, INK);
                }
                y += lh;
            }
        }
        None => y -= u * 0.5, // no skill: nothing shown
    }
    // Class: weapons it can use and what is special about it.
    y += u * 0.5;
    if y < bottom {
        text(&format!("Class: {}", un.class.name()), right.x + u * 1.2, y, u * 0.85, ACCENT);
    }
    y += u * 1.0;
    for note in un.class_notes() {
        for (k, l) in wrap(&note, tw - u * 0.6, sz).into_iter().enumerate() {
            if y < bottom {
                if k == 0 {
                    draw_rectangle(right.x + u * 1.2, y - u * 0.4, u * 0.25, u * 0.25, rgb(150, 170, 230));
                }
                text(&l, right.x + u * 1.8, y, sz, INK);
            }
            y += lh;
        }
    }
    if !bonds.is_empty() && y + u * 1.6 < bottom {
        y += u * 0.5;
        text("Bonds", right.x + u * 1.2, y, u * 0.85, ACCENT);
        y += u * 1.1;
        for b in bonds {
            if y > right.y + right.h - u * 0.8 {
                break;
            }
            text(b, right.x + u * 1.2, y, u * 0.75, GOOD);
            y += u * 0.95;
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
