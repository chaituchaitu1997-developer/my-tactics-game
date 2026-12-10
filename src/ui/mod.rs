pub mod audio;
pub mod font;
pub mod haptics;
pub mod settings;
pub mod battle_screen;
pub mod gfx;
pub mod portraits;
pub mod profile;
pub mod prep;
pub mod saves;
pub mod sprites;
pub mod storage;
pub mod story;
pub mod widgets;

use macroquad::prelude::*;

use battle_screen::{BattleExit, BattleScreen};
use gfx::{rgb, UnitLook};
use prep::{PrepExit, PrepScreen};
use story::StoryScreen;
use widgets::*;

use crate::logic::campaign::{chapter, Campaign, Difficulty, EPILOGUE};
use crate::logic::profile::{Profile, ACHIEVEMENTS};
use crate::logic::unit::{Class, Team, WeaponKind};

enum AfterStory {
    /// Show the current chapter's intro next.
    Intro,
    Prep,
    Ending,
}

enum Screen {
    Title,
    Story(Box<StoryScreen>, AfterStory),
    Prep(Box<PrepScreen>),
    Battle(Box<BattleScreen>),
    Ending,
}

#[derive(PartialEq)]
enum TitleView {
    Main,
    Help,
    Settings,
    Achievements,
    ConfirmNew,
}

pub struct App {
    screen: Screen,
    campaign: Option<Campaign>,
    saved: Option<Campaign>,
    profile: Profile,
    permadeath: bool,
    difficulty: Difficulty,
    view: TitleView,
    /// Achievement pop-ups: (name, seconds left).
    toasts: Vec<(String, f32)>,
    time: f32,
    /// Fade-in after a screen change (1 = black, 0 = clear).
    fade: f32,
    /// Page of the ending (0 = epilogue, then character endings).
    ending_page: usize,
    /// A saved game chosen on a Save / Load screen, opened after this frame.
    pending_load: Option<Box<Campaign>>,
    /// The title screen's Load Game list, when open.
    title_saves: Option<saves::SaveMenu>,
    /// (when last checked, whether any save slot is used).
    slots_checked: (f32, bool),
}

fn seed() -> u64 {
    (macroquad::miniquad::date::now() * 1000.0) as u64
}

const HELP: [&str; 12] = [
    "Tap a blue unit, then a blue tile to move. Drag to pan.",
    "Then choose Attack, Heal, Items, Talk, Visit, Open or Wait.",
    "Check the forecast before attacking.",
    "Sword beats Axe, Axe beats Lance, Lance beats Sword.",
    "4+ more Speed than the foe = strike twice.",
    "Forests, mountains and forts boost Def and Avoid.",
    "Bows deal triple damage to fliers. Horses can't climb.",
    "Thieves open chests and doors and can Steal.",
    "Weapons wear out. Buy or forge new ones in camp.",
    "Allies who fight side by side build supports.",
    "Level 10+ units can promote with a Master Seal.",
    "If Kael falls, the game is over.",
];

impl App {
    pub fn new(profile: Profile) -> App {
        let saved = storage::load();
        let app = App {
            screen: Screen::Title,
            campaign: None,
            saved,
            profile,
            permadeath: true,
            difficulty: Difficulty::Normal,
            view: TitleView::Main,
            toasts: Vec::new(),
            fade: 1.0,
            ending_page: 0,
            pending_load: None,
            title_saves: None,
            slots_checked: (0.0, false),
            time: 0.0,
        };
        app.apply_settings();
        app
    }

    pub fn music_enabled(p: &Profile) -> (bool, bool) {
        (p.music, p.sfx)
    }

    fn intro_story(c: &Campaign) -> Screen {
        let def = chapter(c.chapter);
        let heading = format!("Chapter {}: {}", c.chapter + 1, def.title);
        Screen::Story(Box::new(StoryScreen::new(c.present_lines(def.intro), c.chapter, Some(heading), &c.army)), AfterStory::Prep)
    }

    /// Pushes the profile's preferences to the drawing/battle code.
    fn apply_settings(&self) {
        settings::set(settings::Settings {
            fast: self.profile.fast_moves,
            skip_enemy_scenes: self.profile.skip_enemy_scenes,
            large_text: self.profile.large_text,
            vibration: self.profile.vibration,
            auto_end: self.profile.auto_end,
        });
    }

    /// Opens a loaded game where it was saved (camp, or the battle in progress),
    /// and makes it the automatic save too.
    fn open_campaign(&mut self, mut c: Campaign) -> Screen {
        c.begin_chapter();
        let screen = match c.suspended.clone() {
            Some(sv) => Screen::Battle(Box::new({ let s = BattleScreen::resume(sv.battle, sv.chapter, c.battle_scenes); if c.arena_pending.is_some() && sv.chapter.is_none() { s.into_arena(c.arena_pending.as_ref().map_or(0, |a| a.bet)) } else { s } })),
            None => Screen::Prep(Box::new(PrepScreen::new())),
        };
        storage::save(&c);
        self.saved = Some(c.clone());
        self.campaign = Some(c);
        screen
    }

    fn start_battle(c: &Campaign) -> Screen {
        Screen::Battle(Box::new(BattleScreen::new(c.battle(seed()), Some(c.chapter), c.battle_scenes)))
    }


    fn check_achievements(&mut self) {
        if let Some(c) = &self.campaign {
            let new = self.profile.check(c);
            if !new.is_empty() {
                for n in new {
                    self.toasts.push((n.to_string(), 3.5));
                }
                audio::sfx(audio::Sfx::Achievement);
                storage::save_profile(&self.profile);
            }
        }
    }

    pub fn frame(&mut self) {
        let dt = get_frame_time();
        self.time += dt;
        clear_background(rgb(16, 16, 30));
        match self.screen {
            Screen::Title | Screen::Ending => audio::music(audio::Track::Title),
            Screen::Story(..) | Screen::Prep(_) => audio::music(audio::Track::Story),
            Screen::Battle(_) => {}
        }
        let next = match &mut self.screen {
            Screen::Title => self.title(),
            Screen::Story(s, after) => {
                if s.frame() {
                    let c = self.campaign.as_ref().unwrap();
                    Some(match after {
                        AfterStory::Intro => Self::intro_story(c),
                        AfterStory::Prep => Screen::Prep(Box::new(PrepScreen::new())),
                        AfterStory::Ending => Screen::Ending,
                    })
                } else {
                    None
                }
            }
            Screen::Prep(p) => {
                let c = self.campaign.as_mut().unwrap();
                let exit = p.frame(c, &mut self.profile);
                match exit {
                    PrepExit::Stay => None,
                    PrepExit::Begin => {
                        storage::save(c);
                        let tutorial = c.chapter == 0 && c.ng_plus == 0 && !self.profile.tutorial_done;
                        Some(Screen::Battle(Box::new(BattleScreen::new(c.battle(seed()), Some(c.chapter), c.battle_scenes).with_tutorial(tutorial, self.profile.tips_seen.clone()))))
                    }
                    PrepExit::Skirmish => match c.start_skirmish(seed()) {
                        Some(b) => {
                            storage::save(c);
                            Some(Screen::Battle(Box::new(BattleScreen::new(b, None, c.battle_scenes))))
                        }
                        None => None,
                    },
                    PrepExit::Arena(idx, foe, bet, seed) => match c.start_arena(idx, *foe, bet, seed) {
                        Some(b) => {
                            storage::save(c);
                            Some(Screen::Battle(Box::new(BattleScreen::new(b, None, c.battle_scenes).into_arena(c.arena_pending.as_ref().map_or(0, |a| a.bet)))))
                        }
                        None => None,
                    },
                    PrepExit::Daily => match c.start_daily(storage::today()) {
                        Some(b) => {
                            storage::save(c);
                            Some(Screen::Battle(Box::new(BattleScreen::new(b, None, c.battle_scenes))))
                        }
                        None => None,
                    },
                    PrepExit::Load(loaded) => {
                        self.pending_load = Some(loaded);
                        None
                    }
                    PrepExit::Title => {
                        storage::save(c);
                        self.saved = Some(c.clone());
                        storage::save_profile(&self.profile);
                        Some(Screen::Title)
                    }
                }
            }
            Screen::Battle(b) => match b.frame() {
                BattleExit::Stay => {
                    // Record each tip the moment it is shown, so none ever repeats.
                    let mut changed = false;
                    for id in std::mem::take(&mut b.tips_new) {
                        changed |= self.profile.mark_tip(&id);
                        b.tips_seen.push(id);
                    }
                    if b.tutorial_finished() && !self.profile.tutorial_done {
                        self.profile.tutorial_done = true;
                        changed = true;
                    }
                    if changed {
                        storage::save_profile(&self.profile);
                    }
                    // Quick-save at the start of every player phase.
                    if b.take_checkpoint() {
                        if let Some(c) = self.campaign.as_mut() {
                            c.suspended = Some(crate::logic::campaign::Suspended { battle: b.battle().clone(), chapter: if b.is_skirmish() { None } else { Some(b.chapter()) } });
                            storage::save(c);
                        }
                    }
                    None
                }
                BattleExit::SaveTo(n) => {
                    if let Some(c) = self.campaign.as_mut() {
                        let mut snap = c.clone();
                        snap.suspended = Some(crate::logic::campaign::Suspended { battle: b.battle().clone(), chapter: if b.is_skirmish() { None } else { Some(b.chapter()) } });
                        let ok = storage::save_slot(n, &snap);
                        b.save_done(n, ok);
                    }
                    None
                }
                BattleExit::Load(c) => {
                    self.pending_load = Some(c);
                    None
                }
                BattleExit::SuspendToTitle => {
                    if let Some(c) = self.campaign.as_mut() {
                        c.suspended = Some(crate::logic::campaign::Suspended { battle: b.battle().clone(), chapter: if b.is_skirmish() { None } else { Some(b.chapter()) } });
                        storage::save(c);
                    }
                    self.saved = storage::load();
                    Some(Screen::Title)
                }
                BattleExit::Title => {
                    if let Some(c) = self.campaign.as_mut() {
                        c.suspended = None;
                        storage::save(c);
                    }
                    self.saved = storage::load();
                    Some(Screen::Title)
                }
                BattleExit::Camp => {
                    if let Some(c) = self.campaign.as_mut() {
                        c.suspended = None;
                        c.daily_pending = None;
                        if c.arena_pending.is_some() {
                            c.finish_arena(b.battle(), false);
                        }
                        storage::save(c);
                    }
                    Some(Screen::Prep(Box::new(PrepScreen::new())))
                }
                BattleExit::Retry => {
                    let c = self.campaign.as_mut().unwrap();
                    c.suspended = None;
                    Some(Self::start_battle(c))
                }
                BattleExit::Victory => {
                    let c = self.campaign.as_mut().unwrap();
                    c.suspended = None;
                    let st = &b.battle().stats;
                    self.profile.chests += st.chests;
                    self.profile.steals += st.steals;
                    self.profile.promotions += st.promotions;
                    if b.is_skirmish() && c.arena_pending.is_some() {
                        c.finish_arena(b.battle(), true);
                        self.profile.arena_wins += 1;
                        storage::save(c);
                        self.saved = Some(c.clone());
                        storage::save_profile(&self.profile);
                        Some(Screen::Prep(Box::new(PrepScreen::new())))
                    } else if b.is_skirmish() {
                        c.finish_skirmish(b.battle());
                        self.profile.skirmish_wins += 1;
                        storage::save(c);
                        self.saved = Some(c.clone());
                        storage::save_profile(&self.profile);
                        Some(Screen::Prep(Box::new(PrepScreen::new())))
                    } else {
                        let finished_ch = b.chapter();
                        c.finish_chapter(b.battle());
                        let outro = chapter(finished_ch).outro;
                        let story = Box::new(StoryScreen::new(c.present_lines(outro), finished_ch, None, &c.army));
                        if c.finished {
                            storage::delete();
                            self.saved = None;
                            self.profile.completed = Some(c.clone());
                            storage::save_profile(&self.profile);
                            Some(Screen::Story(story, AfterStory::Ending))
                        } else {
                            c.begin_chapter();
                            storage::save(c);
                            self.saved = Some(c.clone());
                            storage::save_profile(&self.profile);
                            Some(Screen::Story(story, AfterStory::Intro))
                        }
                    }
                }
            },
            Screen::Ending => self.ending(),
        };
        let next = match self.pending_load.take() {
            Some(c) => Some(self.open_campaign(*c)),
            None => next,
        };
        if let Some(s) = next {
            self.screen = s;
            self.fade = 1.0;
        }
        if self.fade > 0.0 {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, self.fade));
            self.fade = (self.fade - dt.min(0.05) * 3.0).max(0.0);
        }
        self.check_achievements();
        self.draw_toasts(dt);
    }

    fn draw_toasts(&mut self, dt: f32) {
        let u = ui_unit();
        let w = screen_width();
        for (i, (name, t)) in self.toasts.iter_mut().enumerate() {
            *t -= dt;
            let a = t.clamp(0.0, 1.0);
            let bw = (text_w(name, u) + u * 4.0).max(u * 14.0);
            let r = Rect::new((w - bw) / 2.0, u * 0.5 + i as f32 * u * 3.2, bw, u * 2.8);
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.1, 0.08, 0.2, 0.92 * a));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, Color::new(0.93, 0.76, 0.3, a));
            text("Achievement unlocked!", r.x + u * 0.6, r.y + u * 1.1, u * 0.7, Color::new(0.9, 0.9, 0.9, a));
            text(name, r.x + u * 0.6, r.y + u * 2.2, u, Color::new(0.93, 0.76, 0.3, a));
        }
        self.toasts.retain(|(_, t)| *t > 0.0);
    }

    fn ending(&mut self) -> Option<Screen> {
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        let mut input = Input::poll();
        for i in 0..80 {
            let fx = ((i * 7919) % 1000) as f32 / 1000.0;
            let fy = ((i * 104_729) % 1000) as f32 / 1000.0;
            let y = (fy * h - self.time * (15.0 + (i % 5) as f32 * 8.0)).rem_euclid(h);
            draw_rectangle(fx * w, y, 3.0, 3.0, Color::new(1.0, 0.7 + (i % 3) as f32 * 0.1, 0.3, 0.8));
        }
        const PER_PAGE: usize = 4;
        let survivors: Vec<crate::logic::unit::Unit> = self.campaign.as_ref().map(|c| c.army.clone()).unwrap_or_default();
        let pages = 1 + survivors.len().div_ceil(PER_PAGE);
        if self.ending_page > 0 && self.ending_page < pages {
            // Character endings.
            text_centered("And so...", w / 2.0, h * 0.1, u * 1.6, ACCENT);
            let start = (self.ending_page - 1) * PER_PAGE;
            let rh = (h * 0.72 / PER_PAGE as f32).floor();
            let c = self.campaign.as_ref().unwrap();
            for (k, un) in survivors.iter().skip(start).take(PER_PAGE).enumerate() {
                let r = Rect::new(w * 0.1, h * 0.15 + k as f32 * rh, w * 0.8, rh - u * 0.4);
                window(r, 0.9);
                let ps = r.h - u * 0.8;
                gfx::draw_portrait_of(&un.name, Some(UnitLook::of(un)), r.x + u * 0.4, r.y + u * 0.4, ps);
                let tx = r.x + ps + u * 1.2;
                text(&format!("{}, {}", un.name, un.class.name()), tx, r.y + u * 1.4, u * 0.9, ALLY);
                let mut line = crate::logic::stories::ending(&un.name).to_string();
                if let Some(st) = c.supports.iter().find(|st| st.level >= 3 && st.involves(&un.name)) {
                    line.push_str(&format!(" {} was never far away.", st.partner(&un.name).unwrap_or("")));
                }
                let mut y = r.y + u * 2.5;
                for l in wrap(&line, r.x + r.w - tx - u, u * 0.75) {
                    text(&l, tx, y, u * 0.75, INK);
                    y += u * 0.95;
                }
            }
            let bw = u * 10.0;
            if button(&mut input, Rect::new((w - bw) / 2.0, h - u * 3.0, bw, u * 2.2), "Next", ButtonStyle::Primary, u) {
                self.ending_page += 1;
            }
            return None;
        }
        if self.ending_page >= pages {
            text_centered("THE END", w / 2.0, h * 0.3, u * 3.0, ACCENT);
            if let Some(c) = &self.campaign {
                if !c.fallen.is_empty() {
                    text_centered(&format!("In memory of: {}", c.fallen.join(", ")), w / 2.0, h * 0.42, u * 0.85, DIM);
                }
            }
            text_centered("Thank you for playing Emberfall Tactics.", w / 2.0, h * 0.52, u * 0.95, INK);
            text_centered("New Game+ is now available from the title screen.", w / 2.0, h * 0.6, u * 0.8, ACCENT);
            let bw = u * 10.0;
            if button(&mut input, Rect::new((w - bw) / 2.0, h - u * 3.2, bw, u * 2.2), "Title", ButtonStyle::Primary, u) {
                self.campaign = None;
                self.ending_page = 0;
                return Some(Screen::Title);
            }
            return None;
        }
        text_centered("THE END", w / 2.0, h * 0.16, u * 3.0, ACCENT);
        let mut y = h * 0.26;
        for line in EPILOGUE {
            for l in wrap(line, w * 0.8, u * 0.9) {
                text_centered(&l, w / 2.0, y, u * 0.9, INK);
                y += u * 1.15;
            }
            y += u * 0.3;
        }
        if let Some(c) = &self.campaign {
            y += u * 0.4;
            let names: Vec<String> = c.army.iter().map(|u| format!("{} ({})", u.name, u.class.name())).collect();
            for l in wrap(&names.join(", "), w * 0.85, u * 0.75) {
                text_centered(&l, w / 2.0, y, u * 0.75, ALLY);
                y += u * 0.95;
            }
            if !c.fallen.is_empty() {
                text_centered(&format!("In memory of: {}", c.fallen.join(", ")), w / 2.0, y + u * 0.3, u * 0.75, DIM);
            }
        }
        let bw = u * 10.0;
        if button(&mut input, Rect::new((w - bw) / 2.0, h - u * 3.2, bw, u * 2.2), "Next", ButtonStyle::Primary, u) {
            self.ending_page = 1;
        }
        None
    }

    fn title_backdrop(&self, w: f32, h: f32, u: f32) {
        let t = self.time;
        let painted = portraits::draw_background("title", Rect::new(0.0, 0.0, w, h));
        if painted {
            // Darken the middle so the menu reads well over the painting.
            // Soft fade toward the centre (no hard edges).
            // Non-overlapping columns (overlaps doubled the shade and showed as lines).
            let (x0, x1) = ((w * 0.15).floor() as i32, (w * 0.85).floor() as i32);
            let n = 48;
            for k in 0..n {
                let ca = x0 + (x1 - x0) * k / n;
                let cb = x0 + (x1 - x0) * (k + 1) / n;
                let f = (k as f32 + 0.5) / n as f32;
                let a = 0.3 * (1.0 - (f * 2.0 - 1.0).abs()).powf(0.6);
                draw_rectangle(ca as f32, 0.0, (cb - ca) as f32, h, Color::new(0.02, 0.02, 0.08, a));
            }
        }
        if !painted {
        // Sunset sky
        gradient(Rect::new(0.0, 0.0, w, h * 0.42), rgb(36, 26, 74), rgb(186, 78, 76));
        gradient(Rect::new(0.0, h * 0.42, w, h * 0.3), rgb(186, 78, 76), rgb(250, 170, 90));
        // Stars fading into the dusk
        for i in 0..40 {
            let fx = ((i * 7919) % 1000) as f32 / 1000.0;
            let fy = ((i * 104_729) % 1000) as f32 / 1000.0 * 0.35;
            let a = 0.3 + 0.5 * ((t * 1.5 + i as f32).sin() * 0.5 + 0.5);
            draw_rectangle(fx * w, fy * h, 2.0, 2.0, Color::new(1.0, 1.0, 1.0, a * (1.0 - fy * 2.0)));
        }
        // Setting sun with glow
        let (sx, sy) = (w * 0.72, h * 0.6);
        for k in 0..6 {
            draw_circle(sx, sy, h * (0.09 + k as f32 * 0.035), Color::new(1.0, 0.7, 0.35, 0.09));
        }
        draw_circle(sx, sy, h * 0.085, rgb(255, 214, 140));
        // Three layers of hills, far to near
        let layer = |base: f32, amp: f32, freq: f32, phase: f32, c: Color| {
            let step = 6.0;
            let mut x = 0.0;
            while x < w + step {
                let y = base + (x * freq + phase).sin() * amp + (x * freq * 2.3 + phase * 1.7).sin() * amp * 0.4;
                draw_rectangle(x, y, step + 1.0, h - y, c);
                x += step;
            }
        };
        layer(h * 0.6, h * 0.04, 0.004, 1.0, rgb(126, 62, 86));
        // Castle on the middle hill
        let cxp = w * 0.13;
        let cy = h * 0.58;
        let wall = rgb(64, 34, 60);
        draw_rectangle(cxp - u * 4.0, cy - u * 3.0, u * 8.0, u * 3.5, wall);
        for k in 0..5 {
            draw_rectangle(cxp - u * 4.0 + k as f32 * u * 1.8, cy - u * 3.6, u * 0.9, u * 0.7, wall);
        }
        draw_rectangle(cxp - u * 1.2, cy - u * 6.5, u * 2.4, u * 4.0, wall);
        draw_triangle(vec2(cxp - u * 1.6, cy - u * 6.5), vec2(cxp + u * 1.6, cy - u * 6.5), vec2(cxp, cy - u * 8.6), rgb(84, 40, 70));
        for (dx, dy) in [(-3.0, -1.8), (-1.6, -1.8), (2.2, -1.8), (0.0, -5.2), (-0.2, -3.8)] {
            let flick = 0.75 + 0.25 * (t * 7.0 + dx).sin();
            draw_rectangle(cxp + dx * u, cy + dy * u, u * 0.4, u * 0.6, Color::new(1.0, 0.78, 0.35, flick));
        }
        // Flag on the keep
        draw_line(cxp, cy - u * 8.6, cxp, cy - u * 10.2, 2.0, rgb(40, 24, 30));
        let wave = (t * 4.0).sin() * u * 0.2;
        draw_triangle(vec2(cxp, cy - u * 10.2), vec2(cxp, cy - u * 9.4), vec2(cxp + u * 1.6, cy - u * 9.8 + wave), rgb(226, 70, 48));
        layer(h * 0.68, h * 0.05, 0.006, 2.4, rgb(86, 44, 66));
        layer(h * 0.78, h * 0.035, 0.009, 4.0, rgb(52, 30, 48));
        }
        // Road with the army marching along it
        let tile = (u * 2.6).floor();
        let gy = h - tile * 0.9;
        draw_rectangle(0.0, gy + tile * 0.7, w, h - gy, rgb(40, 24, 36));
        draw_rectangle(0.0, gy + tile * 0.72, w, tile * 0.08, rgb(110, 70, 60));
        let party = [
            (Class::Lord, WeaponKind::Sword),
            (Class::Cavalier, WeaponKind::Lance),
            (Class::Lancer, WeaponKind::Lance),
            (Class::Archer, WeaponKind::Bow),
            (Class::Mage, WeaponKind::Magic),
            (Class::PegasusKnight, WeaponKind::Lance),
            (Class::Cleric, WeaponKind::Staff),
            (Class::Thief, WeaponKind::Sword),
        ];
        // The army stands in a line on the road, idle (breathing), facing right - only on
        // the main menu: the longer sub-screens (Settings...) reach down over the road.
        let lead = w * 0.62;
        let party: &[(Class, WeaponKind)] = if matches!(self.view, TitleView::Main) { &party } else { &[] };
        for (i, (class, weapon)) in party.iter().enumerate() {
            let x = lead - i as f32 * tile * 1.1;
            let mut look = UnitLook::plain(*class, Team::Player, *weapon);
            // Kael leads the march with his own sprites (no common Lord sheet: he is the only one).
            if *class == Class::Lord {
                look.hero = sprites::has("Kael");
            }
            gfx::draw_unit_posed(look, x, gy - tile * 0.25, tile, false, 1.0, false, false, sprites::Pose::Idle);
        }
        // Embers rising
        for i in 0..70 {
            let fx = ((i * 7919) % 1000) as f32 / 1000.0;
            let fy = ((i * 104_729) % 1000) as f32 / 1000.0;
            let y = (fy * h - t * (14.0 + (i % 5) as f32 * 8.0)).rem_euclid(h);
            let x = fx * w + (t * 0.8 + i as f32).sin() * u * 0.6;
            let s = 2.0 + (i % 3) as f32;
            let a = (y / h).clamp(0.0, 1.0);
            draw_rectangle(x, y, s, s, Color::new(1.0, 0.55 + (i % 3) as f32 * 0.12, 0.2, 0.85 * a));
        }
        // Logo: the hand-made title image, in the space above the menu (the buttons start
        // at h * 0.19 + u * 3.3); the code-drawn title below is the fallback.
        let cx = w / 2.0;
        let ty = h * 0.19;
        let logo_box = Rect::new(cx - (w * 0.9).min(u * 26.0) / 2.0, u * 0.3, (w * 0.9).min(u * 26.0), ty + u * 2.6 - u * 0.3);
        if super::ui::portraits::draw_image_fit("logo", logo_box) {
            return;
        }
        let big = u * 3.2;
        let pulse = (t * 2.0).sin() * 0.5 + 0.5;
        let ex = cx;
        let ey = ty - big * 0.78;
        draw_circle(ex, ey, u * (1.4 + pulse * 0.2), Color::new(1.0, 0.5, 0.15, 0.25));
        draw_triangle(vec2(ex - u * 0.7, ey + u * 0.6), vec2(ex + u * 0.7, ey + u * 0.6), vec2(ex, ey - u * 1.2), rgb(255, 120, 40));
        draw_triangle(vec2(ex - u * 0.4, ey + u * 0.6), vec2(ex + u * 0.4, ey + u * 0.6), vec2(ex, ey - u * 0.5), rgb(255, 220, 120));
        let k = font::scale(big);
        let lx = cx - text_w("EMBERFALL", big) / 2.0;
        // Deep-red outline, then a two-tone gold face (light top, darker base).
        for (dx, dy) in [(-k, 0.0), (k, 0.0), (0.0, -k), (0.0, k), (k, k), (k * 2.0, k * 2.0)] {
            font::draw("EMBERFALL", lx + dx, ty + dy, big, rgb(96, 22, 18));
        }
        font::draw("EMBERFALL", lx, ty, big, rgb(250, 202, 92));
        let rw = u * 13.0;
        let ry = ty + u * 0.9;
        let rib = Rect::new(cx - rw / 2.0, ry, rw, u * 1.9);
        draw_triangle(vec2(rib.x - u * 1.0, rib.y + u * 0.2), vec2(rib.x, rib.y + u * 0.2), vec2(rib.x, rib.y + rib.h + u * 0.2), rgb(120, 24, 28));
        draw_triangle(vec2(rib.x + rib.w + u * 1.0, rib.y + u * 0.2), vec2(rib.x + rib.w, rib.y + u * 0.2), vec2(rib.x + rib.w, rib.y + rib.h + u * 0.2), rgb(120, 24, 28));
        gradient(rib, rgb(206, 60, 52), rgb(140, 30, 34));
        draw_rectangle_lines(rib.x, rib.y, rib.w, rib.h, 2.0, rgb(250, 202, 92));
        text_centered("T A C T I C S", cx, rib.y + u * 1.35, u * 1.0, INK);
    }

    fn title(&mut self) -> Option<Screen> {
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        let mut input = Input::poll();
        self.title_backdrop(w, h, u);

        let cx = w / 2.0;
        let full = (u * 18.0).min(w - u * 2.0);
        let gap = u * 0.45;
        let half = (full - gap) / 2.0;
        let bh = (u * 2.0).floor();
        let bx = cx - full / 2.0;
        let mut y = h * 0.19 + u * 3.3;

        match self.view {
            TitleView::Help => {
                let hw = (u * 28.0).min(w - u * 2.0);
                let hh = u * 1.0 * HELP.len() as f32 + u * 1.2;
                let r = Rect::new(cx - hw / 2.0, y, hw, hh);
                frame(r);
                for (i, line) in HELP.iter().enumerate() {
                    text(line, r.x + u, r.y + u * 1.4 + i as f32 * u, u * 0.75, INK);
                }
                y += hh + u * 0.4;
                if button(&mut input, Rect::new(bx, y.min(h - bh - u), full, bh), "Back", ButtonStyle::Normal, u) {
                    self.view = TitleView::Main;
                }
                return None;
            }
            TitleView::Settings => {
                // 7 settings + Back must fit on screen, even with Large Text.
                let gap = (u * 0.3).floor();
                let bh = bh.min(((h - y - u * 0.4) / 8.4 - gap).floor());
                let m = if self.profile.music { "Music: On" } else { "Music: Off" };
                if button(&mut input, Rect::new(bx, y, full, bh), m, ButtonStyle::Normal, u) {
                    self.profile.music = !self.profile.music;
                    audio::set_enabled(self.profile.music, self.profile.sfx);
                    storage::save_profile(&self.profile);
                }
                y += bh + gap;
                let s = if self.profile.sfx { "Sound Effects: On" } else { "Sound Effects: Off" };
                if button(&mut input, Rect::new(bx, y, full, bh), s, ButtonStyle::Normal, u) {
                    self.profile.sfx = !self.profile.sfx;
                    audio::set_enabled(self.profile.music, self.profile.sfx);
                    storage::save_profile(&self.profile);
                }
                y += bh + gap;
                let opts: [(&str, bool); 5] = [
                    ("Game Speed", self.profile.fast_moves),
                    ("Enemy Fight Scenes", !self.profile.skip_enemy_scenes),
                    ("Large Text", self.profile.large_text),
                    ("Vibration", self.profile.vibration),
                    ("Auto End Turn", self.profile.auto_end),
                ];
                for (k, (name, on)) in opts.iter().enumerate() {
                    let r = Rect::new(bx, y, full, bh);
                    let label = match k {
                        0 => format!("{}: {}", name, if *on { "Fast" } else { "Normal" }),
                        _ => format!("{}: {}", name, if *on { "On" } else { "Off" }),
                    };
                    if button(&mut input, r, &label, ButtonStyle::Normal, u) {
                        match k {
                            0 => self.profile.fast_moves = !self.profile.fast_moves,
                            1 => self.profile.skip_enemy_scenes = !self.profile.skip_enemy_scenes,
                            2 => self.profile.large_text = !self.profile.large_text,
                            4 => self.profile.auto_end = !self.profile.auto_end,
                            _ => {
                                self.profile.vibration = !self.profile.vibration;
                                if self.profile.vibration {
                                    haptics::buzz(40);
                                }
                            }
                        }
                        self.apply_settings();
                        storage::save_profile(&self.profile);
                    }
                    y += bh + gap;
                }
                if button(&mut input, Rect::new(bx, y, full, bh), "Back", ButtonStyle::Normal, u) {
                    self.view = TitleView::Main;
                }
                return None;
            }
            TitleView::Achievements => {
                let aw = (w - u * 2.0).min(u * 40.0);
                let rows = ACHIEVEMENTS.len().div_ceil(2);
                // Fit between the logo and a Back button at the bottom.
                let top = (y - u * 0.4).min(h * 0.3);
                let avail = h - top - bh - u * 1.4;
                let rh = ((avail - u * 2.4) / rows as f32).min(u * 1.9);
                let r = Rect::new(cx - aw / 2.0, top, aw, rows as f32 * rh + u * 2.4);
                frame(r);
                let got = ACHIEVEMENTS.iter().filter(|a| self.profile.has(a.id)).count();
                text(&format!("Achievements  {}/{}", got, ACHIEVEMENTS.len()), r.x + u, r.y + u * 1.3, u * 0.9, ACCENT);
                let colw = aw / 2.0 - u * 1.6;
                for (i, a) in ACHIEVEMENTS.iter().enumerate() {
                    let col = (i / rows) as f32;
                    let row = (i % rows) as f32;
                    let x = r.x + u + col * (aw / 2.0);
                    let yy = r.y + u * 2.5 + row * rh;
                    let on = self.profile.has(a.id);
                    text(if on { "*" } else { "-" }, x, yy, u * 0.8, if on { ACCENT } else { DIM });
                    // Shrink each line until it fits its column.
                    let fit = |t: &str, mut size: f32| {
                        while size > 8.0 && text_w(t, size) > colw {
                            size -= 1.0;
                        }
                        size
                    };
                    text(a.name, x + u * 0.8, yy, fit(a.name, u * 0.72), if on { INK } else { DIM });
                    text(a.desc, x + u * 0.8, yy + rh * 0.45, fit(a.desc, u * 0.6), DIM);
                }
                let by = (r.y + r.h + u * 0.6).min(h - bh - u * 0.3);
                if button(&mut input, Rect::new(bx, by, full, bh), "Back", ButtonStyle::Normal, u) {
                    self.view = TitleView::Main;
                }
                return None;
            }
            TitleView::ConfirmNew => {
                text_centered("Start over? Your saved progress will be lost.", cx, y + u, u * 0.9, BAD);
                y += u * 2.0;
                if button(&mut input, Rect::new(bx, y, full, bh), "Yes, new game", ButtonStyle::Danger, u) {
                    self.view = TitleView::Main;
                    return Some(self.new_game(None));
                }
                y += bh + gap;
                if button(&mut input, Rect::new(bx, y, full, bh), "Cancel", ButtonStyle::Normal, u) {
                    self.view = TitleView::Main;
                }
                return None;
            }
            TitleView::Main => {}
        }

        if let Some(menu) = self.title_saves.as_mut() {
            match menu.draw(&mut input, None) {
                saves::SaveResult::Load(c) => {
                    self.title_saves = None;
                    self.pending_load = Some(c);
                }
                saves::SaveResult::Close | saves::SaveResult::Quit => self.title_saves = None,
                _ => {}
            }
            return None;
        }
        let mut next = None;
        // Every title button uses one text size, set by the longest label on a half-width
        // button, so the menu reads evenly (settings toggles never change it).
        let ts = fit_size(&["New Game", "New Game+", "Normal Mode", "Permadeath OFF", "Achievements", "Settings", "How to Play", "Load Game"], half, u);
        if let Some(saved) = &self.saved {
            let ng = if saved.ng_plus > 0 { format!(" (NG+{})", saved.ng_plus) } else { String::new() };
            let mid = if saved.suspended.is_some() { " (in battle)" } else { "" };
            let label = format!("Continue - Chapter {}{}{}", saved.chapter + 1, mid, ng);
            if button_sized(&mut input, Rect::new(bx, y, full, bh), &label, ButtonStyle::Primary, ts) {
                let mut c = saved.clone();
                c.begin_chapter();
                next = Some(match c.suspended.clone() {
                    Some(sv) => Screen::Battle(Box::new({ let s = BattleScreen::resume(sv.battle, sv.chapter, c.battle_scenes); if c.arena_pending.is_some() && sv.chapter.is_none() { s.into_arena(c.arena_pending.as_ref().map_or(0, |a| a.bet)) } else { s } })),
                    None => Screen::Prep(Box::new(PrepScreen::new())),
                });
                self.campaign = Some(c);
            }
            y += bh + gap;
        }
        let style = if self.saved.is_some() { ButtonStyle::Normal } else { ButtonStyle::Primary };
        if button_sized(&mut input, Rect::new(bx, y, half, bh), "New Game", style, ts) {
            if self.saved.is_some() {
                self.view = TitleView::ConfirmNew;
            } else {
                next = Some(self.new_game(None));
            }
        }
        let ng_style = if self.profile.completed.is_some() { ButtonStyle::Primary } else { ButtonStyle::Disabled };
        if button_sized(&mut input, Rect::new(bx + half + gap, y, half, bh), "New Game+", ng_style, ts) {
            let prev = self.profile.completed.clone();
            next = Some(self.new_game(prev));
        }
        y += bh + gap;
        let diff = format!("{} Mode", self.difficulty.name());
        if button_sized(&mut input, Rect::new(bx, y, half, bh), &diff, ButtonStyle::Normal, ts) {
            self.difficulty = self.difficulty.next();
        }
        let label = if self.permadeath { "Permadeath ON" } else { "Permadeath OFF" };
        let st = if self.permadeath { ButtonStyle::Danger } else { ButtonStyle::Normal };
        if button_sized(&mut input, Rect::new(bx + half + gap, y, half, bh), label, st, ts) {
            self.permadeath = !self.permadeath;
        }
        y += bh + u * 0.15;
        let note = match self.difficulty {
            Difficulty::Easy => "Easy: weaker foes.",
            Difficulty::Normal => "Normal: the intended challenge.",
            Difficulty::Hard => "Hard: tougher, deadlier foes.",
        };
        let pd = if self.permadeath { " Fallen allies are lost forever." } else { " Fallen allies return." };
        let hint = format!("{}{}", note, pd);
        // One box size for every setting (the longest description decides), so switching
        // Easy / Normal / Hard or Permadeath never makes the box jump.
        let hw = ["Easy: weaker foes.", "Normal: the intended challenge.", "Hard: tougher, deadlier foes."]
            .iter()
            .flat_map(|n| [" Fallen allies are lost forever.", " Fallen allies return."].map(|p| text_w(&format!("{}{}", n, p), u * 0.65)))
            .fold(0.0f32, f32::max)
            + u * 1.6;
        draw_rectangle(cx - hw / 2.0, y + u * 0.05, hw, u * 1.0, Color::new(0.05, 0.03, 0.1, 0.7));
        text_centered(&hint, cx, y + u * 0.75, u * 0.65, INK);
        y += u * 1.2;
        if button_sized(&mut input, Rect::new(bx, y, half, bh), "Achievements", ButtonStyle::Normal, ts) {
            self.view = TitleView::Achievements;
        }
        if button_sized(&mut input, Rect::new(bx + half + gap, y, half, bh), "Settings", ButtonStyle::Normal, ts) {
            self.view = TitleView::Settings;
        }
        y += bh + gap;
        if button_sized(&mut input, Rect::new(bx, y, half, bh), "How to Play", ButtonStyle::Normal, ts) {
            self.view = TitleView::Help;
        }
        // Checked now and then, not every frame (it reads the slot files).
        if self.time - self.slots_checked.0 > 2.0 || self.slots_checked.0 == 0.0 {
            self.slots_checked = (self.time.max(0.001), (0..storage::SLOTS).any(|n| storage::slot_info(n).is_some()));
        }
        let any_slot = self.slots_checked.1;
        let ls = if any_slot { ButtonStyle::Normal } else { ButtonStyle::Disabled };
        if button_sized(&mut input, Rect::new(bx + half + gap, y, half, bh), "Load Game", ls, ts) && any_slot {
            self.title_saves = Some(saves::SaveMenu::new(saves::SaveMode::Load, false, false));
        }
        next
    }

    /// Starts a fresh campaign, or New Game+ from a finished one.
    fn new_game(&mut self, prev: Option<Campaign>) -> Screen {
        let mut c = match prev {
            Some(p) => Campaign::new_game_plus(&p),
            None => Campaign::new_with(self.permadeath, self.difficulty),
        };
        c.begin_chapter();
        storage::save(&c);
        self.saved = Some(c.clone());
        let s = Self::intro_story(&c);
        self.campaign = Some(c);
        s
    }
}
