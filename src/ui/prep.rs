//! Preparations between chapters: briefing, army management and the shop.

use macroquad::prelude::*;

use super::gfx::{self, rgb, UnitLook};
use super::widgets::*;
use super::battle_screen::dialogue_box;
use crate::logic::campaign::{Campaign, Feature, Line, ARMY_MAX, CONVOY_MAX};
use crate::logic::supports::{self, THRESHOLDS};
use crate::logic::items::{shop_for, ItemId, ItemKind, MAX_FORGE, MAX_ITEMS};
use crate::logic::profile::Profile;
use crate::logic::unit::{Unit, STAT_NAMES};

/// Camp tips, each shown once, in this order.
const CAMP_TIPS: [(&str, &str); 10] = [
    ("camp_heal", "Units heal fully between chapters."),
    ("camp_deploy", "Begin Battle lets you choose who fights. Gold-framed units are required by the story."),
    ("camp_trade", "Trade lets two units swap items. In battle it doesn't use up the turn."),
    ("camp_convoy", "The Convoy stores items for the whole army. Full bags send new items there."),
    ("camp_triangle", "Sword beats Axe, Axe beats Lance, Lance beats Sword."),
    ("camp_talks", "Camp Talks strengthen bonds. Bonded units fight better side by side."),
    ("camp_quests", "Each chapter has a side quest. Completing it earns a reward."),
    ("camp_ranks", "Weapon ranks grow with use. Silver weapons need rank C."),
    ("camp_rescue", "Riders and fliers can Rescue a wounded ally and Drop them somewhere safe."),
    ("camp_seals", "At level 10, a Master Seal promotes a unit to a stronger class."),
];

pub enum PrepExit {
    Stay,
    Begin,
    Title,
    /// Open a game loaded from a save slot.
    Load(Box<Campaign>),
    /// Start an arena bout: fighter, 2-vs-2 partner (if any), the chosen offer
    /// (gladiators, bet, Easy = half EXP) and the battle seed.
    Arena(usize, Option<usize>, Box<crate::logic::campaign::ArenaOffer>, u64),
}

#[derive(PartialEq)]
enum Tab {
    Main,
    Army,
    Shop,
    Supports,
    Arena,
    Forge,
    Convoy,
    Trade,
    Hire,
    Talks,
    Profiles,
    Deploy,
}

pub struct PrepScreen {
    tab: Tab,
    unit: usize,
    item: Option<usize>,
    shop_item: usize,
    /// Shop tab (0 weapons, 1 items, 2 staves) and whether we're selling.
    shop_tab: usize,
    selling: bool,
    msg: Option<(String, f32)>,
    time: f32,
    /// (chapter, deploy slots, objective, map size) computed once per chapter.
    info: Option<(usize, usize, String, String)>,
    /// Chapter and its scouting hint (see `Campaign::scout_report`).
    scout: Option<(usize, Option<String>)>,
    /// Support conversation being shown: (lines, index, time on line).
    convo: Option<(Vec<Line>, usize, f32)>,
    /// Last arena bout's log.
    arena_log: Vec<String>,
    /// Trade partner (army index) on the Trade tab.
    partner: usize,
    /// Convoy page and selected hire offer.
    page: usize,
    offer: usize,
    /// The upcoming chapter's map, drawn darkened behind the camp menus.
    backdrop: Option<(usize, crate::logic::map::Map)>,
    /// This camp's tip (picked once per visit) and whether one has been picked.
    tip: Option<&'static str>,
    /// When the camp tip started fading out (any touch starts it).
    tip_fade: Option<f32>,
    /// The Save / Load screen, when open.
    saves: Option<super::saves::SaveMenu>,
    /// Legendary heroes who can join the next chapter (bought, or on trial).
    legends: Vec<String>,
    /// Bought legendary heroes (others in `legends` are on free trial).
    legends_owned: Vec<String>,
    /// The legend asked for with a rewarded ad (joins when the ad pays out).
    trial_want: Option<String>,
    /// Shop and convoy show only what the selected unit can use.
    usable_only: bool,
    /// Arena: the three gladiators on offer for a unit (unit, offers, seed) and,
    /// once one is picked, its index (then the Yes / No screen shows).
    /// Fighter, 2-vs-2 partner, the three offers and the seed.
    arena_offer: Option<(usize, Option<usize>, Vec<crate::logic::campaign::ArenaOffer>, u64)>,
    /// The 2-vs-2 partner picker is open.
    arena_team_pick: bool,
    /// The Bonds menu (Talks, Supports, Profiles) is open over the camp.
    bonds_menu: bool,
    arena_pick: Option<usize>,
    /// The arena's rules panel is open.
    arena_rules: bool,
    tip_picked: bool,
}

impl PrepScreen {
    pub fn new() -> PrepScreen {
        PrepScreen { tab: Tab::Main, unit: 0, item: None, shop_item: 0, shop_tab: 0, selling: false, msg: None, time: 0.0, info: None, scout: None, convo: None, arena_log: Vec::new(), partner: 1, page: 0, offer: 0, backdrop: None, tip: None, tip_fade: None, saves: None, legends: Vec::new(), legends_owned: Vec::new(), trial_want: None, usable_only: false, arena_offer: None, arena_team_pick: false, bonds_menu: false, arena_pick: None, arena_rules: false, tip_picked: false }
    }

    pub fn say(&mut self, s: impl Into<String>) {
        let s = s.into();
        // Longer news stays up longer.
        let t = (s.len() as f32 / 28.0).clamp(2.0, 6.0);
        self.msg = Some((s, t));
    }

    pub fn frame(&mut self, c: &mut Campaign, profile: &mut Profile) -> PrepExit {
        if !self.tip_picked {
            self.tip_picked = true;
            // Once the free trial is over (Chapter 4 on): a one-time note about buying.
            let trial_over = c.chapter >= crate::logic::campaign::LEGEND_TRIAL_CHAPTERS && profile.owned_legends().len() < crate::logic::campaign::LEGENDS.len();
            if trial_over && !profile.seen_tip("legend_trial_end") {
                profile.mark_tip("legend_trial_end");
                crate::ui::storage::save_profile(profile);
                self.tip = Some("The free trial of the Legendary Heroes has ended. Heroes you buy on the title screen's Legendary Heroes screen can join any chapter.");
            } else if let Some((id, t)) = CAMP_TIPS.iter().find(|(id, _)| !profile.seen_tip(id)) {
                profile.mark_tip(id);
                crate::ui::storage::save_profile(profile);
                self.tip = Some(t);
            }
        }
        self.legends_owned = profile.owned_legends();
        // Rewarded ads finished on the advert screen pay out here.
        {
            use super::ads::{take_reward, Placement};
            if take_reward(Placement::CampGift) && !c.ad_used("camp_gift") {
                let g = c.camp_gift();
                c.gold += g;
                c.mark_ad("camp_gift");
                self.say(format!("Camp gift: +{} G", g));
            }
            if take_reward(Placement::ShopDiscount) && !c.ad_used("shop_discount") {
                c.shop_discount = true;
                c.mark_ad("shop_discount");
                self.say("20% off your next purchase!");
            }
            if take_reward(Placement::LegendTrial) {
                if let Some(name) = self.trial_want.take() {
                    if !c.ad_used("legend_trial") {
                        c.start_legend_trial(&name);
                        self.legends = c.sync_legends(&self.legends_owned);
                        c.pick_legend(Some(&name));
                        self.say(format!("{} joins you for this chapter!", name));
                    }
                }
            }
        }
        self.legends = c.sync_legends(&self.legends_owned);
        let dt = super::clock::dt().min(0.05);
        self.time += dt;
        if let Some((_, t)) = &mut self.msg {
            *t -= dt;
            if *t <= 0.0 {
                self.msg = None;
            }
        }
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        let mut input = Input::poll();
        if input.touched() && self.tip.is_some() && self.tip_fade.is_none() {
            self.tip_fade = Some(self.time);
        }
        if let Some(t0) = self.tip_fade {
            if self.time - t0 > 0.35 {
                self.tip = None;
                self.tip_fade = None;
            }
        }
        if self.backdrop.as_ref().is_none_or(|b| b.0 != c.chapter) {
            self.backdrop = Some((c.chapter, crate::logic::campaign::setup(c.chapter).map));
        }
        let painted = super::portraits::draw_background("camp", Rect::new(0.0, 0.0, w, h));
        if let (false, Some((_, map))) = (painted, &self.backdrop) {
            gfx::set_biome(crate::logic::campaign::biome(c.chapter));
            let tile = (w / map.width as f32).max(h / map.height as f32).ceil();
            // Slow drift across the map.
            let span = (map.width as f32 * tile - w).max(0.0);
            let ox = -((self.time * 6.0) % (span * 2.0 + 1.0) - span).abs();
            gfx::draw_terrain_map(
                map.width,
                map.height,
                (0, 0, map.width - 1, map.height - 1),
                |x, y| map.at(crate::logic::Pos::new(x, y)),
                |x, y| Rect::new(ox + x as f32 * tile, y as f32 * tile, tile, tile),
                |_, _| false,
                self.time,
            );
        }
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.03, 0.04, 0.12, if painted { 0.35 } else { 0.62 }));
        if self.info.as_ref().is_none_or(|i| i.0 != c.chapter) {
            let b = c.battle(0);
            let def = c.def();
            let foes = b.living(crate::logic::unit::Team::Enemy).count() + b.reinforcements.len();
            let size = format!("{} map {}x{}, {} {}", def.tier.name(), b.map.width, b.map.height, foes, if foes == 1 { "foe" } else { "foes" });
            let slots = c.deploy_slots();
            self.info = Some((c.chapter, slots, b.objective_text(), size));
        }
        let (_, slots, objective, size) = self.info.clone().unwrap();

        if let Some(menu) = self.saves.as_mut() {
            use super::saves::SaveResult;
            // Camp saves are the campaign as it stands (no battle in progress).
            let mut snap = c.clone();
            snap.suspended = None;
            match menu.draw(&mut input, Some(&snap)) {
                SaveResult::Close => self.saves = None,
                SaveResult::Quit => {
                    self.saves = None;
                    return PrepExit::Title;
                }
                SaveResult::Load(loaded) => {
                    self.saves = None;
                    return PrepExit::Load(loaded);
                }
                SaveResult::SaveTo(_) | SaveResult::Stay => {}
            }
            return PrepExit::Stay;
        }

        if let Some((lines, idx, t)) = &mut self.convo {
            *t += dt;
            let line = lines[*idx];
            let look = c.army.iter().find(|u| u.name == line.speaker).map(UnitLook::of);
            draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.5));
            dialogue_box(Rect::new(0.0, 0.0, w, h), u, line.speaker, line.text, look, *t);
            if input.take().is_some() {
                if *t < super::i18n::tr(line.text).chars().count() as f32 / super::settings::text_cps() {
                    *t = 100.0;
                } else {
                    *idx += 1;
                    *t = 0.0;
                    if *idx >= lines.len() {
                        self.convo = None;
                    }
                }
            }
            return PrepExit::Stay;
        }

        let m = u * 0.6;
        let left = Rect::new(m, m, (w * 0.42).max(u * 12.0).min(w - u * 14.0), h - m * 2.0);
        let right = Rect::new(left.x + left.w + m, m, w - left.w - m * 3.0, h - m * 2.0);
        // Owned legendary heroes live outside the army (they never take a deploy slot),
        // but the camp's unit screens list them after the army so they can be looked at,
        // shopped for and handed items. Split back out below, every frame.
        let camp_view = matches!(self.tab, Tab::Army | Tab::Shop | Tab::Convoy | Tab::Trade | Tab::Profiles) && !c.legends.is_empty();
        let mut resting = Vec::new();
        if camp_view {
            // Only heroes available now (bought, or on trial); the rest wait aside.
            let (mut l, r): (Vec<_>, Vec<_>) = std::mem::take(&mut c.legends).into_iter().partition(|un| self.legends.contains(&un.name));
            resting = r;
            c.army.append(&mut l);
        }
        self.unit = self.unit.min(c.army.len().saturating_sub(1));
        let exit = match self.tab {
            Tab::Main => self.main(c, &mut input, left, right, u, slots, &objective, &size),
            Tab::Army => {
                self.army(c, profile, &mut input, left, right, u, slots);
                PrepExit::Stay
            }
            Tab::Shop => {
                self.shop(c, &mut input, left, right, u);
                PrepExit::Stay
            }
            Tab::Supports => {
                self.supports(c, &mut input, left, right, u);
                PrepExit::Stay
            }
            Tab::Arena => self.arena(c, profile, &mut input, left, right, u, slots),
            Tab::Forge => {
                self.forge(c, &mut input, left, right, u, slots);
                PrepExit::Stay
            }
            Tab::Convoy => {
                self.convoy(c, &mut input, left, right, u, slots);
                PrepExit::Stay
            }
            Tab::Trade => {
                self.trade(c, &mut input, left, right, u, slots);
                PrepExit::Stay
            }
            Tab::Hire => {
                self.hire(c, &mut input, left, right, u);
                PrepExit::Stay
            }
            Tab::Talks => {
                self.talks(c, &mut input, left, right, u);
                PrepExit::Stay
            }
            Tab::Deploy => self.deploy(c, &mut input, u, slots),
            Tab::Profiles => {
                if !c.army.is_empty() {
                    let un = &c.army[self.unit.min(c.army.len() - 1)];
                    let bonds: Vec<String> = c
                        .support_list()
                        .iter()
                        .filter(|st| st.level > 0 && st.involves(&un.name))
                        .map(|st| format!("{}  {}", st.partner(&un.name).unwrap_or(""), supports::level_name(st.level)))
                        .collect();
                    match super::profile::draw(un, &bonds, &mut input, self.time, true) {
                        super::profile::ProfileExit::Prev => self.unit = (self.unit + c.army.len() - 1) % c.army.len(),
                        super::profile::ProfileExit::Next => self.unit = (self.unit + 1) % c.army.len(),
                        super::profile::ProfileExit::Close => self.tab = Tab::Main,
                        super::profile::ProfileExit::Stay => {}
                    }
                }
                PrepExit::Stay
            }
        };
        if camp_view {
            let (l, a): (Vec<_>, Vec<_>) = std::mem::take(&mut c.army).into_iter().partition(|un| un.is_legend());
            c.army = a;
            c.legends = l;
            c.legends.append(&mut resting);
        }
        if let Some((s, t)) = &self.msg {
            let a = t.min(1.0);
            // A framed toast just above the bottom edge, centred: every camp screen keeps
            // its buttons on the right column or in a bottom bar, so it sits over plain
            // panel area (or background), never on a control the player is about to tap.
            // Long news (two rank prizes and a team bonus) shrinks to fit the screen.
            let fs = u * 0.9 * ((w - u * 4.0) / text_w(s, u * 0.9).max(1.0)).min(1.0);
            let mw = text_w(s, fs) + u * 2.4;
            // On the shop it sits over the list's left half near the top (item names, not
            // the prices, the tabs or the Buy buttons).
            let ty = if self.tab == Tab::Shop { u * 2.6 } else { h * 0.5 - u * 1.6 };
            let tx = if self.tab == Tab::Shop { u * 1.5 } else { (w - mw) / 2.0 };
            let r = Rect::new(tx, ty, mw, u * 1.9);
            draw_rectangle(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, Color::new(0.86, 0.72, 0.36, 0.9 * a));
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.04, 0.05, 0.14, 0.95 * a));
            text_centered(s, r.x + r.w / 2.0, r.y + r.h / 2.0 + fs * 0.33, fs, Color::new(1.0, 0.9, 0.5, a));
        }
        exit
    }

    #[allow(clippy::too_many_arguments)]
    fn main(&mut self, c: &mut Campaign, input: &mut Input, left: Rect, right: Rect, u: f32, slots: usize, objective: &str, size: &str) -> PrepExit {
        let def = c.def();
        // The chapter card: the lines are laid out first, then a frame just tall enough
        // for them is drawn (no empty panel below). No map size or enemy count here.
        enum L {
            Text(String, f32, Color, f32),
            Rule(f32),
            Gold(f32),
        }
        let pad = u * 1.2;
        let tw = left.w - pad * 2.0;
        let mut lines: Vec<L> = vec![L::Text(format!("Chapter {}", c.chapter + 1), u, DIM, u * 1.6)];
        for line in wrap(def.title, tw, u * 1.5) {
            lines.push(L::Text(line, u * 1.5, ACCENT, u * 1.7));
        }
        lines.push(L::Rule(u * 0.9));
        for line in wrap(&format!("Goal: {}", objective), tw, u * 0.85) {
            lines.push(L::Text(line, u * 0.85, INK, u * 1.1));
        }
        let _ = size;
        if let Some((q, reward)) = crate::logic::campaign::side_quest(c.chapter) {
            let done = c.quests_done.contains(&c.chapter);
            let rw = match reward {
                crate::logic::battle::Reward::Gold(g) => format!("{} G", g),
                crate::logic::battle::Reward::Item(i) => i.name().to_string(),
                crate::logic::battle::Reward::Repair => "Weapon repair".to_string(),
            };
            let note = crate::logic::campaign::side_reward_note(c.chapter);
            for line in wrap(&format!("Side quest: {} ({}{}){}", q.text(), rw, note, if done { " - done" } else { "" }), tw, u * 0.75) {
                lines.push(L::Text(line, u * 0.75, if done { GOOD } else { rgb(190, 214, 255) }, u * 0.95));
            }
        }
        // Scouting hint: what the enemy is heavy in, and which shop weapon answers it.
        if self.scout.as_ref().is_none_or(|s| s.0 != c.chapter) {
            self.scout = Some((c.chapter, c.scout_report()));
        }
        if let Some((_, Some(hint))) = &self.scout {
            for line in wrap(hint, tw, u * 0.72) {
                lines.push(L::Text(line, u * 0.72, rgb(250, 204, 70), u * 0.9));
            }
        }
        lines.push(L::Rule(u * 0.9));
        if let Some(r) = c.ratings.get(c.chapter).copied().filter(|r| *r != ' ') {
            lines.push(L::Text(format!("Best rank: {}", r), u * 0.75, ACCENT, u * 1.0));
        }
        lines.push(L::Text(format!("Deploy {} of {} units", slots.min(c.army.len()), c.army.len()), u * 0.8, DIM, u * 1.05));
        lines.push(L::Gold(u * 1.1));
        let mode = if c.permadeath { "Permadeath: ON" } else { "Permadeath: OFF" };
        let ng = if c.ng_plus > 0 { format!("   {}{}", super::i18n::tr("New Game+"), c.ng_plus) } else { String::new() };
        // Pieces translated here: the whole line has no translation of its own.
        let line = format!("{}   {}{}", super::i18n::tr(mode), super::i18n::tr(c.difficulty.name()), ng);
        lines.push(L::Text(line, u * 0.8, if c.permadeath { BAD } else { DIM }, u * 1.0));
        let step = |l: &L| match l {
            L::Text(_, _, _, st) | L::Rule(st) | L::Gold(st) => *st,
        };
        let content: f32 = lines.iter().map(step).sum();
        let card = Rect::new(left.x, left.y, left.w, (content + u * 1.9).min(left.h));
        frame(card);
        let mut y = card.y + u * 0.5;
        for l in &lines {
            y += step(l);
            match l {
                L::Text(t, sz, col, _) => text(t, card.x + pad, y, *sz, *col),
                L::Rule(st) => {
                    let ry = (y - st * 0.55).floor();
                    draw_rectangle(card.x + pad, ry, tw, 2.0, Color::new(0.94, 0.78, 0.35, 0.55));
                    y -= st * 0.25;
                }
                L::Gold(_) => {
                    gfx::draw_coin(card.x + pad, y - u * 0.85, u * 1.05);
                    text(&format!("{} G", c.gold), card.x + pad + u * 1.4, y, u * 0.85, ACCENT);
                }
            }
        }
        // A rewarded ad for a gift of gold, once per camp (Test builds: a stand-in advert).
        if super::ads::ads_on() && !c.ad_used("camp_gift") && card.y + card.h + u * 2.6 < left.y + left.h {
            let gb = Rect::new(card.x, card.y + card.h + u * 0.5, card.w, (u * 2.0).floor());
            let label = if super::ads::remove_ads() { format!("Camp gift: +{} G", c.camp_gift()) } else { format!("Watch ad: +{} G", c.camp_gift()) };
            if button(input, gb, &label, ButtonStyle::Normal, u * 0.8) {
                super::ads::request_ad(super::ads::Placement::CampGift);
            }
        }
        // The camp menu, top to bottom: Begin Battle (full width), then the facilities
        // two per row. Locked facilities stay hidden until they open (then "New!").
        // Save / Load and Settings are the two small icons in the top-right corner.
        #[derive(Clone, Copy)]
        enum Act {
            Shop,
            Army,
            Convoy,
            Bonds,
            Arena,
            Hire,
            Forge,
        }
        let fresh = c.camp_talks().iter().filter(|t| !c.talks_seen.iter().any(|s| s == t.id)).count();
        let ready = c.support_list().iter().filter(|s| s.ready()).count();
        let mut items: Vec<(String, ButtonStyle, Act)> = vec![
            ("Shop".into(), ButtonStyle::Normal, Act::Shop),
            ("Army & Items".into(), ButtonStyle::Normal, Act::Army),
            (format!("Convoy ({})", c.convoy.len()), ButtonStyle::Normal, Act::Convoy),
            if fresh + ready > 0 { (format!("Bonds ({} new)", fresh + ready), ButtonStyle::Primary, Act::Bonds) } else { ("Bonds".into(), ButtonStyle::Normal, Act::Bonds) },
        ];
        for (f, act) in [(Feature::Arena, Act::Arena), (Feature::Hire, Act::Hire), (Feature::Forge, Act::Forge)] {
            if c.unlocked(f) {
                let (label, style) = if c.newly_unlocked(f) { (format!("{} - New!", f.name()), ButtonStyle::Primary) } else { (f.name().to_string(), ButtonStyle::Normal) };
                items.push((label, style, act));
            }
        }
        let exit = PrepExit::Stay;
        // With the Bonds menu open, the camp buttons below are drawn but take no taps.
        let real = *input;
        let mut dead = Input::empty();
        let input: &mut Input = if self.bonds_menu { &mut dead } else { input };
        let mut col = ButtonColumn::grid(right, u, 2);
        // The grid fills bottom-up: lay the rows out from the last one. An odd button out
        // takes the whole bottom row.
        let mut rects: Vec<Rect> = Vec::new();
        let odd = items.len() % 2 == 1;
        if odd {
            let mut r = col.next();
            r.w = right.w;
            col.next();
            rects.push(r);
        }
        let pairs = items.len() / 2;
        let mut rows: Vec<(Rect, Rect)> = (0..pairs).map(|_| (col.next(), col.next())).collect();
        rows.reverse();
        let mut ordered: Vec<Rect> = rows.into_iter().flat_map(|(a, b)| [a, b]).collect();
        ordered.extend(rects);
        let mut chosen = None;
        for ((label, style, act), r) in items.iter().zip(ordered) {
            if button(input, r, label, *style, u) {
                chosen = Some(*act);
            }
        }
        match chosen {
            Some(Act::Shop) => {
                self.tab = Tab::Shop;
                self.shop_item = 0;
            }
            Some(Act::Army) => {
                self.tab = Tab::Army;
                self.item = None;
            }
            Some(Act::Convoy) => {
                self.tab = Tab::Convoy;
                self.page = 0;
            }
            Some(Act::Bonds) => self.bonds_menu = true,
            Some(Act::Arena) => {
                self.tab = Tab::Arena;
                self.arena_log.clear();
            }
            Some(Act::Hire) => {
                self.tab = Tab::Hire;
                self.offer = 0;
            }
            Some(Act::Forge) => {
                self.tab = Tab::Forge;
                self.item = None;
            }
            None => {}
        }
        // Begin Battle sits alone on the top row: it opens the unit picker first.
        let mut begin = col.next();
        begin.x = right.x;
        begin.w = right.w;
        if button(input, begin, "Begin Battle", ButtonStyle::Primary, u) {
            self.tab = Tab::Deploy;
        }
        // Corner icons: Save / Load and Settings.
        let ib = (u * 2.4).floor();
        let (sw, _) = (screen_width(), screen_height());
        let gear = Rect::new(sw - ib - u * 0.6, u * 0.6, ib, ib);
        let disk = Rect::new(gear.x - ib - u * 0.4, gear.y, ib, ib);
        if button(input, disk, "", ButtonStyle::Normal, u) {
            self.saves = Some(super::saves::SaveMenu::new(super::saves::SaveMode::Save, true, true));
        }
        draw_disk_icon(disk, u);
        if button(input, gear, "", ButtonStyle::Normal, u) {
            super::settings::open_panel();
        }
        draw_gear_icon(gear, u);
        if self.bonds_menu {
            let mut real = real;
            self.bonds_panel(&mut real, u, fresh, ready);
        }
        let top = col.top();
        // One camp tip, never repeated (chosen when the camp opens).
        if let Some(tip) = self.tip {
            let a = self.tip_fade.map_or(1.0, |t0| (1.0 - (self.time - t0) / 0.35).clamp(0.0, 1.0));
            let mut ny = right.y.max(u * 3.4) + u * 1.5;
            text("Tip", right.x, ny, u * 0.8, Color::new(ACCENT.r, ACCENT.g, ACCENT.b, a));
            ny += u * 1.1;
            for line in wrap(tip, right.w, u * 0.75) {
                if ny > top - u {
                    break;
                }
                text(&line, right.x, ny, u * 0.75, Color::new(INK.r, INK.g, INK.b, a));
                ny += u * 1.0;
            }
        }
        exit
    }

    /// Before each chapter (Begin Battle): choose who fights, then Start Battle. Tap
    /// portraits to add or remove; required units are locked.
    fn deploy(&mut self, c: &mut Campaign, input: &mut Input, u: f32, slots: usize) -> PrepExit {
        let (w, h) = (screen_width(), screen_height());
        let m = u * 0.6;
        let r = Rect::new(m, m, w - m * 2.0, h - m * 2.0);
        window(r, 0.96);
        let dep = c.deployment(slots);
        let req = c.required();
        let cap = slots.min(c.army.len());
        text("Choose your units", r.x + u * 1.2, r.y + u * 1.9, u * 1.3, ACCENT);
        let counter = match &c.legend_pick {
            Some(l) => format!("Selected {} / {} + {}", dep.len(), cap, l),
            None => format!("Selected {} / {}", dep.len(), cap),
        };
        text_right(&counter, r.x + r.w - u * 1.2, r.y + u * 1.9, u * 1.1, if dep.len() == cap { GOOD } else { INK });
        let hint = "Tap a character to add or remove them. Gold-framed units are required by the story.";
        // Longer languages (German...) shrink to fit the panel.
        let room = r.w - u * 2.4;
        let size = super::widgets::shrink_to(hint, room, u * 0.7);
        text(hint, r.x + u * 1.2, r.y + u * 3.0, size, DIM);
        // Grid of cards
        let n = c.army.len();
        let cols = if w > h * 1.4 { 6 } else { 4 };
        let rows = n.div_ceil(cols).max(1);
        let gx = r.x + u * 1.0;
        let gy = r.y + u * 3.8;
        let gw = r.w - u * 2.0;
        // Legendary heroes get a row of their own above the buttons (an extra slot).
        // Chapters 4 to 6 only: a rewarded ad can bring a hero not owned for this chapter.
        let trial_offers: Vec<String> = if super::ads::ads_on() && crate::logic::campaign::LEGEND_AD_CHAPTERS.contains(&c.chapter) && !c.ad_used("legend_trial") {
            crate::logic::campaign::LEGENDS.iter().filter(|n| !self.legends.iter().any(|l| l == *n)).map(|n| n.to_string()).collect()
        } else {
            Vec::new()
        };
        let legend_h = if self.legends.is_empty() && trial_offers.is_empty() { 0.0 } else { (u * 2.6).floor() };
        let gh = r.h - u * 3.8 - u * 3.6 - legend_h;
        let cw = (gw / cols as f32).floor();
        let ch = (gh / rows as f32).min(cw * 0.55).floor();
        let mut msg = None;
        // One name size and one class-line size for every card (the longest decides), so
        // the cards match instead of each shrinking its own text.
        let (name_size, sub_size) = {
            let ps = ch - u * 0.3 - u * 0.6;
            let room = cw - u * 0.3 - ps - u * 0.9;
            let fit = |label: &str, mut size: f32, min: f32| {
                while size > min && text_w(label, size) > room {
                    size -= 1.0;
                }
                size
            };
            c.army.iter().take(n).fold((u * 0.8, u * 0.6), |(a, b), un| {
                (a.min(fit(&un.name, u * 0.8, 9.0)), b.min(fit(&format!("Lv{} {}", un.level, un.class.name()), u * 0.6, 8.0)))
            })
        };
        for i in 0..n {
            let un = &c.army[i];
            let cell = Rect::new(gx + (i % cols) as f32 * cw, gy + (i / cols) as f32 * ch, cw - u * 0.3, ch - u * 0.3);
            let on = dep.contains(&i);
            let locked = req.contains(&i);
            let (top, bot) = if on { (rgb(70, 110, 220), rgb(34, 54, 140)) } else { (rgb(48, 50, 70), rgb(30, 32, 46)) };
            gradient(cell, top, bot);
            let border = if locked { rgb(240, 200, 90) } else if on { rgb(180, 200, 255) } else { rgb(90, 92, 110) };
            draw_rectangle_lines(cell.x, cell.y, cell.w, cell.h, if locked { 3.0 } else { 2.0 }, border);
            let ps = cell.h - u * 0.6;
            gfx::draw_portrait_of(&un.name, Some(UnitLook::of(un)), cell.x + u * 0.3, cell.y + u * 0.3, ps);
            let tx = cell.x + ps + u * 0.6;
            text(&un.name, tx, cell.y + cell.h * 0.38, name_size, if on { INK } else { DIM });
            let sub = format!("Lv{} {}", un.level, un.class.name());
            text(&sub, tx, cell.y + cell.h * 0.62, sub_size, DIM);
            let tag = if locked { "Required" } else if on { "Deployed" } else { "" };
            if !tag.is_empty() {
                text(tag, tx, cell.y + cell.h * 0.86, u * 0.55, if locked { ACCENT } else { GOOD });
            }
            if !on {
                draw_rectangle(cell.x, cell.y, cell.w, cell.h, Color::new(0.0, 0.0, 0.05, 0.35));
            }
            if input.tapped_in(cell) {
                match c.toggle_deploy(i, slots) {
                    Ok(_) => super::audio::sfx(super::audio::Sfx::Select),
                    Err(e) => msg = Some(e),
                }
            }
        }
        if let Some(e) = msg {
            self.say(e);
        }
        // Buttons
        let bh = (u * 2.2).floor();
        let bw = (u * 8.0).floor();
        let by = r.y + r.h - bh - u * 0.8;
        if legend_h > 0.0 {
            let ly = by - legend_h;
            let label = "Legendary hero (extra slot):";
            let ls = u * 0.7;
            text(label, r.x + u * 1.2, ly + legend_h * 0.5 + ls * 0.35, ls, ACCENT);
            let mut x = r.x + u * 1.6 + text_w(label, ls);
            let chip_h = legend_h - u * 0.5;
            // Tap a hero to bring them; tap the picked hero again to leave them out
            // (like the unit cards above).
            for name in self.legends.clone() {
                let trial = !self.legends_owned.contains(&name);
                let shown = if trial { format!("{} (Trial)", name) } else { name.clone() };
                let lw = text_w(&shown, u * 0.7) + chip_h + u * 0.9;
                let chip = Rect::new(x, ly + u * 0.1, lw, chip_h);
                if chip.x + chip.w > r.x + r.w - u {
                    break;
                }
                let on = c.legend_pick.as_deref() == Some(name.as_str());
                let (top, bot) = if on { (rgb(150, 110, 40), rgb(96, 64, 20)) } else { (rgb(48, 50, 70), rgb(30, 32, 46)) };
                gradient(chip, top, bot);
                draw_rectangle_lines(chip.x, chip.y, chip.w, chip.h, 2.0, if on { rgb(250, 214, 110) } else { rgb(90, 92, 110) });
                gfx::draw_portrait_of(&name, None, chip.x + u * 0.2, chip.y + u * 0.15, chip_h - u * 0.3);
                let tx = chip.x + chip_h + u * 0.4;
                text(&shown, tx, chip.y + chip.h * 0.5 + u * 0.25, u * 0.7, if on { INK } else { DIM });
                if input.tapped_in(chip) {
                    c.pick_legend(if on { None } else { Some(name.as_str()) });
                    super::audio::sfx(super::audio::Sfx::Select);
                }
                x += lw + u * 0.4;
            }
            // Heroes not owned: watch an ad to bring one for this chapter.
            for name in &trial_offers {
                let shown = if super::ads::remove_ads() { format!("{} (Try)", name) } else { format!("{} (Watch ad)", name) };
                let lw = text_w(&shown, u * 0.7) + chip_h + u * 0.9;
                let chip = Rect::new(x, ly + u * 0.1, lw, chip_h);
                if chip.x + chip.w > r.x + r.w - u {
                    break;
                }
                gradient(chip, rgb(40, 60, 46), rgb(26, 40, 30));
                draw_rectangle_lines(chip.x, chip.y, chip.w, chip.h, 2.0, rgb(110, 170, 120));
                gfx::draw_portrait_of(name, None, chip.x + u * 0.2, chip.y + u * 0.15, chip_h - u * 0.3);
                text(&shown, chip.x + chip_h + u * 0.4, chip.y + chip.h * 0.5 + u * 0.25, u * 0.7, GOOD);
                if input.tapped_in(chip) {
                    self.trial_want = Some(name.clone());
                    super::ads::request_ad(super::ads::Placement::LegendTrial);
                }
                x += lw + u * 0.4;
            }
        }
        let sbw = (bw * 0.7).floor();
        if button(input, Rect::new(r.x + u, by, sbw, bh), "Back", ButtonStyle::Normal, u * 0.85) {
            self.tab = Tab::Main;
        }
        if button(input, Rect::new(r.x + u * 1.5 + sbw, by, bw, bh), "Auto (strongest)", ButtonStyle::Normal, u * 0.85) {
            c.auto_deploy();
        }
        if button(input, Rect::new(r.x + u * 2.0 + sbw + bw, by, sbw, bh), "Clear", ButtonStyle::Normal, u * 0.85) {
            c.clear_deploy();
        }
        let start_ok = !dep.is_empty();
        if button(input, Rect::new(r.x + r.w - u - bw, by, bw, bh), "Start Battle", if start_ok { ButtonStyle::Primary } else { ButtonStyle::Disabled }, u * 0.9) && start_ok {
            self.tab = Tab::Main;
            return PrepExit::Begin;
        }
        PrepExit::Stay
    }

    /// Bonds: Talks, Supports and Profiles in one small menu over the camp.
    fn bonds_panel(&mut self, input: &mut Input, u: f32, fresh: usize, ready: usize) {
        let (w, h) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.02, 0.06, 0.6));
        let pw = (u * 20.0).min(w - u * 2.0);
        let bh = (u * 2.3).floor();
        let ph = u * 3.4 + (bh + u * 0.5) * 4.0 + u * 0.4;
        let panel = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(panel, 0.98);
        text_centered("Bonds", panel.x + pw / 2.0, panel.y + u * 2.0, u * 1.2, ACCENT);
        let mut y = panel.y + u * 3.2;
        let row = |y: f32| Rect::new(panel.x + u * 1.5, y, pw - u * 3.0, bh);
        let tl = if fresh > 0 { format!("Talks ({} new)", fresh) } else { "Talks".to_string() };
        if button(input, row(y), &tl, if fresh > 0 { ButtonStyle::Primary } else { ButtonStyle::Normal }, u) {
            self.tab = Tab::Talks;
            self.bonds_menu = false;
        }
        y += bh + u * 0.5;
        let sl = if ready > 0 { format!("Supports ({})", ready) } else { "Supports".to_string() };
        if button(input, row(y), &sl, if ready > 0 { ButtonStyle::Primary } else { ButtonStyle::Normal }, u) {
            self.tab = Tab::Supports;
            self.bonds_menu = false;
        }
        y += bh + u * 0.5;
        if button(input, row(y), "Profiles", ButtonStyle::Normal, u) {
            self.tab = Tab::Profiles;
            self.bonds_menu = false;
        }
        y += bh + u * 0.5;
        if button(input, row(y), "Back", ButtonStyle::Normal, u) {
            self.bonds_menu = false;
        }
    }

    /// Camp conversations: a list on the left, and the chosen one plays as dialogue.
    fn talks(&mut self, c: &mut Campaign, input: &mut Input, left: Rect, right: Rect, u: f32) {
        let list = Rect::new(left.x, left.y, left.w + right.w + u * 0.6, left.h);
        window(list, 0.95);
        text("Camp Talks", list.x + u * 1.2, list.y + u * 1.9, u * 1.2, ACCENT);
        let talks = c.camp_talks();
        if talks.is_empty() {
            text("No one has anything to say yet.", list.x + u * 1.2, list.y + u * 3.6, u * 0.85, DIM);
        }
        let rh = (u * 2.1).floor();
        let mut chosen = None;
        for (k, t) in talks.iter().enumerate() {
            let r = Rect::new(list.x + u, list.y + u * 2.8 + k as f32 * (rh + u * 0.25), list.w - u * 2.0, rh);
            if r.y + r.h > list.y + list.h - u * 3.2 {
                break;
            }
            let new = !c.talks_seen.iter().any(|s| s == t.id);
            let label = format!("{}{}  -  {} & {}", if new { super::i18n::tr("NEW  ") } else { "".into() }, super::i18n::tr(t.title), t.a, t.b);
            if button(input, r, &label, if new { ButtonStyle::Primary } else { ButtonStyle::Normal }, u * 0.85) {
                chosen = Some(k);
            }
        }
        if let Some(k) = chosen {
            let t = &talks[k];
            c.hear_talk(t.id);
            self.convo = Some((t.lines.clone(), 0, 0.0));
        }
        let back = Rect::new(list.x + list.w - u * 8.0, list.y + list.h - u * 2.8, u * 7.0, u * 2.1);
        if button(input, back, "Back", ButtonStyle::Normal, u) {
            self.tab = Tab::Main;
        }
    }

    /// Shared item storage: tap the unit's items to store them, convoy items to take them.
    fn convoy(&mut self, c: &mut Campaign, input: &mut Input, left: Rect, right: Rect, u: f32, slots: usize) {
        text("Convoy", left.x, left.y + u * 1.4, u * 1.4, ACCENT);
        text_right(&format!("{}/{}", c.convoy.len(), CONVOY_MAX), left.x + left.w, left.y + u * 1.4, u, DIM);
        self.unit_list(c, input, left, u, slots);
        if c.army.is_empty() {
            return;
        }
        frame(right);
        let x = right.x + u;
        let w = right.w - u * 2.0;
        let half = (w - u * 0.5) / 2.0;
        let mut y = right.y + u * 1.5;
        let un = &c.army[self.unit];
        text(&format!("{} {}/{}", un.name, un.items.len(), MAX_ITEMS), x, y, u * 0.9, ALLY);
        text(&format!("Convoy {}/{}", c.convoy.len(), CONVOY_MAX), x + half + u * 0.5, y, u * 0.9, ACCENT);
        y += u * 0.8;
        text("Tap to store", x, y + u * 0.3, u * 0.6, DIM);
        text("Tap to take", x + half + u * 0.5, y + u * 0.3, u * 0.6, DIM);
        y += u * 0.9;
        let ih = u * 1.6;
        let mut col = ButtonColumn::grid(Rect::new(x, right.y, w, right.h - u * 0.8), u, 2);
        let rows = (((col_top_space(right, u) - (y - right.y)) / (ih + u * 0.2)) as usize).max(1);
        // Unit's bag.
        let items = c.army[self.unit].items.clone();
        for (i, it) in items.iter().enumerate() {
            let r = Rect::new(x, y + i as f32 * (ih + u * 0.2), half, ih);
            let style = if c.convoy.len() < CONVOY_MAX && !it.id.unbreakable() { ButtonStyle::Normal } else { ButtonStyle::Disabled };
            if button(input, r, &format!("{} >", it.label()), style, u * 0.75) && c.store(self.unit, i) {
                self.say(format!("Stored {}", it.name()));
            }
        }
        // Convoy, paged (optionally only what this unit can use).
        let viewer = c.army[self.unit].clone();
        let all: Vec<(usize, crate::logic::items::Item)> = c.convoy.iter().copied().enumerate().filter(|(_, it)| !self.usable_only || viewer.can_use(it.id)).collect();
        let pages = all.len().div_ceil(rows).max(1);
        self.page = self.page.min(pages - 1);
        let start = self.page * rows;
        let shown: Vec<(usize, crate::logic::items::Item)> = all.into_iter().skip(start).take(rows).collect();
        for (k, (ci, it)) in shown.into_iter().enumerate() {
            let r = Rect::new(x + half + u * 0.5, y + k as f32 * (ih + u * 0.2), half, ih);
            let room = c.army[self.unit].items.len() < MAX_ITEMS;
            let style = if room { ButtonStyle::Normal } else { ButtonStyle::Disabled };
            if button(input, r, &format!("< {}", it.label()), style, u * 0.75) && c.withdraw(ci, self.unit) {
                self.say(format!("{} took {}", c.army[self.unit].name, it.name()));
            }
        }
        if c.convoy.is_empty() {
            text("Empty.", x + half + u * 0.5, y + u, u * 0.8, DIM);
        }
        if button(input, col.next(), "Back", ButtonStyle::Normal, u) {
            self.tab = Tab::Main;
            return;
        }
        if pages > 1 && button(input, col.next(), &format!("Page {}/{} >", self.page + 1, pages), ButtonStyle::Normal, u) {
            self.page = (self.page + 1) % pages;
        }
        let label = if self.usable_only { "Usable only: On" } else { "Usable only: Off" };
        if button(input, col.next(), label, ButtonStyle::Normal, u * 0.85) {
            self.usable_only = !self.usable_only;
            self.page = 0;
        }
        if button(input, col.next(), "Sort", ButtonStyle::Normal, u) {
            c.sort_convoy();
            self.say("Convoy sorted by type.");
        }
    }

    /// Camp trading between two characters.
    fn trade(&mut self, c: &mut Campaign, input: &mut Input, left: Rect, right: Rect, u: f32, slots: usize) {
        text("Trade", left.x, left.y + u * 1.4, u * 1.4, ACCENT);
        self.unit_list(c, input, left, u, slots);
        let n = c.army.len();
        if n < 2 {
            self.tab = Tab::Army;
            return;
        }
        if self.partner >= n || self.partner == self.unit {
            self.partner = (self.unit + 1) % n;
        }
        frame(right);
        let x = right.x + u;
        let w = right.w - u * 2.0;
        let half = (w - u * 0.5) / 2.0;
        let mut y = right.y + u * 1.5;
        let (a, b) = (self.unit, self.partner);
        text(&format!("{} {}/{}", c.army[a].name, c.army[a].items.len(), MAX_ITEMS), x, y, u * 0.9, ALLY);
        let pr = Rect::new(x + half + u * 0.5, y - u * 1.1, half, u * 1.6);
        if button(input, pr, &format!("< {} {}/{} >", c.army[b].name, c.army[b].items.len(), MAX_ITEMS), ButtonStyle::Normal, u * 0.8) {
            let mut nb = (b + 1) % n;
            if nb == a {
                nb = (nb + 1) % n;
            }
            self.partner = nb;
        }
        y += u * 0.9;
        text("Tap an item to hand it over. Pick the left unit from the list.", x, y, u * 0.6, DIM);
        y += u * 0.8;
        let ih = u * 1.6;
        for (who, other, cx) in [(a, b, x), (b, a, x + half + u * 0.5)] {
            let items = c.army[who].items.clone();
            for (i, it) in items.iter().enumerate() {
                let r = Rect::new(cx, y + i as f32 * (ih + u * 0.2), half, ih);
                let room = c.army[other].items.len() < MAX_ITEMS && !it.id.unbreakable();
                let label = if who == a { format!("{} >", it.label()) } else { format!("< {}", it.label()) };
                if button(input, r, &label, if room { ButtonStyle::Normal } else { ButtonStyle::Disabled }, u * 0.75) && room && c.give(who, i, other) {
                    self.say(format!("{} -> {}", it.name(), c.army[other].name));
                }
            }
        }
        let mut col = ButtonColumn::grid(Rect::new(x, right.y, w, right.h - u * 0.8), u, 2);
        if button(input, col.next(), "Back", ButtonStyle::Normal, u) {
            self.tab = Tab::Army;
        }
    }

    /// Mercenaries for hire.
    fn hire(&mut self, c: &mut Campaign, input: &mut Input, left: Rect, right: Rect, u: f32) {
        text("Hire", left.x, left.y + u * 1.4, u * 1.4, ACCENT);
        text_right(&format!("{} G", c.gold), left.x + left.w, left.y + u * 1.4, u, ACCENT);
        let offers = c.hire_offers();
        let mut y = left.y + u * 2.4;
        for (i, o) in offers.iter().enumerate() {
            let r = Rect::new(left.x, y, left.w, u * 2.0);
            let style = if i == self.offer { ButtonStyle::Primary } else { ButtonStyle::Normal };
            let skill = o.unit.skill.map(|s| format!(" [{}]", s.name())).unwrap_or_default();
            if button(input, r, &format!("{} - {} Lv{}{} - {}G", o.unit.name, o.unit.class.name(), o.unit.level, skill, o.price), style, u * 0.8) {
                self.offer = i;
            }
            y += u * 2.25;
        }
        y += u * 0.6;
        for line in [
            "Mercenaries fight for gold.",
            "New faces arrive every chapter.",
            &format!("Army {}/{}", c.army.len(), ARMY_MAX),
        ] {
            text(line, left.x, y, u * 0.75, DIM);
            y += u * 1.0;
        }
        if offers.is_empty() {
            text("No one is looking for work.", left.x, left.y + u * 3.4, u * 0.8, DIM);
        }
        frame(right);
        let x = right.x + u;
        let w = right.w - u * 2.0;
        let mut col = ButtonColumn::grid(Rect::new(x, right.y, w, right.h - u * 0.8), u, 2);
        if button(input, col.next(), "Back", ButtonStyle::Normal, u) {
            self.tab = Tab::Main;
            return;
        }
        let Some(o) = offers.get(self.offer.min(offers.len().saturating_sub(1))) else { return };
        let mut y = unit_sheet(&o.unit, x, right.y + u * 1.6, w, u, self.time);
        match o.unit.skill {
            Some(sk) => {
                text(&format!("Skill: {}", sk.name()), x, y, u * 0.85, ACCENT);
                y += u * 0.95;
                for line in wrap(sk.description(), w, u * 0.7) {
                    text(&line, x, y, u * 0.7, INK);
                    y += u * 0.85;
                }
            }
            None => {
                text("No special skill", x, y, u * 0.75, DIM);
                y += u * 0.95;
            }
        }
        y += u * 0.3;
        for it in &o.unit.items {
            text(&format!("  {}", it.label()), x, y, u * 0.75, INK);
            y += u * 0.9;
        }
        let can = c.gold >= o.price && c.army.len() < ARMY_MAX;
        let label = if c.army.len() >= ARMY_MAX { "Army full".to_string() } else if c.gold < o.price { format!("Need {}G", o.price) } else { format!("Hire {}G", o.price) };
        if button(input, col.next(), &label, if can { ButtonStyle::Primary } else { ButtonStyle::Disabled }, u) {
            match c.hire(self.offer) {
                Ok(name) => {
                    super::audio::sfx(super::audio::Sfx::LevelUp);
                    self.say(format!("{} joined the army!", name));
                    self.offer = 0;
                }
                Err(e) => self.say(e),
            }
        }
    }

    fn unit_list(&mut self, c: &Campaign, input: &mut Input, area: Rect, u: f32, slots: usize) {
        let n = c.army.len().max(1);
        // More columns as the army grows (up to 50 units).
        let cols = if n > 30 { 4 } else if n > 16 { 3 } else if n > 7 { 2 } else { 1 };
        let rows = n.div_ceil(cols);
        let bh = ((area.h - u * 3.0) / rows as f32 - u * 0.25).min(u * 2.0);
        let bw = (area.w - u * 0.5 * (cols - 1) as f32) / cols as f32;
        let deployed = c.deployment(slots);
        for (i, unit) in c.army.iter().enumerate() {
            let col = i / rows;
            let row = i % rows;
            let r = Rect::new(area.x + col as f32 * (bw + u * 0.5), area.y + u * 2.4 + row as f32 * (bh + u * 0.25), bw, bh);
            let style = if i == self.unit { ButtonStyle::Primary } else { ButtonStyle::Normal };
            let bench = !deployed.contains(&i) && !unit.is_legend();
            let tag = if unit.is_legend() { super::i18n::tr(" Legend").into_owned() } else { String::new() };
            if button(input, r, &format!("{} Lv{}{}", unit.name, unit.level, tag), style, u * 0.8) {
                self.unit = i;
                self.item = None;
            }
            if unit.is_legend() {
                // Legendary heroes: gold outline (they join in the extra slot).
                draw_rectangle_lines(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, 2.0, ACCENT);
            }
            if bench {
                // Benched units (not deployed this chapter) are dimmed.
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.0, 0.0, 0.05, 0.45));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn army(&mut self, c: &mut Campaign, profile: &mut Profile, input: &mut Input, left: Rect, right: Rect, u: f32, slots: usize) {
        text("Army", left.x, left.y + u * 1.4, u * 1.4, ACCENT);
        self.unit_list(c, input, left, u, slots);
        if c.army.is_empty() {
            return;
        }
        frame(right);
        let x = right.x + u;
        let w = right.w - u * 2.0;
        let un = &c.army[self.unit];
        let mut y = unit_sheet(un, x, right.y + u * 1.6, w, u, self.time);

        let eq = un.weapon_index();
        let items = un.items.clone();
        let ih = u * 1.7;
        for (i, it) in items.iter().enumerate() {
            let r = Rect::new(x, y, w, ih);
            let style = if self.item == Some(i) { ButtonStyle::Primary } else { ButtonStyle::Normal };
            let usable = if c.army[self.unit].can_use(it.id) { "".into() } else { super::i18n::tr(" (can't use)") };
            let label = format!("{}{}{}", if eq == Some(i) { "* " } else { "" }, super::i18n::tr(&it.label()), usable);
            if button(input, r, &label, style, u * 0.8) {
                self.item = if self.item == Some(i) { None } else { Some(i) };
            }
            gfx::draw_item_icon(it.id, r.x + u * 0.5, r.y + (ih - u * 1.2) / 2.0, u * 1.2);
            y += ih + u * 0.2;
        }
        if items.is_empty() {
            text("No items.", x, y + u, u * 0.8, DIM);
        }

        let mut col = ButtonColumn::grid(Rect::new(x, right.y, w, right.h - u * 0.8), u, 2);
        if button(input, col.next(), "Back", ButtonStyle::Normal, u) {
            self.tab = Tab::Main;
            return;
        }
        let n = c.army.len();
        if !c.army[self.unit].is_legend() && button(input, col.next(), "Move Up", ButtonStyle::Normal, u) && self.unit > 0 && !c.army[self.unit - 1].is_lord {
            c.army.swap(self.unit, self.unit - 1);
            self.unit -= 1;
        }
        if n > 1 && button(input, col.next(), "Trade", ButtonStyle::Normal, u) {
            self.tab = Tab::Trade;
            self.partner = (self.unit + 1) % n;
            return;
        }
        if let Some(i) = self.item.filter(|i| *i < c.army[self.unit].items.len()) {
            let id = c.army[self.unit].items[i].id;
            if id.unbreakable() {
                text("A legendary hero's own weapon: it stays with them.", x, y + u * 0.6, u * 0.6, DIM);
            } else if button(input, col.next(), "Discard", ButtonStyle::Danger, u) {
                c.army[self.unit].items.remove(i);
                self.item = None;
                self.say(format!("Discarded {}", id.name()));
            }
            if !id.unbreakable() && button(input, col.next(), "To Convoy", ButtonStyle::Normal, u) {
                if c.store(self.unit, i) {
                    self.item = None;
                    self.say(format!("Stored {}", id.name()));
                } else {
                    self.say("The convoy is full.");
                }
            }
            match id.info().kind {
                ItemKind::Weapon(_) => {
                    if c.army[self.unit].can_use(id) && button(input, col.next(), "Equip", ButtonStyle::Primary, u) {
                        c.army[self.unit].equip(i);
                        self.item = Some(0);
                    }
                }
                ItemKind::Seal => {
                    if button(input, col.next(), "Use Seal", ButtonStyle::Primary, u) {
                        if c.army[self.unit].is_legend() {
                            self.say("Legendary heroes don't promote.");
                        } else if c.army[self.unit].can_promote() {
                            let p = c.army[self.unit].promote().unwrap();
                            c.army[self.unit].spend(i);
                            c.army[self.unit].hp = c.army[self.unit].stats.hp;
                            profile.promotions += 1;
                            self.item = None;
                            self.say(format!("{} became {} {}!", c.army[self.unit].name, a_or_an(p.to.name()), p.to.name()));
                        } else {
                            self.say("Needs level 10 or higher.");
                        }
                    }
                }
                ItemKind::Boost(stat, n) => {
                    if button(input, col.next(), "Use", ButtonStyle::Primary, u) {
                        let names = ["HP", c.army[self.unit].pow_label(), "Skl", "Spd", "Lck", "Def", "Res"];
                        let label = names[stat.min(6)];
                        let un = &mut c.army[self.unit];
                        match un.boost(stat, n) {
                            Some(gain) => {
                                un.spend(i);
                                un.hp = un.stats.hp;
                                super::audio::sfx(super::audio::Sfx::LevelUp);
                                self.item = None;
                                self.say(format!("{}: {} +{}!", un.name, label, gain));
                            }
                            None => self.say("That stat is already at its limit."),
                        }
                    }
                }
                ItemKind::Heal(_) | ItemKind::Key(_) => {}
            }
        }
    }

    fn supports(&mut self, c: &mut Campaign, input: &mut Input, left: Rect, right: Rect, u: f32) {
        text("Supports", left.x, left.y + u * 1.4, u * 1.4, ACCENT);
        let list = c.support_list();
        let rh = u * 2.0;
        let mut y = left.y + u * 2.4;
        let mut view = None;
        for st in &list {
            if y + rh > left.y + left.h {
                break;
            }
            let r = Rect::new(left.x, y, left.w, rh);
            draw_rectangle(r.x, r.y, r.w, r.h, rgb(36, 40, 70));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, rgb(80, 70, 110));
            text(&format!("{} & {}", st.a, st.b), r.x + u * 0.5, r.y + u * 1.35, u * 0.85, ALLY);
            text(supports::level_name(st.level), r.x + r.w * 0.5, r.y + u * 1.35, u, ACCENT);
            // progress pips
            for k in 0..3u8 {
                let filled = st.level > k;
                let px = r.x + r.w * 0.56 + k as f32 * u * 0.9;
                let c = if filled { ACCENT } else { rgb(70, 70, 90) };
                draw_rectangle(px, r.y + u * 0.7, u * 0.6, u * 0.6, c);
            }
            let br = Rect::new(r.x + r.w - u * 5.5, r.y + u * 0.2, u * 5.2, rh - u * 0.4);
            if st.ready() {
                if button(input, br, "Talk!", ButtonStyle::Primary, u * 0.8) {
                    view = Some((st.a.clone(), st.b.clone()));
                }
            } else if st.level < supports::MAX_LEVEL {
                let need = THRESHOLDS[st.level as usize];
                text_right(&format!("{}/{}", st.points, need), br.x + br.w, r.y + u * 1.35, u * 0.8, DIM);
            } else {
                text_right("Max", br.x + br.w, r.y + u * 1.35, u * 0.8, GOOD);
            }
            y += rh + u * 0.25;
        }
        if list.is_empty() {
            text("No bonds yet.", left.x, y + u, u * 0.85, DIM);
        }
        if let Some((a, b)) = view {
            if let Some(lines) = c.view_support(&a, &b) {
                self.convo = Some((lines, 0, 0.0));
            }
        }

        frame(right);
        let x = right.x + u;
        let mut ty = right.y + u * 1.8;
        for line in [
            "Allies who end their turn within",
            "2 tiles of each other grow closer.",
            "",
            "Each support level (C, B, A) gives",
            "+5 Hit, +5 Avoid, +2 Crit and +2",
            "crit-dodge per level while the",
            "partner is within 3 tiles.",
            "",
            "View a conversation to raise",
            "the level.",
        ] {
            text(line, x, ty, u * 0.8, if line.is_empty() { DIM } else { INK });
            ty += u * 1.0;
        }
        let mut col = ButtonColumn::new(Rect::new(x, right.y, right.w - u * 2.0, right.h - u * 0.8), u);
        if button(input, col.next(), "Back", ButtonStyle::Normal, u) {
            self.tab = Tab::Main;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn arena(&mut self, c: &mut Campaign, profile: &mut Profile, input: &mut Input, left: Rect, right: Rect, u: f32, slots: usize) -> PrepExit {
        let _ = profile;
        let (w, h) = (screen_width(), screen_height());
        let full = Rect::new(0.0, 0.0, w, h);
        gfx::draw_tavern(full, self.time);
        if self.arena_rules {
            return self.arena_rules_panel(input, u);
        }
        if self.arena_offer.is_some() {
            return if self.arena_pick.is_some() { self.arena_confirm(c, input, u) } else { self.arena_choose(c, input, u) };
        }
        if self.arena_team_pick {
            return self.arena_partner_panel(c, input, u);
        }
        // Fighters in the ring: our unit on the right, the challenger on the left.
        let ring = gfx::tavern_ring(full);
        let size = (ring.h * 0.7).min(ring.w * 0.4);
        let gy = ring.y + ring.h * 0.5 - size * 0.55;
        if let Some(me) = c.army.get(self.unit) {
            let bob = ((self.time * 2.0) as i32) % 2 == 0;
            gfx::draw_unit_facing(UnitLook::of(me), ring.x + ring.w - size * 1.05, gy, size, false, 1.0, bob, true);
        }
        let foe_class = self.arena_log.first().and_then(|l| l.split(' ').next_back()).unwrap_or("").trim_end_matches('!').to_string();
        let challenger = crate::logic::unit::Class::all().into_iter().find(|k| k.name() == foe_class);
        match challenger {
            Some(class) => {
                let look = UnitLook::plain(class, crate::logic::unit::Team::Enemy, class.info().kinds.first().copied().unwrap_or(crate::logic::unit::WeaponKind::Sword));
                gfx::draw_unit_facing(look, ring.x + size * 0.05, gy, size, false, 1.0, false, false);
            }
            None => text_centered("?", ring.x + size * 0.5, gy + size * 0.65, size * 0.6, Color::new(1.0, 0.9, 0.6, 0.8)),
        }

        // Left: fighter list
        let lw = (left.w * 0.62).max(u * 11.0);
        let list = Rect::new(left.x, left.y, lw, left.h);
        window(list, 0.94);
        let inner = Rect::new(list.x + u * 0.8, list.y + u * 0.3, list.w - u * 1.6, list.h - u * 0.8);
        text("Arena", inner.x, inner.y + u * 1.6, u * 1.3, ACCENT);
        text_right(&format!("{} G", c.gold), inner.x + inner.w, inner.y + u * 1.6, u, ACCENT);
        self.unit_list(c, input, Rect::new(inner.x, inner.y + u * 0.4, inner.w, inner.h - u * 0.4), u, slots);
        if c.army.is_empty() {
            return PrepExit::Stay;
        }
        let bet = c.arena_bet(self.unit);

        // Bottom: the Arena Master's words (or the bout log) + buttons
        let bh = (u * 6.2).floor();
        let bx = list.x + list.w + u * 0.6;
        let br = Rect::new(bx, h - bh - u * 0.6, w - bx - u * 0.6, bh);
        let body = if self.arena_log.is_empty() {
            if c.permadeath {
                format!("Step in, {}! Win and I double your stake. But mind you: out here, the fallen don't get up again.", c.army[self.unit].name)
            } else {
                format!("Step in, {}! Pick your opponent and your stake. Win and I double it; lose and you only lose the coin.", c.army[self.unit].name)
            }
        } else {
            self.arena_log.iter().rev().take(3).map(|l| l.trim_end_matches('.').to_string()).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(".  ")
        };
        let bw = (u * 7.5).floor();
        let text_area = Rect::new(br.x, br.y, br.w - bw - u * 0.8, br.h);
        dialogue_box(Rect::new(text_area.x - u * 0.5, 0.0, text_area.w + u, h - u * 0.1), u, "Arena Master", &body, None, 100.0);
        // Three stacked buttons: Fight (1 vs 1), 2 vs 2, Back.
        let gap = u * 0.3;
        let rh = ((br.h - gap * 2.0) / 3.0).floor();
        let fight = Rect::new(br.x + br.w - bw, br.y, bw, rh);
        let duo = Rect::new(fight.x, br.y + rh + gap, bw, rh);
        let back = Rect::new(fight.x, br.y + (rh + gap) * 2.0, bw, rh);
        let armed = c.army[self.unit].weapon().is_some();
        let can = c.gold >= bet && armed;
        if button(input, back, "Back", ButtonStyle::Normal, u) {
            self.tab = Tab::Main;
            return PrepExit::Stay;
        }
        if button(input, fight, "1 vs 1", if can { ButtonStyle::Primary } else { ButtonStyle::Disabled }, u) && can {
            let seed = (macroquad::miniquad::date::now() * 1000.0) as u64;
            self.arena_offer = Some((self.unit, None, c.arena_offers(self.unit, seed), seed));
            self.arena_pick = None;
        }
        if c.arena_team_open() {
            let can2 = armed && c.army.len() >= 2;
            if button(input, duo, "2 vs 2", if can2 { ButtonStyle::Primary } else { ButtonStyle::Disabled }, u) && can2 {
                self.arena_team_pick = true;
            }
        } else {
            button(input, duo, &format!("2 vs 2 (Ch {})", crate::logic::campaign::ARENA_TEAM_FROM + 1), ButtonStyle::Disabled, u);
        }
        // Top right (over the tavern backdrop): the rules.
        let rw = (u * 6.0).floor();
        let rules = Rect::new(w - rw - u * 0.6, u * 0.6, rw, (u * 2.2).floor());
        if button(input, rules, "Rules", ButtonStyle::Normal, u) {
            self.arena_rules = true;
        }
        let _ = right;
        PrepExit::Stay
    }

    /// The arena's rules, one point per line, with a Close button.
    fn arena_rules_panel(&mut self, input: &mut Input, u: f32) -> PrepExit {
        const RULES: [&str; 11] = [
            "1 vs 1: pick a fighter, then one of three gladiators: Easy, Even or Hard.",
            "2 vs 2 (from Chapter 3): pick a fighter and a partner (healers too) and fight two gladiators. You control both; lost only if both go down.",
            "Easy: 2 levels weaker, 60% bet, half EXP.  Even: your level, full bet.  Hard: 2 levels stronger, 160% bet.",
            "Win: double the bet back (2 vs 2 also gives a bonus reward).  Lose: the bet. Fighters come back at full HP.",
            "Permadeath off: fighters are never killed. Permadeath on: a fighter who falls is gone for good, and if Kael falls the campaign ends.",
            "EXP as in battle: about 10 for each round you land a hit, about 30 for the win. Weapons wear down as usual.",
            "Ranks: Bronze (0-2 wins), Silver (3-5), Gold (6+). Higher ranks face stronger gladiators for bigger bets.",
            "Rank prizes, once per fighter: an Elixir at Silver, a Power Ring at Gold. A 2 vs 2 win counts for both.",
            "Gladiators grow with the story: better weapons later on, and promoted gladiators may appear in the Hard offer.",
            "Promoted fighters always face promoted gladiators.",
            "During a bout, Give Up (top right) ends it as a loss: the bet is lost and you return to camp. Fighters still standing are safe.",
        ];
        let (w, h) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.02, 0.06, 0.6));
        let pw = (u * 36.0).min(w - u * 2.0);
        let ph = h - u * 1.6;
        let panel = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(panel, 0.98);
        text_centered("Arena Rules", panel.x + pw / 2.0, panel.y + u * 1.9, u * 1.1, ACCENT);
        let bh = (u * 2.2).floor();
        let top = panel.y + u * 3.2;
        let room = panel.y + ph - bh - u * 1.4 - top;
        let tw = pw - u * 4.0;
        // The biggest text size that fits every line on this screen.
        let mut size = u * 0.78;
        let lines = loop {
            let lines: Vec<Vec<String>> = RULES.iter().map(|r| wrap(r, tw, size)).collect();
            let rows: usize = lines.iter().map(|l| l.len()).sum();
            if rows as f32 * size * 1.35 + RULES.len() as f32 * size * 0.45 <= room || size < u * 0.5 {
                break lines;
            }
            size *= 0.94;
        };
        let mut y = top + size;
        for para in &lines {
            for (i, line) in para.iter().enumerate() {
                if i == 0 {
                    let d = (size * 0.32).max(3.0);
                    draw_rectangle(panel.x + u * 1.3, y - size * 0.45 - d / 2.0, d, d, ACCENT);
                }
                text(line, panel.x + u * 2.2, y, size, INK);
                y += size * 1.35;
            }
            y += size * 0.45;
        }
        let close = Rect::new(panel.x + (pw - u * 10.0) / 2.0, panel.y + ph - bh - u * 0.9, u * 10.0, bh);
        if button(input, close, "Close", ButtonStyle::Normal, u) {
            self.arena_rules = false;
        }
        PrepExit::Stay
    }

    /// Three gladiators to choose from (easy, even, hard), each with its bet.
    /// 2 vs 2: pick the fighter's partner (any other unit; healers too).
    fn arena_partner_panel(&mut self, c: &Campaign, input: &mut Input, u: f32) -> PrepExit {
        let (w, h) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.02, 0.06, 0.6));
        let pw = (u * 38.0).min(w - u * 2.0);
        let ph = (u * 19.0).min(h - u * 1.0);
        let panel = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(panel, 0.98);
        let me = &c.army[self.unit];
        text_centered(&format!("Choose {}'s partner for 2 vs 2", me.name), panel.x + pw / 2.0, panel.y + u * 1.8, u * 0.95, ACCENT);
        text_centered("Any unit can join, healers too. Each gladiator is matched to one of you.", panel.x + pw / 2.0, panel.y + u * 2.9, u * 0.62, DIM);
        let others: Vec<usize> = (0..c.army.len()).filter(|&k| k != self.unit).collect();
        let cols = 4usize;
        let rows = others.len().div_ceil(cols).max(1);
        let area = Rect::new(panel.x + u, panel.y + u * 3.6, pw - u * 2.0, ph - u * 7.0);
        let cw = (area.w - u * 0.4 * (cols as f32 - 1.0)) / cols as f32;
        let ch = ((area.h - u * 0.3 * (rows as f32 - 1.0)) / rows as f32).min(u * 2.6);
        // Smaller text when many units share the panel.
        let bu = (ch / 2.6 * u).min(u);
        for (n, &k) in others.iter().enumerate() {
            let r = Rect::new(area.x + (n % cols) as f32 * (cw + u * 0.4), area.y + (n / cols) as f32 * (ch + u * 0.3), cw, ch);
            let un = &c.army[k];
            if button(input, r, &format!("{}  Lv {} {}", un.name, un.level, un.class.name()), ButtonStyle::Normal, bu * 0.8) {
                let seed = (macroquad::miniquad::date::now() * 1000.0) as u64;
                self.arena_offer = Some((self.unit, Some(k), c.arena_team_offers(self.unit, k, seed), seed));
                self.arena_pick = None;
                self.arena_team_pick = false;
            }
        }
        let back = Rect::new(panel.x + (pw - u * 10.0) / 2.0, panel.y + ph - u * 2.9, u * 10.0, (u * 2.1).floor());
        if button(input, back, "Back", ButtonStyle::Normal, u) {
            self.arena_team_pick = false;
        }
        PrepExit::Stay
    }

    fn arena_choose(&mut self, c: &Campaign, input: &mut Input, u: f32) -> PrepExit {
        let Some((idx, partner, offers, _)) = self.arena_offer.clone() else { return PrepExit::Stay };
        let Some(me) = c.army.get(idx) else {
            self.arena_offer = None;
            return PrepExit::Stay;
        };
        let (w, h) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.02, 0.06, 0.6));
        let pw = (u * 38.0).min(w - u * 2.0);
        let ph = (u * 19.0).min(h - u * 1.0);
        let panel = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(panel, 0.98);
        let rank = crate::logic::unit::arena_rank(me.record.arena_wins);
        let title = match partner.and_then(|p| c.army.get(p)) {
            Some(p) => format!("Choose opponents for {} & {} ({} rank)", me.name, p.name, crate::logic::unit::ARENA_RANKS[rank]),
            None => format!("Choose {}'s opponent ({} rank, {} {})", me.name, crate::logic::unit::ARENA_RANKS[rank], me.record.arena_wins, if me.record.arena_wins == 1 { "win" } else { "wins" }),
        };
        text_centered(&title, panel.x + pw / 2.0, panel.y + u * 1.8, u * 0.95, ACCENT);
        let gap = u * 0.8;
        let cw = (pw - u * 2.0 - gap * 2.0) / 3.0;
        let ch = ph - u * 6.4;
        for (k, o) in offers.iter().enumerate() {
            let card = Rect::new(panel.x + u + k as f32 * (cw + gap), panel.y + u * 2.8, cw, ch);
            let tint = [GOOD, ACCENT, BAD][k.min(2)];
            draw_rectangle(card.x, card.y, card.w, card.h, Color::new(0.08, 0.1, 0.25, 0.9));
            draw_rectangle_lines(card.x, card.y, card.w, card.h, 3.0, tint);
            text_centered(o.label, card.x + cw / 2.0, card.y + u * 1.3, u * 0.95, tint);
            // Only who and how much: weapon, stats and EXP stay a surprise until the bout.
            let mut y;
            if let Some(f2) = &o.foe2 {
                // Two gladiators side by side, a line each below.
                let ps = ((cw - u * 1.0) / 2.0).min(ch - u * 6.4);
                let x0 = card.x + (cw - ps * 2.0 - u * 0.4) / 2.0;
                gfx::draw_portrait_of("Gladiator", Some(UnitLook::of(&o.foe)), x0, card.y + u * 1.9, ps);
                gfx::draw_portrait_of("Gladiator", Some(UnitLook::of(f2)), x0 + ps + u * 0.4, card.y + u * 1.9, ps);
                y = card.y + u * 2.4 + ps + u * 0.6;
                for f in [&o.foe, f2] {
                    text_centered(&format!("Lv {} {}", f.level, f.class.name()), card.x + cw / 2.0, y, u * 0.66, INK);
                    y += u * 0.85;
                }
                y += u * 0.15;
            } else {
                // Big portrait: the cards only carry level, class and bet below it.
                let ps = (cw * 0.62).min(ch - u * 5.4);
                gfx::draw_portrait_of("Gladiator", Some(UnitLook::of(&o.foe)), card.x + (cw - ps) / 2.0, card.y + u * 1.9, ps);
                y = card.y + u * 2.4 + ps + u * 0.6;
                text_centered(&format!("Lv {} {}", o.foe.level, o.foe.class.name()), card.x + cw / 2.0, y, u * 0.72, INK);
                y += u * 1.0;
            }
            text_centered(&format!("Bet {} G  (win {} G)", o.bet, o.bet * 2), card.x + cw / 2.0, y, u * 0.68, ACCENT);
            if input.tapped_in(card) {
                self.arena_pick = Some(k);
            }
        }
        let back = Rect::new(panel.x + (pw - u * 10.0) / 2.0, panel.y + ph - u * 2.9, u * 10.0, (u * 2.1).floor());
        if button(input, back, "Back", ButtonStyle::Normal, u) {
            self.arena_offer = None;
        }
        PrepExit::Stay
    }

    /// The fighters face each other: our unit, the gladiator, the bet, Yes / No.
    fn arena_confirm(&mut self, c: &Campaign, input: &mut Input, u: f32) -> PrepExit {
        let Some((idx, partner, offers, seed)) = self.arena_offer.clone() else { return PrepExit::Stay };
        let Some(offer) = self.arena_pick.and_then(|k| offers.get(k)).cloned() else { return PrepExit::Stay };
        if let (Some(p), Some(_)) = (partner, &offer.foe2) {
            return self.arena_confirm_team(c, input, u, idx, p, offer, seed);
        }
        let foe = offer.foe.clone();
        let Some(me) = c.army.get(idx) else {
            self.arena_offer = None;
            return PrepExit::Stay;
        };
        let (w, h) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.02, 0.06, 0.6));
        let pw = (u * 34.0).min(w - u * 2.0);
        // Portrait size from the room left after the text rows (title, 4 lines a side,
        // the bet lines and the buttons), so nothing overlaps on short screens.
        let fixed = u * 3.0 + u * 5.6 + u * 2.6 + u * 4.0;
        let ps = (h - u * 1.0 - fixed).min(pw * 0.26).max(u * 4.0);
        let ph = (fixed + ps).min(h - u * 0.6);
        let panel = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(panel, 0.98);
        text_centered("Arena Bout", panel.x + pw / 2.0, panel.y + u * 1.9, u * 1.2, ACCENT);
        let col_w = pw / 2.0;
        for (k, (un, name, team)) in [(me, me.name.clone(), ALLY), (&foe, format!("Gladiator ({}, {})", foe.class.name(), offer.label), BAD)].into_iter().enumerate() {
            let cx = panel.x + col_w * k as f32 + col_w / 2.0;
            let py = panel.y + u * 3.0;
            gfx::draw_portrait_of(if k == 0 { &un.name } else { "Gladiator" }, Some(UnitLook::of(un)), cx - ps / 2.0, py, ps);
            let mut y = py + ps + u * 1.2;
            text_centered(&name, cx, y, u * 0.9, team);
            y += u * 1.1;
            text_centered(&format!("Lv {} {}   HP {}", un.level, un.class.name(), un.stats.hp), cx, y, u * 0.72, INK);
            y += u * 1.0;
            let (atk, hit, avo, crit) = crate::logic::combat::sheet(un);
            let f = |v: Option<i32>| v.map_or("-".to_string(), |n| n.to_string());
            text_centered(&format!("Atk {}  Hit {}  Avo {}  Crit {}", f(atk), f(hit), avo, f(crit)), cx, y, u * 0.68, DIM);
            y += u * 1.0;
            let wpn = un.weapon().map(|wp| wp.name).unwrap_or("no weapon");
            text_centered(wpn, cx, y, u * 0.68, DIM);
        }
        text_centered("VS", panel.x + pw / 2.0, panel.y + u * 3.0 + ps * 0.55, u * 1.6, ACCENT);
        let bet = offer.bet;
        let by = panel.y + u * 3.0 + ps + u * 5.6 + u * 0.9;
        let lose = if c.permadeath { "Lose: the bet is lost." } else { "Lose: only the bet is lost." };
        text_centered(&format!("Bet {} G. Win: you get {} G back. {}", bet, bet * 2, lose), panel.x + pw / 2.0, by, u * 0.75, INK);
        match arena_risk(c, &[idx]) {
            Some(risk) => text_centered(&risk, panel.x + pw / 2.0, by + u * 1.1, u * 0.7, BAD),
            None => text_centered("You fight this bout yourself on the arena floor. Fight?", panel.x + pw / 2.0, by + u * 1.1, u * 0.7, DIM),
        }
        let bw = (pw - u * 4.0) / 2.0;
        let bh = (u * 2.2).floor();
        let yes = Rect::new(panel.x + u * 1.5, panel.y + ph - bh - u * 1.0, bw, bh);
        let no = Rect::new(panel.x + pw - u * 1.5 - bw, yes.y, bw, bh);
        if button(input, no, "No", ButtonStyle::Normal, u) {
            // Back to the three choices.
            self.arena_pick = None;
            return PrepExit::Stay;
        }
        let can = c.gold >= bet;
        if button(input, yes, &format!("Yes ({} G)", bet), if can { ButtonStyle::Primary } else { ButtonStyle::Disabled }, u) && can {
            self.arena_offer = None;
            self.arena_pick = None;
            let _ = foe;
            return PrepExit::Arena(idx, None, Box::new(offer), seed);
        }
        PrepExit::Stay
    }

    /// 2 vs 2 face-off: our pair on the left, the two gladiators on the right, each
    /// with portrait, level, HP, combat numbers and weapon; then the bet and Yes / No.
    #[allow(clippy::too_many_arguments)]
    fn arena_confirm_team(&mut self, c: &Campaign, input: &mut Input, u: f32, idx: usize, partner: usize, offer: crate::logic::campaign::ArenaOffer, seed: u64) -> PrepExit {
        let (Some(me), Some(mate), Some(foe2)) = (c.army.get(idx), c.army.get(partner), offer.foe2.as_ref()) else {
            self.arena_offer = None;
            return PrepExit::Stay;
        };
        let (w, h) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.02, 0.06, 0.6));
        let pw = (u * 38.0).min(w - u * 2.0);
        let fixed = u * 3.0 + u * 4.6 + u * 2.6 + u * 4.0;
        let ps = (h - u * 1.0 - fixed).min(pw * 0.17).max(u * 3.5);
        let ph = (fixed + ps).min(h - u * 0.6);
        let panel = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(panel, 0.98);
        text_centered("Arena Bout - 2 vs 2", panel.x + pw / 2.0, panel.y + u * 1.9, u * 1.2, ACCENT);
        let slot = pw / 4.0;
        let fighters: [(&Unit, String, Color); 4] = [
            (me, me.name.clone(), ALLY),
            (mate, mate.name.clone(), ALLY),
            (&offer.foe, format!("Gladiator ({})", offer.foe.class.name()), BAD),
            (foe2, format!("Gladiator ({})", foe2.class.name()), BAD),
        ];
        for (k, (un, name, team)) in fighters.iter().enumerate() {
            let cx = panel.x + slot * k as f32 + slot / 2.0;
            let py = panel.y + u * 3.0;
            gfx::draw_portrait_of(if k < 2 { &un.name } else { "Gladiator" }, Some(UnitLook::of(un)), cx - ps / 2.0, py, ps);
            let mut y = py + ps + u * 1.0;
            let fs = u * 0.75 * ((slot - u * 0.4) / text_w(name, u * 0.75).max(1.0)).min(1.0);
            text_centered(name, cx, y, fs, *team);
            y += u * 0.95;
            text_centered(&format!("Lv {} {}  HP {}", un.level, un.class.name(), un.stats.hp), cx, y, u * 0.6, INK);
            y += u * 0.85;
            let (atk, hit, avo, crit) = crate::logic::combat::sheet(un);
            let f = |v: Option<i32>| v.map_or("-".to_string(), |n| n.to_string());
            text_centered(&format!("Atk {} Hit {} Avo {} Crt {}", f(atk), f(hit), avo, f(crit)), cx, y, u * 0.55, DIM);
            y += u * 0.85;
            let wpn = un.weapon().map(|wp| wp.name).or_else(|| un.items.first().map(|i| i.id.info().name)).unwrap_or("no weapon");
            text_centered(wpn, cx, y, u * 0.58, DIM);
        }
        text_centered("VS", panel.x + pw / 2.0, panel.y + u * 3.0 + ps * 0.55, u * 1.6, ACCENT);
        let bet = offer.bet;
        let by = panel.y + u * 3.0 + ps + u * 4.6 + u * 0.9;
        let lose = if c.permadeath { "Lose: the bet is lost." } else { "Lose: only the bet is lost." };
        text_centered(&format!("Bet {} G. Win: {} G back plus a bonus reward. {}", bet, bet * 2, lose), panel.x + pw / 2.0, by, u * 0.72, INK);
        match arena_risk(c, &[idx, partner]) {
            Some(risk) => text_centered(&risk, panel.x + pw / 2.0, by + u * 1.1, u * 0.68, BAD),
            None => text_centered("You control both fighters. The bout is lost only if both go down.", panel.x + pw / 2.0, by + u * 1.1, u * 0.68, DIM),
        }
        let bw = (pw - u * 4.0) / 2.0;
        let bh = (u * 2.2).floor();
        let yes = Rect::new(panel.x + u * 1.5, panel.y + ph - bh - u * 1.0, bw, bh);
        let no = Rect::new(panel.x + pw - u * 1.5 - bw, yes.y, bw, bh);
        if button(input, no, "No", ButtonStyle::Normal, u) {
            self.arena_pick = None;
            return PrepExit::Stay;
        }
        let can = c.gold >= bet;
        if button(input, yes, &format!("Yes ({} G)", bet), if can { ButtonStyle::Primary } else { ButtonStyle::Disabled }, u) && can {
            self.arena_offer = None;
            self.arena_pick = None;
            return PrepExit::Arena(idx, Some(partner), Box::new(offer), seed);
        }
        PrepExit::Stay
    }

    fn forge(&mut self, c: &mut Campaign, input: &mut Input, left: Rect, right: Rect, u: f32, slots: usize) {
        text("Forge", left.x, left.y + u * 1.4, u * 1.4, ACCENT);
        text_right(&format!("{} G", c.gold), left.x + left.w, left.y + u * 1.4, u, ACCENT);
        self.unit_list(c, input, left, u, slots);
        if c.army.is_empty() {
            return;
        }
        frame(right);
        let x = right.x + u;
        let w = right.w - u * 2.0;
        let mut y = right.y + u * 1.8;
        text(&format!("{}'s weapons", c.army[self.unit].name), x, y, u, ALLY);
        y += u * 0.8;
        let items = c.army[self.unit].items.clone();
        for (i, it) in items.iter().enumerate() {
            if !it.id.weapon().is_some_and(|w| w.can_attack()) {
                continue;
            }
            let r = Rect::new(x, y, w, u * 1.7);
            let style = if self.item == Some(i) { ButtonStyle::Primary } else { ButtonStyle::Normal };
            if button(input, r, &it.label(), style, u * 0.8) {
                self.item = Some(i);
            }
            y += u * 1.9;
        }
        y += u * 0.4;
        let mut col = ButtonColumn::grid(Rect::new(x, right.y, w, right.h - u * 0.8), u, 2);
        if button(input, col.next(), "Back", ButtonStyle::Normal, u) {
            self.tab = Tab::Main;
            return;
        }
        if let Some(i) = self.item.filter(|i| *i < c.army[self.unit].items.len()) {
            let it = c.army[self.unit].items[i];
            if let Some(wp) = it.weapon() {
                text(&format!("Now:  Mt {}  Hit {}  Crt {}   (+{}/{})", wp.might, wp.hit, wp.crit, it.forge, MAX_FORGE), x, y + u * 0.6, u * 0.75, INK);
                if it.can_forge() {
                    text(&format!("Next: Mt {}  Hit {}  Crt {}", wp.might + 1, wp.hit + 5, wp.crit + 3), x, y + u * 1.6, u * 0.75, GOOD);
                    let cost = it.forge_cost();
                    let st = if c.gold >= cost { ButtonStyle::Primary } else { ButtonStyle::Disabled };
                    if button(input, col.next(), &format!("Forge ({}G)", cost), st, u) {
                        match c.forge(self.unit, i) {
                            Ok(_) => {
                                super::audio::sfx(super::audio::Sfx::Chest);
                                self.say(format!("Forged {}!", c.army[self.unit].items[i].name()));
                            }
                            Err(e) => self.say(e),
                        }
                    }
                } else {
                    text("Fully forged.", x, y + u * 1.6, u * 0.75, ACCENT);
                }
            }
        } else {
            text("Pick a weapon to strengthen.", x, y + u * 0.6, u * 0.75, DIM);
        }
    }

    fn shop(&mut self, c: &mut Campaign, input: &mut Input, left: Rect, right: Rect, u: f32) {
        let (w, h) = (screen_width(), screen_height());
        gfx::draw_shop(Rect::new(0.0, 0.0, w, h), self.time);
        let _ = (left, right);
        let m = u * 0.6;
        // Right column: mode buttons and the army fund.
        let cw = (w * 0.24).clamp(u * 10.0, u * 14.0);
        let col = Rect::new(w - cw - m, m, cw, h - m * 2.0);
        window(col, 0.95);
        let bw = col.w - u * 2.0;
        let bh = (u * 2.3).floor();
        // Top: one switch between buying and selling (the Buy / Sell action itself is the
        // button under the list). The army fund sits at the bottom of this column.
        let fund = Rect::new(col.x + u * 0.6, col.y + col.h - u * 3.5, col.w - u * 1.2, u * 2.6);
        gradient(fund, Color::new(0.16, 0.2, 0.5, 1.0), Color::new(0.08, 0.1, 0.3, 1.0));
        draw_rectangle_lines(fund.x, fund.y, fund.w, fund.h, 2.0, Color::new(0.86, 0.72, 0.36, 1.0));
        text("Army Fund", fund.x + u * 0.6, fund.y + u * 1.0, u * 0.7, DIM);
        gfx::draw_coin(fund.x + u * 0.6, fund.y + u * 1.3, u * 1.1);
        text_right(&format!("{} G", c.gold), fund.x + fund.w - u * 0.6, fund.y + u * 2.1, u * 1.0, ACCENT);
        // A rewarded ad for 20% off the next purchase (once per camp), above the fund.
        let mut list_end = fund.y - u * 1.0;
        if !self.selling && (c.shop_discount || (super::ads::ads_on() && !c.ad_used("shop_discount"))) {
            let ab = Rect::new(col.x + u, fund.y - bh - u * 0.5, bw, bh);
            list_end = ab.y - u * 0.5;
            if c.shop_discount {
                button(input, ab, "Next buy: 20% off", ButtonStyle::Disabled, u * 0.75);
            } else {
                let label = if super::ads::remove_ads() { "20% off next buy" } else { "Watch ad: 20% off" };
                if button(input, ab, label, ButtonStyle::Normal, u * 0.75) {
                    super::ads::request_ad(super::ads::Placement::ShopDiscount);
                }
            }
        }
        let mut by = col.y + u * 1.0;
        let switch = if self.selling { "Buy items" } else { "Sell items" };
        if button(input, Rect::new(col.x + u, by, bw, bh), switch, ButtonStyle::Normal, u) {
            self.selling = !self.selling;
            self.shop_item = 0;
        }
        by += bh + u * 0.5;
        if button(input, Rect::new(col.x + u, by, bw, bh), "Back", ButtonStyle::Normal, u) {
            self.tab = Tab::Main;
            self.selling = false;
            return;
        }
        by += bh + u * 1.0;
        // Who buys / sells
        if !c.army.is_empty() {
            self.unit = self.unit.min(c.army.len() - 1);
            text("Unit", col.x + u, by, u * 0.75, DIM);
            by += u * 0.4;
            if button(input, Rect::new(col.x + u, by, bw, bh), &format!("< {} >", c.army[self.unit].name), ButtonStyle::Normal, u * 0.9) {
                self.unit = (self.unit + 1) % c.army.len();
                self.shop_item = 0;
            }
            by += bh + u * 0.5;
            let label = if self.usable_only { "Usable only: On" } else { "Usable only: Off" };
            if button(input, Rect::new(col.x + u, by, bw, bh), label, ButtonStyle::Normal, u * 0.8) {
                self.usable_only = !self.usable_only;
                self.shop_item = 0;
            }
            by += bh + u * 0.5;
            let buyer = &c.army[self.unit];
            text(&format!("Bag {}/{}", buyer.items.len(), MAX_ITEMS), col.x + u, by + u * 0.4, u * 0.75, INK);
            by += u * 1.0;
            for it in &buyer.items {
                if by > list_end {
                    break;
                }
                text(&format!("  {}", it.label()), col.x + u, by + u * 0.4, u * 0.66, DIM);
                by += u * 0.8;
            }
        }

        // Left: tabbed goods list.
        let lw = col.x - m * 2.0;
        let list = Rect::new(m, m + u * 1.9, lw, h - m * 2.0 - u * 1.9 - u * 4.6);
        let tabs = ["Weapons", "Items", "Magic"];
        let tw = ((list.w - u * 1.0) / 3.0).min(u * 8.0).floor();
        // Folder tabs: drawn first and reaching down into the window, which is drawn over
        // them, so they sit behind its top border with no gap.
        let tab_y = list.y - u * 1.55;
        if !self.selling {
            for (k, t) in tabs.iter().enumerate() {
                let r = Rect::new(list.x + u * 0.5 + k as f32 * (tw + u * 0.2), tab_y, tw, u * 1.9);
                let on = self.shop_tab == k;
                if !super::sprites::ui_tab(r, on) {
                    let (top, bot) = if on { (rgb(96, 128, 226), rgb(50, 70, 160)) } else { (rgb(60, 66, 110), rgb(36, 40, 74)) };
                    gradient(r, top, bot);
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, if on { rgb(230, 210, 140) } else { rgb(120, 126, 170) });
                }
                text_centered(t, r.x + r.w / 2.0, r.y + r.h / 2.0 + u * 0.85 * 0.33, u * 0.85, if on { INK } else { DIM });
                if input.tapped_in(r) {
                    self.shop_tab = k;
                    self.shop_item = 0;
                }
            }
        } else {
            let r = Rect::new(list.x + u * 0.5, tab_y, tw * 1.4, u * 1.9);
            gradient(r, rgb(206, 72, 62), rgb(130, 30, 34));
            text_centered(&format!("Sell: {}", c.army.get(self.unit).map(|u| u.name.as_str()).unwrap_or("")), r.x + r.w / 2.0, r.y + r.h / 2.0 + u * 0.85 * 0.33, u * 0.85, INK);
        }
        window(list, 0.96);
        let rh = (u * 1.75).floor();
        let rows = ((list.h - u * 1.6) / rh) as usize;
        let price_w = u * 5.2;
        // Build rows: (label, uses, price, enabled)
        // Magic = tomes and healing staves (for mages and healers).
        let in_tab = |id: ItemId, tab: usize| match id.info().kind {
            ItemKind::Weapon(wp) if wp.kind.is_magic() => tab == 2,
            ItemKind::Weapon(_) => tab == 0,
            _ => tab == 1,
        };
        let usable = |id: &ItemId| !self.usable_only || c.army.get(self.unit).is_none_or(|un| un.can_use(*id));
        let stock: Vec<ItemId> = shop_for(c.chapter).into_iter().filter(|id| in_tab(*id, self.shop_tab) && usable(id)).collect();
        let entries: Vec<(String, String, i32)> = if self.selling {
            c.army.get(self.unit).map(|un| un.items.iter().map(|it| (it.name(), if it.id.unbreakable() { "-".to_string() } else { format!("{}/{}", it.uses, it.id.info().uses) }, sell_price(it))).collect()).unwrap_or_default()
        } else {
            stock.iter().map(|id| (id.name().to_string(), format!("{}/{}", id.info().uses, id.info().uses), c.shop_cost(crate::logic::items::shop_price(*id)))).collect()
        };
        if entries.is_empty() {
            text(if self.selling { "Nothing to sell." } else { "Nothing in stock yet." }, list.x + u * 1.4, list.y + u * 2.0, u * 0.85, DIM);
        }
        self.shop_item = self.shop_item.min(entries.len().saturating_sub(1));
        let rows = rows.max(1);
        let pages = entries.len().div_ceil(rows).max(1);
        let page = (self.shop_item / rows).min(pages - 1);
        if pages > 1 {
            let pr = Rect::new(list.x + list.w - u * 7.4, list.y - u * 1.9, u * 6.8, u * 2.0);
            if button(input, pr, &format!("Page {}/{} >", page + 1, pages), ButtonStyle::Normal, u * 0.8) {
                self.shop_item = ((page + 1) % pages) * rows;
            }
        }
        // Weapons that would beat what the selected unit fights with now.
        let upgrade: Vec<bool> = if self.selling {
            vec![false; entries.len()]
        } else {
            let un = c.army.get(self.unit);
            stock
                .iter()
                .map(|id| {
                    let Some(un) = un else { return false };
                    if !un.can_use(*id) || !id.weapon().is_some_and(|w| w.can_attack()) {
                        return false;
                    }
                    let (a0, h0, _, _) = crate::logic::combat::sheet(un);
                    let mut trial = un.clone();
                    trial.items.insert(0, crate::logic::items::Item::new(*id));
                    let (a1, h1, _, _) = crate::logic::combat::sheet(&trial);
                    let (a0, h0, a1, h1) = (a0.unwrap_or(-99), h0.unwrap_or(-99), a1.unwrap_or(-99), h1.unwrap_or(-99));
                    a1 > a0 || (a1 == a0 && h1 > h0)
                })
                .collect()
        };
        for (k, (name, uses, price)) in entries.iter().enumerate().skip(page * rows).take(rows) {
            let row = k - page * rows;
            let r = Rect::new(list.x + u * 0.6, list.y + u * 0.8 + row as f32 * rh, list.w - u * 1.2, rh - 2.0);
            let sel = k == self.shop_item;
            if sel && !super::sprites::nine_slice("row_highlight", r, 20.0, (r.h * 0.45).min(16.0), WHITE) {
                gradient(r, Color::new(0.45, 0.6, 1.0, 0.55), Color::new(0.25, 0.38, 0.85, 0.55));
            }
            let afford = self.selling || c.gold >= *price;
            let ink = if afford { INK } else { DIM };
            let icon_id = if self.selling { c.army.get(self.unit).and_then(|un| un.items.get(k)).map(|it| it.id) } else { stock.get(k).copied() };
            if let Some(id) = icon_id {
                gfx::draw_item_icon(id, r.x + u * 0.4, r.y + (rh - u * 1.3) / 2.0, u * 1.3);
            }
            text(name, r.x + u * 2.2, r.y + rh * 0.66, u * 0.9, ink);
            if upgrade.get(k).copied().unwrap_or(false) {
                // A small gold star: better than what this unit has now.
                let sx = r.x + u * 2.2 + text_w(name, u * 0.9) + u * 0.8;
                let sy = r.y + rh * 0.45;
                let rr = u * 0.42;
                let pts: Vec<Vec2> = (0..10).map(|i| {
                    let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                    let rad = if i % 2 == 0 { rr } else { rr * 0.45 };
                    vec2(sx + a.cos() * rad, sy + a.sin() * rad)
                }).collect();
                for i in 0..10 {
                    draw_triangle(vec2(sx, sy), pts[i], pts[(i + 1) % 10], rgb(250, 204, 70));
                }
                text("Upgrade", sx + rr + u * 0.3, r.y + rh * 0.62, u * 0.6, rgb(250, 204, 70));
            }
            text_right(uses, r.x + r.w - price_w - u * 1.4, r.y + rh * 0.66, u * 0.8, DIM);
            // The price: plain gold text with a coin (grey when it can't be afforded). Tapping
            // anywhere on the row only selects it; the Buy / Sell button under the list acts.
            let pr = Rect::new(r.x + r.w - price_w, r.y + 3.0, price_w - u * 0.3, rh - 8.0);
            let ptxt = if self.selling && *price == 0 { "Keep".to_string() } else { format!("{} G", price) };
            let pcol = if self.selling && *price == 0 { DIM } else if afford { ACCENT } else { Color::new(0.6, 0.55, 0.6, 1.0) };
            let ps = u * 0.8;
            text_right(&ptxt, pr.x + pr.w - u * 0.3, r.y + rh * 0.66, ps, pcol);
            if !(self.selling && *price == 0) {
                gfx::draw_coin(pr.x + pr.w - u * 0.3 - text_w(&ptxt, ps) - u * 1.1, r.y + rh * 0.5 - u * 0.45, u * 0.85);
            }
            if input.tapped_in(r) {
                self.shop_item = k;
            }
        }

        // Bottom: description of the highlighted item + confirm button.
        let info = Rect::new(m, h - m - u * 4.2, lw, u * 4.2);
        window(info, 0.96);
        let desc = if self.selling {
            c.army.get(self.unit).and_then(|un| un.items.get(self.shop_item)).map(|it| it.id.description())
        } else {
            stock.get(self.shop_item).map(|id| id.description())
        };
        // The merchant behind the counter, beside the item description.
        let ps = info.h - u * 0.8;
        let face = super::portraits::get("merchant").is_some();
        if face {
            gfx::draw_portrait_of("merchant", None, info.x + u * 0.4, info.y + u * 0.4, ps);
        }
        let tx = if face { info.x + ps + u * 1.0 } else { info.x + u * 1.2 };
        if desc.is_none() {
            text("Merchant", tx, info.y + u * 1.5, u * 0.8, ACCENT);
            text(if self.selling { "I'll pay a fair price. Mostly fair." } else { "Finest steel in the March! Take a look." }, tx, info.y + u * 2.5, u * 0.8, INK);
        }
        if let Some(d) = desc {
            let mut y = info.y + u * 1.5;
            for line in wrap(&d, info.x + info.w - u * 9.6 - tx, u * 0.8).into_iter().take(3) {
                text(&line, tx, y, u * 0.8, INK);
                y += u * 0.95;
            }
            if let (false, Some(id), Some(un)) = (self.selling, stock.get(self.shop_item), c.army.get(self.unit)) {
                let ok = un.can_use(*id);
                let by = info.y + info.h - u * 0.7;
                text(if ok { "Can use" } else { "Can't use" }, tx, by, u * 0.65, if ok { GOOD } else { BAD });
                let mut x = tx + text_w("Can't use", u * 0.65) + u * 0.8;
                if ok && id.weapon().is_some_and(|w| w.can_attack()) {
                    // How this weapon compares with what the unit fights with now.
                    let (a0, h0, _, c0) = crate::logic::combat::sheet(un);
                    let mut trial = un.clone();
                    trial.items.insert(0, crate::logic::items::Item::new(*id));
                    let (a1, h1, _, c1) = crate::logic::combat::sheet(&trial);
                    for (name, before, after) in [("Atk", a0, a1), ("Hit", h0, h1), ("Crit", c0, c1)] {
                        let name = super::i18n::tr(name);
                        let d = after.unwrap_or(0) - before.unwrap_or(0);
                        let (s, col) = match d {
                            0 => (format!("{} =", name), DIM),
                            d if d > 0 => (format!("{} +{}", name, d), GOOD),
                            d => (format!("{} {}", name, d), BAD),
                        };
                        text(&s, x, by, u * 0.65, col);
                        x += text_w(&s, u * 0.65) + u * 0.7;
                    }
                } else if !ok {
                    // Who in the army could use it instead.
                    let who: Vec<&str> = c.army.iter().filter(|a| a.can_use(*id)).map(|a| a.name.as_str()).take(3).collect();
                    if !who.is_empty() {
                        text(&format!("For: {}", who.join(", ")), x, by, u * 0.65, DIM);
                    }
                }
            }
            let label = if self.selling { "Sell" } else { "Buy" };
            let cb = Rect::new(info.x + info.w - u * 8.6, info.y + u * 0.9, u * 7.6, info.h - u * 1.8);
            if button(input, cb, label, ButtonStyle::Primary, u) {
                self.shop_confirm(c, &stock);
            }
        }
    }

    /// Buys or sells the highlighted shop row.
    fn shop_confirm(&mut self, c: &mut Campaign, stock: &[ItemId]) {
        if c.army.is_empty() {
            return;
        }
        if self.selling {
            let k = self.shop_item;
            if let Some(it) = c.army[self.unit].items.get(k).copied() {
                if sell_price(&it) == 0 {
                    self.say(format!("The {} can't be sold.", it.name()));
                    return;
                }
                c.gold += sell_price(&it);
                c.army[self.unit].items.remove(k);
                super::audio::sfx(super::audio::Sfx::Chest);
                self.say(format!("Sold {} for {} G.", it.name(), sell_price(&it)));
            }
            return;
        }
        let Some(id) = stock.get(self.shop_item).copied() else { return };
        let price = c.shop_cost(crate::logic::items::shop_price(id));
        if c.gold < price {
            self.say("Not enough gold.");
            return;
        }
        let full = c.army[self.unit].items.len() >= MAX_ITEMS;
        if c.receive(self.unit, crate::logic::items::Item::new(id)) {
            c.gold -= price;
            c.shop_discount = false;
            super::audio::sfx(super::audio::Sfx::Chest);
            let to = if full { "the convoy".to_string() } else { c.army[self.unit].name.clone() };
            self.say(format!("Bought {} {} for {}.", a_or_an(id.name()), id.name(), to));
        } else {
            self.say("Bag and convoy are full.");
        }
    }
}

/// What the shop pays for an item: half its price, scaled by the uses left.
fn sell_price(it: &crate::logic::items::Item) -> i32 {
    crate::logic::items::sell_price(it)
}

/// Portrait + stats block; returns the y below it.
fn unit_sheet(un: &Unit, x: f32, mut y: f32, w: f32, u: f32, time: f32) -> f32 {
    let ps = u * 4.0;
    let bob = (time * 2.0) as i32 % 2 == 0;
    // Own portrait, or the class's common face for hired / generic units.
    if super::portraits::get(&un.name).is_some() || super::portraits::class_face(un.class, un.team, false).is_some() {
        gfx::draw_portrait_of(&un.name, Some(UnitLook::of(un)), x, y - u * 0.9, ps);
    } else {
        gfx::draw_unit(UnitLook::of(un), x, y - u * 0.8, ps, false, 1.0, bob);
    }
    let tx = x + ps + u * 0.5;
    text(&un.name, tx, y, u * 1.2, ALLY);
    y += u * 1.2;
    text(&format!("{}  Lv {}  EXP {}", un.class.name(), un.level, un.xp), tx, y, u * 0.8, DIM);
    y += u * 1.0;
    text(&format!("HP {}   Mov {}", un.stats.hp, un.mov()), tx, y, u * 0.8, INK);
    y += u * 1.4;
    let s = un.stats.to_array();
    let cw = w / 3.0;
    for i in 1..7 {
        let cx = x + ((i - 1) % 3) as f32 * cw;
        let cy = y + ((i - 1) / 3) as f32 * u * 1.0;
        let name = if i == 1 { un.pow_label() } else { STAT_NAMES[i] };
        // Icon, name and value (no growth rates: the owner wants the numbers only).
        let is = u * 0.8;
        let drawn = super::sprites::stat_icon(name).is_some_and(|n| super::sprites::draw_ui_icon(n, cx, cy - is * 0.8, is, WHITE));
        text(name, if drawn { cx + is + u * 0.2 } else { cx }, cy, u * 0.8, DIM);
        text_right(&s[i].to_string(), cx + cw * 0.85, cy, u * 0.8, INK);
    }
    y + u * 2.3
}

/// Height of the right panel above its bottom button row.
fn col_top_space(right: Rect, u: f32) -> f32 {
    right.h - u * 0.8 - (u * 2.1).floor() - (u * 0.4).floor() - u * 0.4
}

/// A floppy-disk icon (Save / Load) inside a square button.
fn draw_disk_icon(r: Rect, u: f32) {
    let s = r.w * 0.46;
    let x = r.x + (r.w - s) / 2.0;
    let y = r.y + (r.h - s) / 2.0 - u * 0.05;
    let ink = Color::new(0.95, 0.92, 0.8, 1.0);
    let dark = Color::new(0.1, 0.14, 0.4, 1.0);
    draw_rectangle(x, y, s, s, ink);
    draw_rectangle(x + s * 0.22, y, s * 0.5, s * 0.34, dark);
    draw_rectangle(x + s * 0.52, y + s * 0.05, s * 0.12, s * 0.22, ink);
    draw_rectangle(x + s * 0.16, y + s * 0.5, s * 0.68, s * 0.42, dark);
    draw_triangle(vec2(x + s * 0.8, y), vec2(x + s, y), vec2(x + s, y + s * 0.2), dark);
}

/// A gear icon (Settings) inside a square button.
fn draw_gear_icon(r: Rect, u: f32) {
    let cx = r.x + r.w / 2.0;
    let cy = r.y + r.h / 2.0 - u * 0.05;
    let rad = r.w * 0.2;
    let ink = Color::new(0.95, 0.92, 0.8, 1.0);
    let dark = Color::new(0.1, 0.14, 0.4, 1.0);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::PI / 4.0;
        let t = rad * 0.55;
        draw_rectangle_ex(cx + a.cos() * rad * 1.15, cy + a.sin() * rad * 1.15, t, t, DrawRectangleParams { rotation: a, offset: vec2(0.5, 0.5), color: ink });
    }
    draw_circle(cx, cy, rad, ink);
    draw_circle(cx, cy, rad * 0.42, dark);
}

/// The face-off warning with permadeath on: who is at stake in this bout.
fn arena_risk(c: &Campaign, fighters: &[usize]) -> Option<String> {
    if !c.permadeath {
        return None;
    }
    let units: Vec<&Unit> = fighters.iter().filter_map(|&i| c.army.get(i)).collect();
    let kael = units.iter().find(|u| u.is_lord).map(|u| u.name.as_str());
    Some(match (units.as_slice(), kael) {
        ([one], Some(k)) if one.name == k => format!("Permadeath: if {} falls here, the campaign ends.", k),
        ([one], _) => format!("Permadeath: if {} falls here, {} is gone for good.", one.name, one.name),
        (_, Some(k)) => format!("Permadeath: a fighter who falls is gone for good. If {} falls, the campaign ends.", k),
        _ => "Permadeath: a fighter who falls is gone for good.".to_string(),
    })
}
