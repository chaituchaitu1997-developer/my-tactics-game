pub mod ads;
pub mod audio;
pub mod font;
pub mod haptics;
pub mod clock;
pub mod i18n;
pub mod loading;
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
    Achievements,
    ConfirmNew,
    /// Test build only: pick any chapter to start at.
    ChapterSelect,
    /// The legendary heroes' shop.
    Legends,
}

pub struct App {
    screen: Screen,
    campaign: Option<Campaign>,
    saved: Option<Campaign>,
    /// A one-off line on the title screen (the arena game over).
    title_notice: Option<String>,
    /// Settings shows the language list instead of its rows (opened by the Language row).
    lang_picker: bool,
    profile: Profile,
    permadeath: bool,
    difficulty: Difficulty,
    view: TitleView,
    /// Achievement pop-ups: (name, seconds left).
    toasts: Vec<(String, f32)>,
    /// A short note from the ad / store layer ("Ad closed early: no reward.").
    ad_notice: Option<(String, f32)>,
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

/// Shown on the title screen after Kael falls in the arena with permadeath on.
const ARENA_GAME_OVER: &str = "Kael fell in the arena. With permadeath on, the campaign has ended. Manual saves can still be loaded.";

/// Camp message naming arena fighters lost for good (permadeath).
fn arena_fallen_line(fallen: &[String]) -> Option<String> {
    match fallen {
        [] => None,
        [one] => Some(format!("{} fell in the arena and is gone for good.", one)),
        [a, b] => Some(format!("{} and {} fell in the arena and are gone for good.", a, b)),
        many => Some(format!("{} fell in the arena and are gone for good.", many.join(", "))),
    }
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
            title_notice: None,
            lang_picker: false,
            profile,
            permadeath: true,
            difficulty: Difficulty::Normal,
            view: TitleView::Main,
            toasts: Vec::new(),
            ad_notice: None,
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
        i18n::set(i18n::Lang::from_code(&self.profile.language));
        settings::set(settings::Settings {
            fast: self.profile.fast_moves,
            skip_enemy_scenes: self.profile.skip_enemy_scenes,
            large_text: self.profile.large_text,
            vibration: self.profile.vibration,
            auto_end: self.profile.auto_end,
            enemy_range: self.profile.enemy_range,
            text_speed: self.profile.text_speed,
            team_shapes: self.profile.team_shapes,
            confirm_move: self.profile.confirm_move,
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

    /// Whether the screen is at rest (see `clock::pace`): menus, story and a battle that is
    /// waiting for the player. The ending's scrolling text always runs at full speed.
    pub fn calm(&self) -> bool {
        match &self.screen {
            Screen::Battle(b) => b.calm(),
            Screen::Ending => false,
            Screen::Title | Screen::Story(..) | Screen::Prep(_) => true,
        }
    }

    pub fn frame(&mut self) {
        let dt = clock::dt();
        self.time += dt;
        widgets::new_frame();
        // Purchases finished on the store sheet; then the store's view of Remove Ads
        // follows the profile (Google Play would restore both from the account).
        let bought = ads::take_purchases();
        for p in &bought {
            match p {
                ads::Product::RemoveAds => self.profile.remove_ads = true,
                ads::Product::Legend(n) => {
                    if !self.profile.legends_owned.contains(n) {
                        self.profile.legends_owned.push(n.clone());
                    }
                }
            }
        }
        if !bought.is_empty() {
            storage::save_profile(&self.profile);
        }
        ads::set_remove_ads(self.profile.remove_ads);
        // The Settings panel (and an advert or purchase sheet) takes all input while open.
        widgets::Input::block(settings::panel_open() || ads::busy());
        // Range: On / Off is switched inside the battle; keep it for the next battles.
        let range = settings::get().enemy_range;
        if range != self.profile.enemy_range {
            self.profile.enemy_range = range;
            storage::save_profile(&self.profile);
        }
        // Fight scenes is a setting like the others: the campaign follows it.
        if let Some(c) = self.campaign.as_mut() {
            c.battle_scenes = self.profile.fight_scenes;
        }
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
                    PrepExit::Arena(idx, partner, offer, seed) => match c.start_bout_from(idx, partner, *offer, seed) {
                        Some(b) => {
                            storage::save(c);
                            let mut s = BattleScreen::new(b, None, c.battle_scenes).into_arena(c.arena_pending.as_ref().map_or(0, |a| a.bet));
                            s.refund_ok = !c.ad_used(ads::Placement::ArenaRefund.key());
                            Some(Screen::Battle(Box::new(s)))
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
                    let mut prep = PrepScreen::new();
                    let mut over = false;
                    if let Some(c) = self.campaign.as_mut() {
                        c.suspended = None;
                        c.daily_pending = None;
                        if c.arena_pending.is_some() {
                            // The arena-refund ad (once per camp) gives the bet back.
                            if b.ad_bonus > 0 {
                                c.gold += b.ad_bonus;
                                c.mark_ad(ads::Placement::ArenaRefund.key());
                            }
                            let pay = c.finish_arena(b.battle(), false);
                            over = pay.game_over;
                            if let Some(line) = arena_fallen_line(&pay.fallen) {
                                prep.say(line);
                            }
                        } else if b.is_skirmish() {
                            c.keep_wear(b.battle());
                        }
                        if !over {
                            storage::save(c);
                        }
                    }
                    if over {
                        // Kael fell in the arena with permadeath on: the run is over. The
                        // autosave and its backups go (as with New Game); manual slots stay.
                        storage::delete();
                        self.saved = None;
                        self.campaign = None;
                        self.title_notice = Some(ARENA_GAME_OVER.to_string());
                        Some(Screen::Title)
                    } else {
                        Some(Screen::Prep(Box::new(prep)))
                    }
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
                        let team = c.arena_pending.as_ref().is_some_and(|a| a.partner.is_some());
                        // A win is never a game over: with permadeath, Kael's fall ends the bout as a defeat.
                        let pay = c.finish_arena(b.battle(), true);
                        self.profile.arena_wins += 1;
                        if team {
                            // Counts toward "Seasoned Veterans" (5 team bouts won).
                            self.profile.skirmish_wins += 1;
                        }
                        storage::save(c);
                        self.saved = Some(c.clone());
                        storage::save_profile(&self.profile);
                        let a_an = |name: &str| if name.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" };
                        let mut lines: Vec<String> = arena_fallen_line(&pay.fallen).into_iter().collect();
                        lines.extend(pay
                            .prizes
                            .iter()
                            .map(|p| match p.item {
                                Some(it) => format!("{} reached {} rank: won {} {}!", p.name, p.rank, a_an(it.info().name), it.info().name),
                                None => format!("{} reached {} rank: prize paid in gold!", p.name, p.rank),
                            }));
                        match pay.bonus {
                            Some(crate::logic::battle::Reward::Gold(g)) => lines.push(format!("Team win bonus: {} G!", g)),
                            Some(crate::logic::battle::Reward::Item(it)) => lines.push(format!("Team win bonus: {} {}!", a_an(it.info().name), it.info().name)),
                            Some(crate::logic::battle::Reward::Repair) => lines.push("Team win bonus: weapons repaired!".to_string()),
                            None => {}
                        }
                        let mut prep = PrepScreen::new();
                        if !lines.is_empty() {
                            prep.say(lines.join("  "));
                        }
                        Some(Screen::Prep(Box::new(prep)))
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
                        // The chapter's gold again, from the rewarded ad on the result panel.
                        c.gold += b.ad_bonus;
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
        if self.pending_load.is_some() {
            self.title_notice = None;
        }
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
        if settings::panel_open() {
            self.settings_panel();
        }
        if ads::busy() {
            let mut input = if ads::take_fresh() { widgets::Input::empty() } else { widgets::Input::poll_any() };
            ads::draw(&mut input, dt);
        }
        if let Some(n) = ads::take_notice() {
            // In camp, the camp's own message spot (placed clear of every button and price).
            match &mut self.screen {
                Screen::Prep(p) => p.say(n),
                _ => self.ad_notice = Some((n, 2.5)),
            }
        }
        if let Some((n, t)) = &mut self.ad_notice {
            *t -= dt;
            let u = ui_unit();
            let fs = u * 0.85;
            let mw = text_w(n, fs) + u * 2.4;
            // Top centre (below any achievement toasts), above the battle and title panels.
            let r = Rect::new((screen_width() - mw) / 2.0, u * 0.6 + self.toasts.len() as f32 * u * 3.2, mw, u * 1.9);
            let a = t.clamp(0.0, 1.0);
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.04, 0.05, 0.14, 0.95 * a));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.86, 0.72, 0.36, a));
            text_centered(n, r.x + r.w / 2.0, r.y + r.h / 2.0 + fs * 0.33, fs, Color::new(1.0, 0.9, 0.5, a));
            if *t <= 0.0 {
                self.ad_notice = None;
            }
        }
        self.draw_toasts(dt);
    }

    /// The one Settings panel, drawn over any screen: sound, speed, scenes, text size,
    /// vibration and auto end turn. Opened from the title screen, the camp and the
    /// battle menu, so the options are the same everywhere.
    fn settings_panel(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        // The tap that opened the panel is still in this frame's input: reading it again
        // would close the panel at once (the Settings button lies outside it) - the
        // flicker - or toggle whatever row it lands on. Skip input on the opening frame.
        let fresh = settings::take_fresh();
        let mut input = if fresh { widgets::Input::empty() } else { widgets::Input::poll_any() };
        if fresh {
            self.lang_picker = false;
        }
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.05, 0.6));
        if self.lang_picker {
            self.language_list(&mut input);
            return;
        }
        // Two columns of options, Close across the bottom.
        let on_off = |b: bool| if b { "On" } else { "Off" };
        let rows_list: Vec<(&str, String)> = vec![
            ("lang", format!("Language: {}", i18n::Lang::from_code(&self.profile.language).native_name())),
            ("music", format!("Music: {}", on_off(self.profile.music))),
            ("sfx", format!("Sound Effects: {}", on_off(self.profile.sfx))),
            ("speed", format!("Game Speed: {}", if self.profile.fast_moves { "Fast" } else { "Normal" })),
            ("tspeed", format!("Text Speed: {}", settings::text_speed_name(self.profile.text_speed))),
            ("scenes", format!("Fight Scenes: {}", on_off(self.profile.fight_scenes))),
            ("enemy", format!("Enemy Fight Scenes: {}", on_off(!self.profile.skip_enemy_scenes))),
            ("auto", format!("Auto End Turn: {}", on_off(self.profile.auto_end))),
            ("confirm", format!("Confirm Move: {}", on_off(self.profile.confirm_move))),
            ("shapes", format!("Team Shapes: {}", on_off(self.profile.team_shapes))),
            ("text", format!("Large Text: {}", on_off(self.profile.large_text))),
            ("vibe", format!("Vibration: {}", on_off(self.profile.vibration))),
        ];
        let per_col = rows_list.len().div_ceil(2);
        let rows = per_col + 1;
        let pw = (u * 30.0).min(w - u * 2.0);
        let gap = (u * 0.3).floor();
        let title_h = u * 2.6;
        let bh = ((h - u * 2.0 - title_h - u * 1.0) / rows as f32 - gap).min(u * 2.2).floor();
        let ph = title_h + rows as f32 * (bh + gap) + u * 0.8;
        let r = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(r, 0.97);
        text_centered("Settings", r.x + r.w / 2.0, r.y + u * 1.8, u * 1.2, ACCENT);
        let bx = r.x + u * 0.8;
        let full_w = r.w - u * 1.6;
        let col_gap = u * 0.6;
        let bw = ((full_w - col_gap) / 2.0).floor();
        let ts = fit_size(&rows_list.iter().map(|(_, l)| l.as_str()).collect::<Vec<_>>(), bw, u);
        let mut changed = false;
        for (n, (key, label)) in rows_list.iter().enumerate() {
            let (col, row) = (n / per_col, n % per_col);
            let b = Rect::new(bx + col as f32 * (bw + col_gap), r.y + title_h + row as f32 * (bh + gap), bw, bh);
            if button_sized(&mut input, b, label, ButtonStyle::Normal, ts) {
                changed = true;
                match *key {
                    "lang" => {
                        // Opens the list; nothing changes until a language is picked.
                        changed = false;
                        self.lang_picker = true;
                    }
                    "music" => self.profile.music = !self.profile.music,
                    "sfx" => self.profile.sfx = !self.profile.sfx,
                    "speed" => self.profile.fast_moves = !self.profile.fast_moves,
                    "tspeed" => self.profile.text_speed = (self.profile.text_speed + 1) % 4,
                    "enemy" => self.profile.skip_enemy_scenes = !self.profile.skip_enemy_scenes,
                    "text" => self.profile.large_text = !self.profile.large_text,
                    "auto" => self.profile.auto_end = !self.profile.auto_end,
                    "confirm" => self.profile.confirm_move = !self.profile.confirm_move,
                    "shapes" => self.profile.team_shapes = !self.profile.team_shapes,
                    "vibe" => {
                        self.profile.vibration = !self.profile.vibration;
                        if self.profile.vibration {
                            haptics::buzz(40);
                        }
                    }
                    _ => {
                        self.profile.fight_scenes = !self.profile.fight_scenes;
                        let on = self.profile.fight_scenes;
                        if let Some(c) = self.campaign.as_mut() {
                            c.battle_scenes = on;
                            storage::save(c);
                        }
                        if let Screen::Battle(b) = &mut self.screen {
                            b.set_scenes(on);
                        }
                    }
                }
            }
        }
        let y = r.y + title_h + per_col as f32 * (bh + gap);
        let cw = bw.min(u * 12.0);
        if changed {
            audio::set_enabled(self.profile.music, self.profile.sfx);
            self.apply_settings();
            storage::save_profile(&self.profile);
        }
        if button_sized(&mut input, Rect::new(r.x + (r.w - cw) / 2.0, y, cw, bh), "Close", ButtonStyle::Primary, ts) {
            settings::close_panel();
        }
        // A tap outside the panel closes it too.
        if input.take().is_some_and(|p| !r.contains(p)) {
            settings::close_panel();
        }
    }

    /// The language list inside Settings: every language by its own name, the current one
    /// framed in gold. Picking one switches at once and goes back to the Settings rows.
    fn language_list(&mut self, input: &mut widgets::Input) {
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        let langs = i18n::ALL;
        // Two columns, Back across the bottom.
        let per_col = langs.len().div_ceil(2);
        let rows = per_col + 1;
        let pw = (u * 24.0).min(w - u * 2.0);
        let gap = (u * 0.4).floor();
        let title_h = u * 2.6;
        let bh = ((h - u * 2.0 - title_h - u * 1.0) / rows as f32 - gap).min(u * 2.2).floor();
        let ph = title_h + rows as f32 * (bh + gap) + u * 0.8;
        let r = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(r, 0.97);
        text_centered("Language", r.x + r.w / 2.0, r.y + u * 1.8, u * 1.2, ACCENT);
        let bx = r.x + u * 0.8;
        let full_w = r.w - u * 1.6;
        let col_gap = u * 0.8;
        let bw = ((full_w - col_gap) / 2.0).floor();
        let names: Vec<&str> = langs.iter().map(|l| l.native_name()).collect();
        let ts = fit_size(&names, bw, u);
        let now = i18n::Lang::from_code(&self.profile.language);
        for (n, lang) in langs.into_iter().enumerate() {
            let (col, row) = (n / per_col, n % per_col);
            let b = Rect::new(bx + col as f32 * (bw + col_gap), r.y + title_h + row as f32 * (bh + gap), bw, bh);
            let picked = button_sized(input, b, lang.native_name(), ButtonStyle::Normal, ts);
            if lang == now {
                // The current language: a thick gold frame and an arrow on each side.
                let gold = Color::new(1.0, 0.82, 0.3, 1.0);
                draw_rectangle_lines(b.x - 6.0, b.y - 6.0, b.w + 12.0, b.h + 12.0, 6.0, gold);
                let (cy, s) = (b.y + b.h / 2.0, b.h * 0.28);
                let (l, rr) = (b.x + u * 0.7, b.x + b.w - u * 0.7);
                draw_triangle(vec2(l - s * 0.5, cy - s), vec2(l - s * 0.5, cy + s), vec2(l + s * 0.6, cy), gold);
                draw_triangle(vec2(rr + s * 0.5, cy - s), vec2(rr + s * 0.5, cy + s), vec2(rr - s * 0.6, cy), gold);
            }
            if picked {
                self.profile.language = lang.code().to_string();
                self.apply_settings();
                storage::save_profile(&self.profile);
                self.lang_picker = false;
            }
        }
        let y = r.y + title_h + per_col as f32 * (bh + gap);
        if button_sized(input, Rect::new(bx, y, full_w, bh), "Back", ButtonStyle::Primary, ts) {
            self.lang_picker = false;
        }
        if input.take().is_some_and(|p| !r.contains(p)) {
            self.lang_picker = false;
        }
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
        // The army marches slowly along the road from left to right (idle pose), leaves the
        // screen, waits a few seconds, then comes round again - only on the main menu: the
        // longer sub-screens (Settings...) reach down over the road.
        // Even gaps between the units' visible art, whatever their shape: each sheet's
        // measured width (a pegasus reaches further than a soldier) sets the step.
        let key_of = |c: &Class| if *c == Class::Lord { sprites::has("Kael") } else { sprites::for_class(*c) };
        let ext = |c: &Class| key_of(c).and_then(sprites::extent).unwrap_or((0.4, 0.4));
        let gap_px = tile * 0.3;
        let offsets: Vec<f32> = party
            .iter()
            .scan((0.0f32, None::<f32>), |(x, prev_left), (c, _)| {
                let (l, r) = ext(c);
                if let Some(pl) = *prev_left {
                    *x += (pl + r) * tile + gap_px;
                }
                *prev_left = Some(l);
                Some(*x)
            })
            .collect();
        let column = offsets.last().copied().unwrap_or(0.0) + tile; // the whole line
        let speed = tile * 0.55; // slow walk, in pixels per second
        let gap = 4.0; // seconds with the road empty between passes
        let travel = w + column + tile;
        let cycle = travel / speed + gap;
        let lead = -tile + (t.rem_euclid(cycle) * speed).min(travel + tile);
        let party: &[(Class, WeaponKind)] = if matches!(self.view, TitleView::Main) { &party } else { &[] };
        for (i, (class, weapon)) in party.iter().enumerate() {
            let x = lead - offsets[i];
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
            TitleView::ChapterSelect => {
                // Test build: every chapter, four per row, as "N. Title".
                let n = crate::logic::campaign::CHAPTER_COUNT;
                let cols = 4usize;
                let rows = n.div_ceil(cols);
                let gw = (w - u * 2.0).min(u * 44.0);
                let top = u * 3.2;
                draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.02, 0.06, 0.72));
                text_centered("Test: Chapter Select", cx, u * 1.6, u * 1.1, ACCENT);
                text_centered(&format!("Starts a new game at that chapter's camp ({} Mode, Permadeath {}). Replaces the autosave.", self.difficulty.name(), if self.permadeath { "ON" } else { "OFF" }), cx, u * 2.55, u * 0.6, INK);
                let back_h = (u * 1.9).floor();
                let gapc = u * 0.3;
                let cw = (gw - gapc * (cols as f32 - 1.0)) / cols as f32;
                let ch = ((h - top - back_h - u * 1.4 - gapc * (rows as f32 - 1.0)) / rows as f32).min(u * 2.0).floor();
                let labels: Vec<String> = (0..n).map(|k| format!("{}. {}", k + 1, chapter(k).title)).collect();
                let refs: Vec<&str> = labels.iter().map(|l| l.as_str()).collect();
                let fs = fit_size(&refs, cw, u * (ch / (u * 2.0)).min(1.0));
                let gx = cx - gw / 2.0;
                let mut pick = None;
                for (k, label) in labels.iter().enumerate() {
                    let r = Rect::new(gx + (k % cols) as f32 * (cw + gapc), top + (k / cols) as f32 * (ch + gapc), cw, ch);
                    if button_sized(&mut input, r, label, ButtonStyle::Normal, fs) {
                        pick = Some(k);
                    }
                }
                let by = top + rows as f32 * (ch + gapc) + u * 0.3;
                if button(&mut input, Rect::new(cx - u * 5.0, by, u * 10.0, back_h), "Back", ButtonStyle::Normal, u) {
                    self.view = TitleView::Main;
                }
                if let Some(k) = pick {
                    self.view = TitleView::Main;
                    let c = Campaign::test_start(k, self.permadeath, self.difficulty);
                    storage::save(&c);
                    self.saved = Some(c.clone());
                    let s = Self::intro_story(&c);
                    self.campaign = Some(c);
                    return Some(s);
                }
                return None;
            }
            TitleView::Legends => {
                self.legends_shop(&mut input, w, h, u);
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
            // Pieces are translated here: the full line's gaps sit side by side.
            let ng = if saved.ng_plus > 0 { format!(" (NG+{})", saved.ng_plus) } else { String::new() };
            let mid = if saved.suspended.is_some() { i18n::tr(" (in battle)").into_owned() } else { String::new() };
            let head = i18n::tr(&format!("Continue - Chapter {}", saved.chapter + 1)).into_owned();
            let label = format!("{}{}{}", head, mid, ng);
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
        } else if let Some(note) = &self.title_notice {
            // Where Continue would be: why there is nothing to continue (arena game over).
            let lines = wrap(note, full - u * 1.2, u * 0.72);
            let nh = (lines.len() as f32 * u * 0.9 + u * 0.6).max(bh);
            draw_rectangle(bx, y, full, nh, Color::new(0.12, 0.02, 0.04, 0.85));
            draw_rectangle_lines(bx, y, full, nh, 2.0, BAD);
            for (k, line) in lines.iter().enumerate() {
                text_centered(line, bx + full / 2.0, y + u * 0.95 + k as f32 * u * 0.9, u * 0.72, INK);
            }
            y += nh + gap;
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
        // Two sentences joined: each is translated on its own.
        let join = |n: &str, p: &str| format!("{}{}", i18n::tr(n), i18n::tr(p));
        let hint = join(note, pd);
        // One box size for every setting (the longest description decides), so switching
        // Easy / Normal / Hard or Permadeath never makes the box jump.
        let hw = ["Easy: weaker foes.", "Normal: the intended challenge.", "Hard: tougher, deadlier foes."]
            .iter()
            .flat_map(|n| [" Fallen allies are lost forever.", " Fallen allies return."].map(|p| text_w(&join(n, p), u * 0.65)))
            .fold(0.0f32, f32::max)
            + u * 1.6;
        draw_rectangle(cx - hw / 2.0, y + u * 0.05, hw, u * 1.0, Color::new(0.05, 0.03, 0.1, 0.7));
        text_centered(&hint, cx, y + u * 0.75, u * 0.65, INK);
        y += u * 1.2;
        if button_sized(&mut input, Rect::new(bx, y, half, bh), "Achievements", ButtonStyle::Normal, ts) {
            self.view = TitleView::Achievements;
        }
        if button_sized(&mut input, Rect::new(bx + half + gap, y, half, bh), "Settings", ButtonStyle::Normal, ts) {
            settings::open_panel();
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
        y += bh + gap;
        if crate::logic::campaign::TEST_BUILD {
            let ls = fit_size(&["Legendary Heroes", "Test: Chapter Select"], half, ts);
            if button_sized(&mut input, Rect::new(bx, y, half, bh), "Legendary Heroes", ButtonStyle::Primary, ls) {
                self.view = TitleView::Legends;
            }
            if button_sized(&mut input, Rect::new(bx + half + gap, y, half, bh), "Test: Chapter Select", ButtonStyle::Danger, ls) {
                self.view = TitleView::ChapterSelect;
            }
            if !clock::trailer() {
                text("TEST BUILD", u * 0.6, u * 1.2, u * 0.8, rgb(255, 120, 90));
            }
        } else if button_sized(&mut input, Rect::new(bx, y, full, bh), "Legendary Heroes", ButtonStyle::Primary, ts) {
            self.view = TitleView::Legends;
        }
        next
    }

    /// The legendary heroes' shop: one card per hero with what they bring, and Buy.
    /// Real purchases need Google Play Billing (not yet connected): the Real build shows
    /// the heroes but can't sell them yet; the Test build "buys" them for free.
    fn legends_shop(&mut self, input: &mut Input, w: f32, h: f32, u: f32) {
        use crate::logic::campaign::{legend_title, legend_unit, LEGENDS, TEST_BUILD};
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.02, 0.06, 0.8));
        let cx = w / 2.0;
        text_centered("Legendary Heroes", cx, u * 1.7, u * 1.3, ACCENT);
        text_centered("Each hero you own can join any chapter in an extra slot, from Chapter 1 on.", cx, u * 2.7, u * 0.62, INK);
        let gap = u * 0.6;
        let top = u * 3.4;
        let bh = (u * 1.9).floor();
        let bottom = h - bh - u * 1.0;
        let cw = ((w - u * 2.0 - gap * 2.0) / 3.0).min(u * 15.0);
        let gx = cx - (cw * 3.0 + gap * 2.0) / 2.0;
        let ch = bottom - top - u * 0.5;
        let mut buy = None;
        for (i, name) in LEGENDS.iter().enumerate() {
            let Some(un) = legend_unit(name) else { continue };
            let r = Rect::new(gx + i as f32 * (cw + gap), top, cw, ch);
            frame(r);
            let owned = self.profile.legends_owned.iter().any(|o| o == name);
            let ps = (ch * 0.36).min(cw - u * 2.0);
            gfx::draw_portrait_of(name, None, r.x + (cw - ps) / 2.0, r.y + u * 0.6, ps);
            let mut y = r.y + u * 0.6 + ps + u * 1.0;
            let title = legend_title(name);
            let (full_name, class) = title.split_once(", the ").unwrap_or((title, ""));
            let fit = |t: &str, mut size: f32| {
                while size > 8.0 && text_w(t, size) > cw - u * 1.2 {
                    size -= 1.0;
                }
                size
            };
            text_centered(full_name, r.x + cw / 2.0, y, fit(full_name, u * 0.85), ACCENT);
            y += u * 0.85;
            let cl = format!("{} (never promotes)", class);
            text_centered(&cl, r.x + cw / 2.0, y, fit(&cl, u * 0.6), INK);
            y += u * 0.95;
            let ts = u * 0.55;
            let mut lines = Vec::new();
            if let Some(it) = un.items.first() {
                lines.push((format!("{}: {}", it.name(), it.id.description()), DIM));
            }
            if let Some(sk) = un.skill {
                lines.push((format!("{}: {}", sk.name(), sk.description()), INK));
            }
            let st = un.stats;
            lines.push((format!("Lv 1: HP {} Str {} Skl {} Spd {} Lck {} Def {} Res {}", st.hp, st.pow, st.skl, st.spd, st.lck, st.def, st.res), DIM));
            let btn_y = r.y + ch - bh - u * 0.5;
            for (line, c) in lines {
                for l in wrap(&line, cw - u * 1.2, ts) {
                    if y + ts > btn_y - u * 0.3 {
                        break;
                    }
                    text(&l, r.x + u * 0.6, y, ts, c);
                    y += ts * 1.25;
                }
                y += ts * 0.4;
            }
            let b = Rect::new(r.x + u * 0.6, btn_y, cw - u * 1.2, bh);
            if owned {
                button(input, b, "Owned", ButtonStyle::Disabled, u * 0.8);
            } else if ads::store_on() {
                let label = if TEST_BUILD { "Buy (test, free)".to_string() } else { format!("Buy {}", ads::Product::Legend(name.to_string()).price_hint()) };
                if button(input, b, &label, ButtonStyle::Primary, u * 0.8) {
                    buy = Some(name.to_string());
                }
            } else {
                button(input, b, "Coming with Google Play", ButtonStyle::Disabled, u * 0.7);
            }
        }
        // The store sheet confirms; the purchase lands in the profile when it completes.
        if let Some(n) = buy {
            ads::buy(ads::Product::Legend(n));
        }
        let by = h - bh - u * 0.5;
        let bw = u * 9.0;
        if button(input, Rect::new(cx - bw / 2.0, by, bw, bh), "Back", ButtonStyle::Normal, u * 0.85) {
            self.view = TitleView::Main;
        }
        // Remove Ads: ad rewards come without watching.
        if ads::store_on() {
            let rb = Rect::new(cx - bw * 1.5 - u * 0.6, by, bw, bh);
            if self.profile.remove_ads {
                button(input, rb, "Ads removed", ButtonStyle::Disabled, u * 0.75);
            } else if button(input, rb, "Remove Ads", ButtonStyle::Primary, u * 0.75) {
                ads::buy(ads::Product::RemoveAds);
            }
        }
        if TEST_BUILD {
            let any = !self.profile.legends_owned.is_empty() || self.profile.remove_ads;
            if button(input, Rect::new(cx + bw / 2.0 + u * 0.6, by, bw, bh), "Reset purchases", if any { ButtonStyle::Danger } else { ButtonStyle::Disabled }, u * 0.75) && any {
                self.profile.legends_owned.clear();
                self.profile.remove_ads = false;
                storage::save_profile(&self.profile);
            }
        } else {
            let note = if ads::store_on() { "Demo store: nothing is charged yet." } else { "Purchases open with the Google Play release." };
            text(note, cx + bw / 2.0 + u * 0.6, by + bh * 0.62, u * 0.6, DIM);
        }
    }

    /// Starts a fresh campaign, or New Game+ from a finished one.
    fn new_game(&mut self, prev: Option<Campaign>) -> Screen {
        self.title_notice = None;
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
