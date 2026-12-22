//! Battle presentation: turns logic results into animations and handles taps.
//!
//! Logic changes are applied to `Battle` instantly; the screen then replays
//! them through a queue of visual effects (`Fx`) using its own copy of unit
//! positions/HP/teams, so rendering never leaks into the rules.

use std::collections::{HashSet, VecDeque};
use std::f32::consts::PI;

use macroquad::prelude::*;

use super::audio;
use super::gfx::{self, rgb, UnitLook};
use super::widgets::*;
use crate::logic::ai::{self, AiAction};
use crate::logic::battle::{Battle, CombatReport, ItemUse, Objective, Outcome, Phase, PhaseStart, Reward, XpEvent};
use crate::logic::campaign::{chapter, Line};
use crate::logic::combat::{self, Forecast, Side, SideForecast};
use crate::logic::items::{ItemKind, MAX_ITEMS};
use crate::logic::pathfinding::Reach;
use crate::logic::terrain::{MoveType, Terrain};
use crate::logic::unit::{Element, WeaponKind};
use crate::logic::unit::{LevelUp, Promotion, Team, Weapon, STAT_NAMES};
use crate::logic::Pos;

pub enum BattleExit {
    Stay,
    /// Save the battle in progress to this slot (the App builds the snapshot).
    SaveTo(usize),
    /// Load a saved game.
    Load(Box<crate::logic::campaign::Campaign>),
    Victory,
    Retry,
    Title,
    /// Menu > Back to Title: save the battle as it stands (Continue resumes it), then the title.
    SuspendToTitle,
    /// Leave a lost skirmish and return to camp.
    Camp,
}

const STEP_TIME: f32 = 0.07;
const STRIKE_TIME: f32 = 0.7;

enum Fx {
    Banner { text: String, color: Color },
    /// Chapter title card at the start of a battle.
    Card { top: String, title: String, sub: String },
    Notice { text: String, color: Color },
    Pause(f32),
    Move { unit: usize, path: Vec<Pos> },
    CombatBegin { a: usize, d: usize, f: Box<Forecast>, w: Box<(Option<Weapon>, Option<Weapon>)> },
    Strike { by: usize, target: usize, hit: bool, crit: bool, damage: i32, hp_after: i32 },
    CombatEnd,
    Heal { target: usize, amount: i32, hp_after: i32 },
    Die { unit: usize },
    Spawn { unit: usize },
    /// Glide the camera back to where it was (after showing reinforcements).
    CamBack(Vec2),
    Xp { unit: usize, from: i32, gained: i32 },
    LevelUp { unit: usize, lv: LevelUp },
    Promote { unit: usize, p: Promotion },
    Say { speaker: String, text: String },
    Recruit { unit: usize },
    /// A legendary hero changing form (Korrath's Transform): sparks gather, a flash and
    /// a pillar of light, then a shockwave; the new form appears at the flash.
    Transform { unit: usize },
}

/// Length of the Transform effect, and the point (0..1) where the new form appears.
const TRANSFORM_TIME: f32 = 1.5;
pub const TRANSFORM_SWAP: f32 = 0.45;

impl Fx {
    /// None = waits for a tap.
    fn duration(&self) -> Option<f32> {
        Some(match self {
            Fx::Banner { .. } => 1.3,
            Fx::Card { .. } => 2.8,
            Fx::Notice { .. } => 1.2,
            Fx::Pause(t) => *t,
            Fx::Move { path, .. } => STEP_TIME * path.len().saturating_sub(1) as f32,
            Fx::CombatBegin { .. } => 0.3,
            Fx::Strike { .. } => STRIKE_TIME,
            Fx::CombatEnd => 0.35,
            Fx::Heal { .. } => 0.8,
            Fx::Die { .. } => 0.7,
            Fx::Spawn { .. } => 0.5,
            Fx::CamBack(_) => 0.45,
            Fx::Xp { .. } => 1.1,
            Fx::Recruit { .. } => 0.6,
            Fx::Transform { .. } => TRANSFORM_TIME,
            Fx::LevelUp { .. } | Fx::Promote { .. } | Fx::Say { .. } => return None,
        })
    }
}

struct Float {
    text: String,
    pos: Vec2,
    t: f32,
    color: Color,
}

/// Commands of the unit action menu, in display order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    Attack,
    Transform,
    Heal,
    Talk,
    Steal,
    Rescue,
    Drop,
    Seize,
    Unlock,
    Open,
    Visit,
    Items,
    Trade,
    Status,
    Wait,
    Cancel,
}

impl Act {
    fn label(self) -> &'static str {
        match self {
            Act::Attack => "Attack",
            Act::Transform => "Transform",
            Act::Heal => "Heal",
            Act::Talk => "Talk",
            Act::Steal => "Steal",
            Act::Rescue => "Rescue",
            Act::Drop => "Drop",
            Act::Seize => "Seize",
            Act::Unlock => "Unlock",
            Act::Open => "Open",
            Act::Visit => "Visit",
            Act::Items => "Items",
            Act::Trade => "Trade",
            Act::Status => "Status",
            Act::Wait => "Wait",
            Act::Cancel => "Cancel",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TargetKind {
    Attack,
    Heal,
    Talk,
    Steal,
    Trade,
    Rescue,
}

enum Mode {
    Idle,
    Selected { unit: usize, reach: Reach, dests: HashSet<Pos>, threat: HashSet<Pos> },
    Menu { unit: usize, from: Pos },
    Items { unit: usize, from: Pos },
    /// Passing items to an adjacent ally; does not end the turn.
    Trade { unit: usize, from: Pos, partner: usize },
    Target { unit: usize, from: Pos, targets: Vec<usize>, kind: TargetKind, chosen: Option<usize> },
    EnemyPhase { queue: VecDeque<usize> },
    Over { victory: bool },
    /// Choosing where to set down a carried ally.
    Drop { unit: usize, from: Pos, tiles: Vec<Pos> },
    /// Character profile; `back` returns to that unit's action menu.
    Status { unit: usize, back: Option<(usize, Pos)> },
}

pub struct BattleScreen {
    b: Battle,
    chapter: usize,
    skirmish: bool,
    boss_music: bool,
    title: String,
    talks: Vec<(&'static str, Vec<Line>)>,
    mode: Mode,
    fx: VecDeque<Fx>,
    fx_t: f32,
    fx_started: bool,
    vis_pos: Vec<Vec2>,
    vis_hp: Vec<i32>,
    /// Level and max HP to show while a level-up is still waiting to play
    /// (the rules apply it at once; the screen catches up when its popup shows).
    pre_level: Vec<Option<(i32, i32)>>,
    vis_alpha: Vec<f32>,
    vis_team: Vec<Team>,
    floats: Vec<Float>,
    combat_pair: Option<(usize, usize)>,
    inspect: Option<Pos>,
    /// Movement and threat area of an inspected enemy.
    inspect_range: Option<(HashSet<Pos>, HashSet<Pos>)>,
    show_danger: bool,
    /// End Turn was tapped (needed when Auto End Turn is off).
    end_requested: bool,
    /// The top-right Menu (Range, zoom, minimap) is unfolded.
    tools_open: bool,
    /// Gold from a rewarded ad on the result panel (chapter gold again, or the arena bet
    /// back); the app adds it when the battle closes.
    pub ad_bonus: i32,
    /// The arena-refund ad is still available at this camp.
    pub refund_ok: bool,
    /// Last unit picked by the Next Unit button (cycles through those still to act).
    next_pick: Option<usize>,
    /// The Save / Load screen, when open.
    saves: Option<super::saves::SaveMenu>,
    /// The Objectives panel is open.
    objectives_open: bool,
    /// Menu > Back to Title is asking "are you sure?".
    title_confirm: bool,
    /// Enemy phase on hold (the Pause button): nothing moves until Resume.
    paused: bool,
    /// Arena: the "Give up the bout?" panel is open.
    give_up_confirm: bool,
    /// Steal: (target, choice) = which of `steal_options` the thief goes for.
    steal_pick: (usize, usize),
    /// An arena bout (one fighter each side; losing only costs the bet).
    arena: bool,
    /// Villages already warned about (side quest reminder).
    warned_villages: Vec<usize>,
    /// Gold staked on this arena bout (a win pays double).
    arena_bet: i32,
    /// Everyone's record when the battle began (for the battle's MVP).
    start_records: Vec<(String, crate::logic::unit::Record)>,
    /// Where the trading unit started its move (Cancel returns there).
    trade_origin: Option<Pos>,
    /// Settings > Confirm Move: the tile tapped once (a second tap there moves).
    move_pick: Option<Pos>,
    /// The battle as it was before the unit now selected acted (kept if it does act).
    pending_snap: Option<(usize, Battle)>,
    /// The battle before the last finished action: what Undo goes back to.
    undo_snap: Option<Battle>,
    /// First-battle tutorial step (0 = off, 1..=5 active, 6 = finished).
    pub tutorial: u8,
    /// Tutorial steps already seen (from the profile) and those shown this battle.
    pub tips_seen: Vec<String>,
    pub tips_new: Vec<String>,
    /// Steps shown during this battle (kept, unlike the tips_new outbox).
    shown_here: Vec<String>,
    /// Tutorial tips the player tapped away, and the one fading out (id, start time).
    tips_dismissed: Vec<String>,
    tip_fade: Option<(String, f32)>,
    /// The tip on screen and when it first appeared.
    tip_since: Option<(String, f32)>,
    /// Set when a new player phase begins (the app saves the battle then).
    checkpoint: bool,
    /// Minimap shown on large maps (toggle).
    show_minimap: bool,
    /// Seconds since the current menu window opened (slide-in), and which kind it was.
    menu_t: f32,
    menu_kind: u8,
    danger: Option<HashSet<Pos>>,
    time: f32,
    cam: Vec2,
    cam_target: Option<Vec2>,
    zoom: usize,
    /// Enemy phase fast-forward.
    fast: bool,
    /// Last layout, for camera decisions made outside drawing.
    lay: Option<Layout>,
    /// Show close-up battle scenes for fights.
    scenes: bool,
    scene: Option<Scene>,
    scene_skip: bool,
    /// When the current close-up started (`self.time`): a tap in its first moments is
    /// the tap that confirmed the attack, not a request to skip it.
    scene_started: f32,
    impact_done: bool,
}

/// The fight currently shown as a close-up scene.
struct Scene {
    a: usize,
    d: usize,
    f: Forecast,
    /// Weapons the two fought with: a weapon that breaks mid-fight still shows.
    w: (Option<Weapon>, Option<Weapon>),
    terrain: crate::logic::terrain::Terrain,
}

const SCENE_STRIKE: f32 = 1.15;
const SCENE_IMPACT: f32 = 0.5;

fn pv(p: Pos) -> Vec2 {
    vec2(p.x as f32, p.y as f32)
}

fn team_ink(team: Team) -> Color {
    match team {
        Team::Player => ALLY,
        Team::Enemy => BAD,
        Team::Ally => ALLY_GREEN,
    }
}

impl BattleScreen {
    /// Continues a battle saved at the start of a player phase.
    pub fn resume(b: Battle, chapter_index: Option<usize>, scenes: bool) -> BattleScreen {
        let mut s = Self::build(b, chapter_index, scenes, false);
        s.fx.clear();
        let turn = s.b.turn;
        s.fx.push_back(Fx::Card { top: "RESUMED".into(), title: s.title.clone(), sub: format!("Turn {}  -  {}", turn, s.b.objective_text()) });
        s
    }

    /// `chapter_index` None = an optional skirmish.
    pub fn new(b: Battle, chapter_index: Option<usize>, scenes: bool) -> BattleScreen {
        Self::build(b, chapter_index, scenes, true)
    }

    fn build(mut b: Battle, chapter_index: Option<usize>, scenes: bool, fresh: bool) -> BattleScreen {
        if fresh {
            b.begin_phase(Phase::Player);
        }
        let (title, talks) = match chapter_index {
            Some(n) => {
                let def = chapter(n);
                (def.title.to_string(), def.talks)
            }
            None => ("Skirmish".to_string(), Vec::new()),
        };
        let boss_music = matches!(chapter_index, Some(16) | Some(23));
        let mut s = BattleScreen {
            b,
            chapter: chapter_index.unwrap_or(0),
            skirmish: chapter_index.is_none(),
            boss_music,
            title,
            talks,
            mode: Mode::Idle,
            fx: VecDeque::new(),
            fx_t: 0.0,
            fx_started: false,
            vis_pos: Vec::new(),
            vis_hp: Vec::new(),
            pre_level: Vec::new(),
            vis_alpha: Vec::new(),
            vis_team: Vec::new(),
            floats: Vec::new(),
            combat_pair: None,
            inspect: None,
            inspect_range: None,
            show_danger: super::settings::get().enemy_range,
            end_requested: false,
            tools_open: false,
            ad_bonus: 0,
            refund_ok: false,
            next_pick: None,
            saves: None,
            objectives_open: false,
            title_confirm: false,
            paused: false,
            give_up_confirm: false,
            steal_pick: (usize::MAX, 0),
            arena: false,
            warned_villages: Vec::new(),
            arena_bet: 0,
            start_records: Vec::new(),
            trade_origin: None,
            move_pick: None,
            pending_snap: None,
            undo_snap: None,
            show_minimap: true,
            checkpoint: true,
            tutorial: 0,
            tips_seen: Vec::new(),
            tips_new: Vec::new(),
            shown_here: Vec::new(),
            tips_dismissed: Vec::new(),
            tip_fade: None,
            tip_since: None,
            menu_t: 0.0,
            menu_kind: 0,
            danger: None,
            time: 0.0,
            cam: Vec2::ZERO,
            cam_target: None,
            zoom: 1,
            fast: false,
            lay: None,
            scenes,
            scene: None,
            scene_skip: false,
            scene_started: 0.0,
            impact_done: false,
        };
        if let Some(lord) = s.b.units.iter().find(|u| u.is_lord) {
            let l = Layout::compute(s.b.map.width, s.b.map.height, s.zoom, Vec2::ZERO);
            s.cam = l.centred_loose(pv(lord.pos));
        }
        s.start_records = s.b.units.iter().filter(|u| u.team == Team::Player).map(|u| (u.name.clone(), u.record)).collect();
        s.sync_vis();
        // Only the living are drawn: a battle loaded mid-way already has fallen units
        // (theirs and ours), and they must stay gone.
        for (a, u) in s.vis_alpha.iter_mut().zip(&s.b.units) {
            *a = if u.alive && !u.carried { 1.0 } else { 0.0 };
        }
        let top = if s.skirmish { "SKIRMISH".to_string() } else { format!("CHAPTER {}", s.chapter + 1) };
        let title = if s.skirmish { "A Chance Encounter".to_string() } else { s.title.clone() };
        let mut sub = s.b.objective_text();
        if let (false, Some((q, _))) = (s.skirmish, crate::logic::campaign::side_quest(s.chapter)) {
            sub = format!("{}   -   Side quest: {}", sub, q.text());
        }
        s.fx.push_back(Fx::Card { top, title, sub });
        s
    }

    /// Turns on the step-by-step hints (first Chapter 1 battle only).
    pub fn with_tutorial(mut self, on: bool, seen: Vec<String>) -> Self {
        self.tutorial = if on { 1 } else { 0 };
        self.tips_seen = seen;
        self
    }

    /// The tutorial has just finished (the app records it).
    pub fn tutorial_finished(&self) -> bool {
        self.tutorial == 6
    }

    /// Shows the current tutorial hint and advances when the player does what it asks.
    fn tutorial_hint(&mut self, lay: &Layout, touched: bool) {
        if self.tutorial == 0 || self.tutorial >= 6 || !self.fx.is_empty() {
            return;
        }
        let lord = self.b.units.iter().position(|u| u.is_lord && u.alive);
        let acted = self.b.units.iter().any(|u| u.team == Team::Player && u.done);
        // Advance on what the player has done.
        match (self.tutorial, &self.mode) {
            (1, Mode::Selected { .. }) => self.tutorial = 2,
            (2, Mode::Menu { .. }) => self.tutorial = 3,
            (3, Mode::Idle) if acted => self.tutorial = 4,
            (4, Mode::EnemyPhase { .. }) => self.tutorial = 5,
            (5, Mode::Idle) if self.b.turn >= 3 => self.tutorial = 6,
            _ => {}
        }
        let u = lay.u;
        // Never repeat a step: skip ones seen before, record new ones as they appear.
        let id = format!("tut{}", self.tutorial);
        let was_seen = self.tips_seen.contains(&id) && !self.shown_here.contains(&id);
        if was_seen {
            // Already shown in an earlier session: stay silent, but keep following the
            // player's progress so later (unseen) steps appear at the right moment.
            return;
        }
        let (text_s, target): (&str, Option<Vec2>) = match self.tutorial {
            1 if matches!(self.mode, Mode::Idle) => ("Tap Kael (blue, with the gold sword) to select him.", lord.map(|i| lay.tile_rect(self.vis_pos[i].x, self.vis_pos[i].y).center())),
            2 if matches!(self.mode, Mode::Selected { .. }) => ("Blue squares show where he can move; red, where he can strike. Tap a blue square.", None),
            3 if matches!(self.mode, Mode::Menu { .. }) => ("Choose an action. Attack appears when an enemy is in reach. Wait ends his move.", None),
            4 if matches!(self.mode, Mode::Idle) => ("Move your other units the same way, or tap End Turn when you're done.", Some(vec2(screen_width() - u * 4.4, u * 1.6))),
            5 if matches!(self.mode, Mode::Idle) => ("Tip: tap an enemy to see how far it can move and attack. Keep Kael out of trouble: if he falls, the battle is lost.", None),
            _ => return,
        };
        if self.tips_dismissed.contains(&id) && self.tip_fade.as_ref().is_none_or(|(f, _)| *f != id) {
            return; // tapped away
        }
        if !self.shown_here.contains(&id) {
            self.shown_here.push(id.clone());
            self.tips_new.push(id.clone());
        }
        // Any touch fades the tip out (the touch still does its normal job).
        const FADE: f32 = 0.35;
        if self.tip_since.as_ref().is_none_or(|(s, _)| *s != id) {
            self.tip_since = Some((id.clone(), self.time));
        }
        // The touch that brings a new step up must not dismiss it at once.
        let settled = self.tip_since.as_ref().is_some_and(|(_, t)| self.time - t > 0.25);
        if touched && settled && !self.tips_dismissed.contains(&id) {
            self.tips_dismissed.push(id.clone());
            self.tip_fade = Some((id.clone(), self.time));
        }
        let alpha = match &self.tip_fade {
            Some((f, t0)) if *f == id => {
                let k = 1.0 - (self.time - t0) / FADE;
                if k <= 0.0 {
                    self.tip_fade = None;
                    return;
                }
                k
            }
            _ => 1.0,
        };
        let w = (screen_width() * 0.5).max(u * 20.0).min(screen_width() - u * 2.0);
        let lines = wrap(text_s, w - u * 2.4, u * 0.85);
        let h = u * 1.4 + lines.len() as f32 * u * 1.05;
        let r = Rect::new((screen_width() - w) / 2.0, screen_height() * 0.16, w, h);
        let pulse = (self.time * 4.0).sin() * 0.5 + 0.5;
        window(r, 0.96 * alpha);
        draw_rectangle_lines(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 3.0, Color::new(1.0, 0.85, 0.35, (0.5 + pulse * 0.5) * alpha));
        let ink = Color::new(INK.r, INK.g, INK.b, alpha);
        for (k, l) in lines.iter().enumerate() {
            text(l, r.x + u * 1.2, r.y + u * 1.4 + k as f32 * u * 1.05, u * 0.85, ink);
        }
        if let Some(tp) = target {
            // Bouncing arrow pointing at the target.
            let bounce = pulse * u * 0.6;
            let (ax, ay) = (tp.x, tp.y - u * 2.4 - bounce);
            draw_triangle(vec2(ax - u * 0.8, ay - u * 0.9), vec2(ax + u * 0.8, ay - u * 0.9), vec2(ax, ay), Color::new(0.2, 0.1, 0.0, alpha));
            draw_triangle(vec2(ax - u * 0.6, ay - u * 0.8), vec2(ax + u * 0.6, ay - u * 0.8), vec2(ax, ay - u * 0.1), Color::new(ACCENT.r, ACCENT.g, ACCENT.b, alpha));
        }
    }

    /// Main goal, side quest and S-rank pace with progress. Any tap closes it.
    /// "Back to Title?" with Yes / No. Yes saves the battle so Continue picks it up.
    fn title_confirm_panel(&mut self, input: &mut Input) -> BattleExit {
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.1, 0.7));
        let pw = (u * 24.0).min(w - u * 2.0);
        let body = wrap("Your battle is saved as it stands. Choose Continue on the title screen to carry on from this turn.", pw - u * 2.4, u * 0.75);
        let ph = u * 7.4 + body.len() as f32 * u * 1.0;
        let panel = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(panel, 0.98);
        text("Save and quit to the title?", panel.x + u * 1.2, panel.y + u * 1.9, u, ACCENT);
        let mut y = panel.y + u * 3.3;
        for l in body {
            text(&l, panel.x + u * 1.2, y, u * 0.75, INK);
            y += u * 1.0;
        }
        let bw = (pw - u * 3.4) / 2.0;
        let bh = (u * 2.0).floor();
        let by = panel.y + panel.h - bh - u * 1.0;
        if button(input, Rect::new(panel.x + u * 1.2, by, bw, bh), "No", ButtonStyle::Normal, u * 0.9) {
            self.title_confirm = false;
        }
        if button(input, Rect::new(panel.x + panel.w - u * 1.2 - bw, by, bw, bh), "Yes", ButtonStyle::Primary, u * 0.9) {
            self.title_confirm = false;
            return BattleExit::SuspendToTitle;
        }
        BattleExit::Stay
    }

    /// The battle Menu: a panel in the middle of the screen with the less-used options in
    /// two columns (Objectives, Save / Load, Settings, Map, Save & Quit). Close, or
    /// a tap outside the panel, returns to the map.
    fn menu_panel(&mut self, lay: &Layout, input: &mut Input) {
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.1, 0.6));
        // Options shown here (arena bouts can't be saved or left).
        // (Range has its own button beside Menu, so it isn't repeated here.)
        let mut opts: Vec<(&str, String)> = vec![("obj", "Objectives".into())];
        if !self.arena {
            opts.push(("saves", "Save / Load".into()));
        }
        opts.push(("settings", "Settings".into()));
        if lay.scrollable() {
            opts.push(("map", if self.show_minimap { "Map: On".into() } else { "Map: Off".into() }));
        }
        if !self.arena {
            opts.push(("quit", "Save & Quit".into()));
        }
        let rows = opts.len().div_ceil(2);
        let bh = (u * 2.1).floor();
        let gap = u * 0.5;
        let pw = (u * 22.0).min(w - u * 2.0);
        let ph = u * 3.4 + rows as f32 * (bh + gap) + bh + u * 1.2;
        let panel = Rect::new(((w - pw) / 2.0).floor(), ((h - ph) / 2.0).floor(), pw, ph);
        window(panel, 0.98);
        text("Menu", panel.x + u * 1.2, panel.y + u * 1.9, u, ACCENT);
        let cw = ((pw - u * 2.4 - gap) / 2.0).floor();
        for (k, (key, label)) in opts.iter().enumerate() {
            let r = Rect::new(panel.x + u * 1.2 + (k % 2) as f32 * (cw + gap), panel.y + u * 3.0 + (k / 2) as f32 * (bh + gap), cw, bh);
            if button(input, r, label, ButtonStyle::Normal, u * 0.9) {
                match *key {
                    "obj" => {
                        self.tools_open = false;
                        self.objectives_open = true;
                    }
                    "saves" => self.open_saves(),
                    "settings" => {
                        self.tools_open = false;
                        crate::ui::settings::open_panel();
                    }
                    "map" => self.show_minimap = !self.show_minimap,
                    _ => {
                        self.tools_open = false;
                        self.title_confirm = true;
                    }
                }
            }
        }
        let close = Rect::new(panel.x + (pw - cw) / 2.0, panel.y + panel.h - bh - u * 1.0, cw, bh);
        if button(input, close, "Close", ButtonStyle::Primary, u * 0.9) {
            self.tools_open = false;
        }
        if input.take().is_some_and(|p| !panel.contains(p)) {
            self.tools_open = false;
        }
    }

    /// Enemy phase on hold: Resume, or Settings (e.g. to skip enemy fight scenes).
    /// Saving and quitting wait for your own phase, where the battle is saved; leaving
    /// mid-phase would let the enemy's turn be replayed.
    fn pause_panel(&mut self, input: &mut Input) {
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.1, 0.7));
        let pw = (u * 24.0).min(w - u * 2.0);
        let body = wrap("The enemy waits. Save & Quit is in the Menu on your own turn. Tip: tap the map during the enemy phase to speed it up.", pw - u * 2.4, u * 0.75);
        let ph = u * 7.4 + body.len() as f32 * u * 1.0;
        let panel = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(panel, 0.98);
        text("Paused", panel.x + u * 1.2, panel.y + u * 1.9, u, ACCENT);
        let mut y = panel.y + u * 3.3;
        for l in body {
            text(&l, panel.x + u * 1.2, y, u * 0.75, INK);
            y += u * 1.0;
        }
        let bw = (pw - u * 3.4) / 2.0;
        let bh = (u * 2.0).floor();
        let by = panel.y + panel.h - bh - u * 1.0;
        if button(input, Rect::new(panel.x + u * 1.2, by, bw, bh), "Settings", ButtonStyle::Normal, u * 0.9) {
            crate::ui::settings::open_panel();
        }
        if button(input, Rect::new(panel.x + panel.w - u * 1.2 - bw, by, bw, bh), "Resume", ButtonStyle::Primary, u * 0.9) {
            self.paused = false;
        }
        // The tap that resumes must not also speed the enemy up.
        let _ = input.take();
    }

    /// Arena: "Give up the bout?" with Yes / No. Yes counts as a loss (the bet stays
    /// lost) and goes back to camp.
    fn give_up_panel(&mut self, input: &mut Input) -> BattleExit {
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.1, 0.7));
        let pw = (u * 24.0).min(w - u * 2.0);
        let fell = self.b.permadeath && self.b.units.iter().any(|u| u.team == Team::Player && !u.alive);
        let body = wrap(
            &format!(
                "You lose your {} G bet and go back to camp. {} any EXP earned so far.{}",
                self.arena_bet,
                if self.b.units.iter().filter(|u| u.team == Team::Player).count() > 1 { "Your fighters keep" } else { "Your fighter keeps" },
                if fell { " A fighter who has already fallen stays lost." } else { "" }
            ),
            pw - u * 2.4,
            u * 0.75,
        );
        let ph = u * 7.4 + body.len() as f32 * u * 1.0;
        let panel = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
        window(panel, 0.98);
        text("Give up the bout?", panel.x + u * 1.2, panel.y + u * 1.9, u, ACCENT);
        let mut y = panel.y + u * 3.3;
        for l in body {
            text(&l, panel.x + u * 1.2, y, u * 0.75, INK);
            y += u * 1.0;
        }
        let bw = (pw - u * 3.4) / 2.0;
        let bh = (u * 2.0).floor();
        let by = panel.y + panel.h - bh - u * 1.0;
        if button(input, Rect::new(panel.x + u * 1.2, by, bw, bh), "No", ButtonStyle::Normal, u * 0.9) {
            self.give_up_confirm = false;
        }
        if button(input, Rect::new(panel.x + panel.w - u * 1.2 - bw, by, bw, bh), "Give Up", ButtonStyle::Danger, u * 0.9) {
            self.give_up_confirm = false;
            return BattleExit::Camp;
        }
        BattleExit::Stay
    }

    fn objectives_panel(&mut self, input: &mut Input) {
        use crate::logic::campaign::GoalState;
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.1, 0.7));
        let lines = crate::logic::campaign::objectives(if self.skirmish { None } else { Some(self.chapter) }, &self.b);
        let pw = (u * 30.0).min(w - u * 2.0);
        let iw = pw - u * 2.4;
        let mut rows: Vec<(String, f32, Color)> = Vec::new();
        for l in &lines {
            let (mark, col) = match l.state {
                GoalState::Done => ("Done", GOOD),
                GoalState::Failed => ("Missed", BAD),
                GoalState::Open => ("In progress", ACCENT),
            };
            rows.push((format!("{}: {}", l.kind, l.text), u * 0.85, INK));
            for t in wrap(&format!("{} - {}", mark, l.progress), iw, u * 0.72) {
                rows.push((t, u * 0.72, col));
            }
            rows.push((String::new(), u * 0.4, INK));
        }
        let ph = u * 4.6 + rows.iter().map(|r| r.1 * 1.35).sum::<f32>();
        let panel = Rect::new((w - pw) / 2.0, ((h - ph) / 2.0).max(u * 0.4), pw, ph.min(h - u * 0.8));
        window(panel, 0.98);
        let title = if self.arena { "The Arena".to_string() } else if self.skirmish { "Skirmish".to_string() } else { format!("Chapter {}: {}", self.chapter + 1, self.title) };
        text(&title, panel.x + u * 1.2, panel.y + u * 1.9, u, ACCENT);
        let mut y = panel.y + u * 3.4;
        for (t, size, c) in rows {
            if !t.is_empty() {
                text(&t, panel.x + u * 1.2, y, size, c);
            }
            y += size * 1.35;
        }
        text_centered("Tap anywhere to close", panel.x + panel.w / 2.0, panel.y + panel.h - u * 0.8, u * 0.62, DIM);
        if input.take().is_some() {
            self.objectives_open = false;
        }
    }

    fn open_saves(&mut self) {
        self.tools_open = false;
        self.saves = Some(super::saves::SaveMenu::new(super::saves::SaveMode::Save, true, false));
    }

    /// Result of a Save requested from the Save / Load screen.
    pub fn save_done(&mut self, n: usize, ok: bool) {
        if let Some(m) = self.saves.as_mut() {
            m.report(n, ok);
        }
    }

    /// Nothing is playing out (no effects, numbers, enemy turn or result screen): the
    /// main loop may then draw less often to save battery.
    pub fn calm(&self) -> bool {
        self.fx.is_empty() && self.floats.is_empty() && !matches!(self.mode, Mode::EnemyPhase { .. } | Mode::Over { .. })
    }

    /// True once per new player phase: time to save the battle.
    pub fn take_checkpoint(&mut self) -> bool {
        let c = self.checkpoint && self.fx.is_empty() && matches!(self.mode, Mode::Idle) && self.b.outcome() == Outcome::Ongoing;
        if c {
            self.checkpoint = false;
        }
        c
    }

    pub fn battle(&self) -> &Battle {
        &self.b
    }

    pub fn chapter(&self) -> usize {
        self.chapter
    }

    pub fn is_skirmish(&self) -> bool {
        self.skirmish
    }

    /// Marks this battle as an arena bout: its own title card and result screen.
    pub fn into_arena(mut self, bet: i32) -> Self {
        self.arena = true;
        self.arena_bet = bet;
        self.title = "The Arena".into();
        for fx in self.fx.iter_mut() {
            if let Fx::Card { top, title, sub } = fx {
                *top = "ARENA".into();
                *title = "The Arena".into();
                *sub = if self.b.units.iter().filter(|u| u.team == Team::Enemy).count() > 1 { "Defeat both gladiators".into() } else { "Defeat the gladiator".into() };
            }
        }
        self
    }

    fn update_music(&self) {
        let t = match (&self.mode, self.b.phase) {
            (Mode::Over { victory: true }, _) => audio::Track::Victory,
            (Mode::Over { victory: false }, _) => audio::Track::Story,
            _ if self.boss_music => audio::Track::Boss,
            (_, Phase::Player) => match self.b.biome {
                crate::logic::terrain::Biome::Desert => audio::Track::Sands,
                crate::logic::terrain::Biome::Snow => audio::Track::Frost,
                crate::logic::terrain::Biome::Ash => audio::Track::Cinders,
                _ => audio::Track::Player,
            },
            (_, Phase::Enemy) => audio::Track::Enemy,
        };
        audio::music(t);
    }

    /// Grows the visual arrays when units are added (reinforcements). New units start invisible.
    fn sync_vis(&mut self) {
        while self.vis_pos.len() < self.b.units.len() {
            let u = &self.b.units[self.vis_pos.len()];
            self.vis_pos.push(pv(u.pos));
            self.vis_hp.push(u.hp);
            self.pre_level.push(None);
            self.vis_alpha.push(0.0);
            self.vis_team.push(u.team);
        }
    }

    pub fn frame(&mut self) -> BattleExit {
        let raw_dt = super::clock::dt().min(0.05);
        self.time += raw_dt;
        self.sync_vis();
        // A unit finished acting: its "before" copy becomes the Undo point. (Cancelled
        // selections are dropped.)
        if self.fx.is_empty() && matches!(self.mode, Mode::Idle) {
            if let Some((id, snap)) = self.pending_snap.take() {
                if self.b.phase == Phase::Player && self.b.units.get(id).is_some_and(|u| u.done || !u.alive) {
                    self.undo_snap = Some(snap);
                }
            }
        }
        self.update_music();
        let mut input = Input::poll();
        let touched = input.touched();
        let mut lay = Layout::compute(self.b.map.width, self.b.map.height, self.zoom, self.cam);

        // Camera: drag to pan, otherwise glide towards the follow target.
        if let Some((start, delta)) = input.drag {
            if lay.view().contains(start) {
                self.cam = lay.cam - delta / lay.tile;
                self.cam_target = None;
            }
        } else if let Some(t) = self.cam_target {
            let d = t - self.cam;
            self.cam += d * (raw_dt * 9.0).min(1.0);
            if d.length() < 0.02 {
                self.cam = t;
                self.cam_target = None;
            }
        }
        lay = Layout::compute(self.b.map.width, self.b.map.height, self.zoom, self.cam);
        self.cam = lay.cam;
        self.lay = Some(lay);

        let speed = if super::settings::get().fast { 1.8 } else { 1.0 };
        // Paused (enemy phase only): time stands still for the fight, not for the music.
        if self.paused && self.b.phase != Phase::Enemy {
            self.paused = false;
        }
        let dt = if self.paused {
            0.0
        } else if self.fast && self.b.phase == Phase::Enemy {
            raw_dt * 3.0
        } else {
            raw_dt * speed
        };
        if !self.paused {
            self.update_fx(dt, &mut input);
        }
        self.follow_fx(&lay);
        for f in &mut self.floats {
            f.t += dt;
        }
        self.floats.retain(|f| f.t < 1.0);
        if self.fx.is_empty() && !self.paused {
            self.advance_flow();
        }
        if self.show_danger && self.danger.is_none() && self.fx.is_empty() {
            self.danger = Some(self.compute_danger());
        }

        self.draw_map(&lay);
        if let Some(menu) = self.saves.as_mut() {
            use super::saves::SaveResult;
            match menu.draw(&mut input, None) {
                SaveResult::Close | SaveResult::Quit => self.saves = None,
                SaveResult::SaveTo(n) => return BattleExit::SaveTo(n),
                SaveResult::Load(c) => return BattleExit::Load(c),
                SaveResult::Stay => {}
            }
            return BattleExit::Stay;
        }
        if self.objectives_open {
            self.objectives_panel(&mut input);
            return BattleExit::Stay;
        }
        if self.give_up_confirm {
            return self.give_up_panel(&mut input);
        }
        if self.title_confirm {
            return self.title_confirm_panel(&mut input);
        }
        if self.paused {
            self.pause_panel(&mut input);
            return BattleExit::Stay;
        }
        if self.tools_open {
            self.menu_panel(&lay, &mut input);
            return BattleExit::Stay;
        }
        let mut exit = BattleExit::Stay;
        if let Mode::Status { unit, back } = self.mode {
            self.status_screen(unit, back, &mut input);
            return exit;
        }
        if matches!(self.mode, Mode::Idle | Mode::EnemyPhase { .. } | Mode::Over { .. } | Mode::Selected { .. }) {
            self.menu_kind = 0;
            self.hud(&lay, &mut input);
        } else if matches!(self.mode, Mode::Menu { .. }) && !self.fx.is_empty() {
            // The unit is still walking: show the menu once it arrives.
            self.menu_kind = 0;
        } else {
            if let Mode::Menu { unit, .. } = self.mode {
                let p = self.b.units[unit].pos;
                let _ = self.hud_bottom(&lay, p);
            }
            let kind = match self.mode {
                Mode::Menu { .. } => 1,
                Mode::Items { .. } => 2,
                Mode::Target { .. } => 3,
                Mode::Trade { .. } => 4,
                _ => 5,
            };
            if kind != self.menu_kind {
                self.menu_kind = kind;
                self.menu_t = 0.0;
            }
            self.menu_t += raw_dt;
            let mut pl = lay;
            pl.panel = self.float_rect(&lay);
            // Slide in from the nearer screen edge, with a quick ease-out.
            let e = 1.0 - (1.0 - (self.menu_t / 0.16).min(1.0)).powi(3);
            let from_left = pl.panel.center().x < screen_width() / 2.0;
            pl.panel.x += (1.0 - e) * lay.u * 3.0 * if from_left { -1.0 } else { 1.0 };
            exit = self.panel(&pl, &mut input);
        }
        if self.b.phase == Phase::Enemy && !matches!(self.mode, Mode::Over { .. }) && input.take().is_some() {
            self.fast = true;
        }
        // Once the battle is over the result panel owns all taps; letting the map
        // consume them made "Continue" unresponsive wherever it overlapped the map.
        // Hold a unit for half a second to open its Status screen.
        if let Some(p) = input.long {
            if self.fx.is_empty() && matches!(self.mode, Mode::Idle | Mode::Selected { .. }) {
                if let Some(id) = lay.tile_at(p).and_then(|(x, y)| self.b.unit_at(Pos::new(x, y))) {
                    if self.b.unit_visible(id) {
                        self.inspect = None;
                        self.mode = Mode::Status { unit: id, back: None };
                    }
                }
            }
        }
        if self.fx.is_empty() && !matches!(self.mode, Mode::Over { .. }) {
            self.handle_map_tap(&lay, &mut input);
        }
        self.draw_overlays(&lay);
        self.tutorial_hint(&lay, touched);
        if let Mode::Over { victory } = self.mode {
            if self.fx.is_empty() {
                exit = self.over_screen(&lay, &mut input, victory);
            }
        }
        exit
    }

    // ---------------------------------------------------------------- camera

    fn look_at(&mut self, p: Vec2) {
        if let Some(l) = self.lay {
            if !l.shows(p, 2.0) {
                self.cam_target = Some(l.centred_on(p));
            }
        }
    }

    /// Keep the action on screen: moving units, fights, spawns.
    fn follow_fx(&mut self, lay: &Layout) {
        if !lay.scrollable() {
            return;
        }
        let target = match self.fx.front() {
            Some(Fx::Move { unit, path }) if self.fx_started || self.fx_t == 0.0 => {
                let _ = unit;
                path.last().map(|p| pv(*p))
            }
            Some(Fx::CombatBegin { d, .. }) => Some(self.vis_pos[*d]),
            Some(Fx::Spawn { unit }) => Some(pv(self.b.units[*unit].pos)),
            _ => None,
        };
        let hidden = self.b.visible().is_some_and(|v| target.is_some_and(|p| !v.contains(&Pos::new(p.x as i32, p.y as i32))));
        if let Some(p) = target.filter(|_| !hidden) {
            if self.cam_target.is_none() && !lay.shows(p, 1.5) {
                self.cam_target = Some(lay.centred_on(p));
            }
        }
    }

    /// Zoom - / + buttons spanning `width`, right-aligned at (`right`, `y`).
    fn zoom_buttons(&mut self, lay: &Layout, input: &mut Input, right: f32, y: f32, width: f32) {
        let u = lay.u;
        let s = (u * 1.9).floor();
        let half = ((width - u * 0.35) / 2.0).floor();
        let plus = Rect::new(right - half, y, half, s);
        let minus = Rect::new(right - width, y, half, s);
        let zs = if self.zoom > 0 { ButtonStyle::Normal } else { ButtonStyle::Disabled };
        let zp = if self.zoom + 1 < ZOOM_LEVELS { ButtonStyle::Normal } else { ButtonStyle::Disabled };
        let centre = self.cam + lay.view_tiles() / 2.0;
        let mut changed = false;
        if button(input, minus, "-", zs, u) {
            self.zoom -= 1;
            changed = true;
        }
        if button(input, plus, "+", zp, u) {
            self.zoom += 1;
            changed = true;
        }
        if changed {
            let l = Layout::compute(self.b.map.width, self.b.map.height, self.zoom, Vec2::ZERO);
            self.cam = l.inside(centre - l.view_tiles() / 2.0);
            self.cam_target = None;
        }
    }

    // ------------------------------------------------------------------ flow

    /// Duration of the front effect; battle scenes play combat more slowly.
    fn fx_duration(&self) -> Option<f32> {
        let fx = self.fx.front()?;
        if self.scene.is_some() {
            let k = if self.scene_skip { 0.15 } else { 1.0 };
            match fx {
                Fx::CombatBegin { .. } => return Some(0.6 * k),
                Fx::Strike { .. } => return Some(SCENE_STRIKE * k),
                Fx::CombatEnd => return Some(0.7 * k),
                _ => {}
            }
        }
        fx.duration()
    }

    fn update_fx(&mut self, dt: f32, input: &mut Input) {
        if self.fx.is_empty() {
            return;
        }
        if !self.fx_started {
            self.fx_started = true;
            self.fx_t = 0.0;
            self.impact_done = false;
            self.fx_start();
        }
        // Tap to skip the close-up - but not with the tap that confirmed the attack (it
        // arrives in the scene's first moments): that skipped every player fight and piled
        // the hit, miss and death sounds on top of each other.
        if self.scene.is_some() && self.time - self.scene_started > 0.35 && input.take().is_some() {
            self.scene_skip = true;
        }
        self.fx_t += dt;
        let impact = if self.scene_skip { SCENE_IMPACT * 0.15 } else { SCENE_IMPACT };
        if let Some(&Fx::Strike { target, hp_after, hit, crit, .. }) = self.fx.front() {
            if self.scene.is_some() && !self.impact_done && self.fx_t >= impact {
                self.vis_hp[target] = hp_after;
                self.impact_done = true;
                audio::sfx(if !hit { audio::Sfx::Miss } else if crit { audio::Sfx::Crit } else { audio::Sfx::Hit });
                if hit {
                    super::haptics::buzz(if crit { 90 } else { 25 });
                }
            }
        }
        let done = match self.fx_duration() {
            Some(d) => self.fx_t >= d,
            None => self.fx_t > 0.3 && input.take().is_some(),
        };
        if done {
            let fx = self.fx.pop_front().unwrap();
            self.fx_end(fx);
            self.fx_started = false;
        }
    }

    fn fx_start(&mut self) {
        let Some(fx) = self.fx.front() else { return };
        match *fx {
            Fx::Strike { target, hp_after, .. } if self.scene.is_some() => {
                let _ = (target, hp_after);
            }
            Fx::Strike { target, hit, crit, damage, hp_after, .. } => {
                audio::sfx(if !hit { audio::Sfx::Miss } else if crit { audio::Sfx::Crit } else { audio::Sfx::Hit });
                if hit {
                    super::haptics::buzz(if crit { 90 } else { 25 });
                }
                let (text, color) = if !hit {
                    ("MISS".to_string(), DIM)
                } else if crit {
                    (format!("CRIT {}", damage), ACCENT)
                } else if damage == 0 {
                    ("No damage".to_string(), DIM)
                } else {
                    (format!("-{}", damage), INK)
                };
                self.floats.push(Float { text, pos: self.vis_pos[target], t: 0.0, color });
                self.vis_hp[target] = hp_after;
            }
            Fx::Heal { target, amount, hp_after } => {
                audio::sfx(audio::Sfx::Heal);
                self.floats.push(Float { text: format!("+{}", amount), pos: self.vis_pos[target], t: 0.0, color: GOOD });
                self.vis_hp[target] = hp_after;
            }
            Fx::Die { .. } => audio::sfx(audio::Sfx::Death),
            Fx::LevelUp { unit, .. } => {
                // The popup is up: level and max HP may now show their new values.
                if let Some(slot) = self.pre_level.get_mut(unit) {
                    *slot = None;
                }
                self.vis_hp[unit] = self.b.units[unit].hp;
                audio::sfx(audio::Sfx::LevelUp);
                super::haptics::buzz(45);
            }
            Fx::Promote { .. } => {
                audio::sfx(audio::Sfx::LevelUp);
                super::haptics::buzz(45);
            }
            Fx::CombatBegin { a, d, ref f, ref w } => {
                self.combat_pair = Some((a, d));
                let skip = super::settings::get().skip_enemy_scenes && self.b.phase == Phase::Enemy;
                if self.scenes && !skip {
                    let terrain = self.b.map.at(self.b.units[d].pos);
                    self.scene = Some(Scene { a, d, f: (**f).clone(), w: (**w).clone(), terrain });
                    self.scene_started = self.time;
                }
            }
            _ => {}
        }
    }

    fn fx_end(&mut self, fx: Fx) {
        match fx {
            Fx::Move { unit, path } => {
                if let Some(p) = path.last() {
                    self.vis_pos[unit] = pv(*p);
                }
            }
            Fx::Die { unit } => self.vis_alpha[unit] = 0.0,
            Fx::Spawn { unit } => {
                self.vis_alpha[unit] = 1.0;
                self.vis_hp[unit] = self.b.units[unit].hp;
            }
            Fx::CamBack(cam) => self.cam_target = Some(cam),
            Fx::CombatEnd => {
                self.combat_pair = None;
                self.scene = None;
                self.scene_skip = false;
            }
            Fx::Strike { target, hp_after, .. } => self.vis_hp[target] = hp_after,
            Fx::Recruit { unit } => self.vis_team[unit] = Team::Player,
            Fx::Promote { unit, .. } => self.vis_hp[unit] = self.b.units[unit].hp,
            _ => {}
        }
    }

    fn advance_flow(&mut self) {
        #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
        if crate::debug_script::WIN.swap(false, std::sync::atomic::Ordering::Relaxed) {
            for u in self.b.units.iter_mut().filter(|u| u.team == Team::Enemy) {
                u.hp = 0;
                u.alive = false;
            }
            self.b.reinforcements.clear();
        }
        #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
        if crate::debug_script::LOSE.swap(false, std::sync::atomic::Ordering::Relaxed) {
            for u in self.b.units.iter_mut().filter(|u| u.team == Team::Player) {
                u.hp = 0;
                u.alive = false;
            }
        }
        let mode = std::mem::replace(&mut self.mode, Mode::Idle);
        if let Mode::Over { .. } = mode {
            self.mode = mode;
            return;
        }
        self.mode = match self.b.outcome() {
            Outcome::Victory => {
                self.fx.push_back(Fx::Banner { text: "Victory!".into(), color: ACCENT });
                Mode::Over { victory: true }
            }
            Outcome::Defeat => {
                self.fx.push_back(Fx::Banner { text: "Defeat...".into(), color: BAD });
                Mode::Over { victory: false }
            }
            Outcome::Ongoing => match mode {
                Mode::Idle if self.b.phase == Phase::Player && !self.b.player_has_actions() && (super::settings::get().auto_end || self.end_requested) => self.start_enemy_phase(),
                Mode::EnemyPhase { queue } => self.enemy_step(queue),
                other => other,
            },
        };
    }

    fn push_phase_start(&mut self, start: PhaseStart) {
        self.sync_vis();
        if !start.spawned.is_empty() {
            // Show where they arrive, hold a moment, then return to the previous view.
            let back = self.cam;
            self.fx.push_back(Fx::Notice { text: "Enemy reinforcements!".into(), color: BAD });
            for id in start.spawned {
                self.fx.push_back(Fx::Spawn { unit: id });
            }
            self.fx.push_back(Fx::Pause(0.6));
            self.fx.push_back(Fx::CamBack(back));
        }
        for h in start.heals {
            self.fx.push_back(Fx::Heal { target: h.unit, amount: h.amount, hp_after: h.hp_after });
        }
    }

    /// Takes back the last finished action: the battle (dice included, so the same
    /// attack gives the same result) goes back to just before it.
    fn undo(&mut self) {
        let Some(snap) = self.undo_snap.take() else { return };
        let used = self.b.undos_used + 1;
        self.b = snap;
        self.b.undos_used = used;
        let n = self.b.units.len();
        self.vis_pos.truncate(n);
        self.vis_hp.truncate(n);
        self.pre_level.truncate(n);
        self.vis_alpha.truncate(n);
        self.vis_team.truncate(n);
        self.sync_vis();
        for (i, un) in self.b.units.iter().enumerate() {
            self.vis_pos[i] = pv(un.pos);
            self.vis_hp[i] = un.hp;
            self.pre_level[i] = None;
            self.vis_alpha[i] = if un.alive && !un.carried { 1.0 } else { 0.0 };
            self.vis_team[i] = un.team;
        }
        self.pending_snap = None;
        self.move_pick = None;
        self.floats.clear();
        self.combat_pair = None;
        self.inspect = None;
        self.inspect_range = None;
        self.danger = None;
        self.end_requested = false;
        self.mode = Mode::Idle;
        self.fx.push_back(Fx::Notice { text: "Action undone".into(), color: ACCENT });
    }

    fn start_enemy_phase(&mut self) -> Mode {
        self.end_requested = false;
        // Undo only reaches back within your own phase.
        self.undo_snap = None;
        self.pending_snap = None;
        let start = self.b.begin_phase(Phase::Enemy);
        self.inspect = None;
        self.inspect_range = None;
        let allies: VecDeque<usize> = self.b.living(Team::Ally).collect();
        if !allies.is_empty() {
            self.fx.push_back(Fx::Banner { text: "Ally Phase".into(), color: ALLY_GREEN });
        }
        self.push_phase_start(start);
        self.danger = None;
        let mut queue = allies;
        queue.push_back(usize::MAX); // marker: the enemy's turn starts here
        queue.extend(self.b.living(Team::Enemy));
        Mode::EnemyPhase { queue }
    }

    fn enemy_step(&mut self, mut queue: VecDeque<usize>) -> Mode {
        while let Some(id) = queue.pop_front() {
            if id == usize::MAX {
                self.fx.push_back(Fx::Banner { text: "Enemy Phase".into(), color: BAD });
                return Mode::EnemyPhase { queue };
            }
            if !self.b.units[id].alive || self.b.units[id].team == Team::Player {
                continue;
            }
            match ai::decide(&self.b, id) {
                AiAction::Attack { dest, target } => {
                    self.move_with_fx(id, dest);
                    let r = self.b.attack(id, target);
                    self.push_combat(&r);
                }
                AiAction::Move { dest } => self.move_with_fx(id, dest),
                AiAction::Heal { item } => {
                    let name = self.b.units[id].items.get(item).map(|it| it.name()).unwrap_or_default();
                    if let crate::logic::battle::ItemUse::Healed { amount, hp_after } = self.b.use_item(id, item) {
                        self.look_at(pv(self.b.units[id].pos));
                        self.fx.push_back(Fx::Notice { text: format!("{} drinks a {}.", self.b.units[id].name, name), color: BAD });
                        self.fx.push_back(Fx::Heal { target: id, amount, hp_after });
                    }
                }
                AiAction::Wait => {
                    self.b.finish_action(id);
                    continue;
                }
            }
            self.b.finish_action(id);
            self.fx.push_back(Fx::Pause(0.15));
            self.danger = None;
            return Mode::EnemyPhase { queue };
        }
        let start = self.b.begin_phase(Phase::Player);
        self.checkpoint = true;
        self.fast = false;
        if let Some(lord) = self.b.units.iter().find(|u| u.is_lord && u.alive) {
            let p = pv(lord.pos);
            self.look_at(p);
        }
        if self.b.outcome() == Outcome::Ongoing {
            self.fx.push_back(Fx::Banner { text: format!("Player Phase - Turn {}", self.b.turn), color: ALLY });
        }
        self.push_phase_start(start);
        if self.b.outcome() == Outcome::Ongoing {
            self.phase_warnings();
        }
        self.danger = None;
        Mode::Idle
    }

    /// Early warnings at the start of the player's turn: reinforcements due this
    /// round, and side quests about to slip away.
    fn phase_warnings(&mut self) {
        let turn = self.b.turn;
        if self.b.reinforcements.iter().any(|(t, _)| *t <= turn) {
            self.fx.push_back(Fx::Notice { text: "Reinforcements arrive this enemy phase!".into(), color: BAD });
        }
        if self.skirmish {
            return;
        }
        match crate::logic::campaign::side_quest(self.chapter).map(|q| q.0) {
            Some(crate::logic::campaign::SideQuest::Turns(t)) if turn == t => {
                self.fx.push_back(Fx::Notice { text: "Side quest: last turn to win!".into(), color: ACCENT });
            }
            Some(crate::logic::campaign::SideQuest::Turns(t)) if turn + 1 == t => {
                self.fx.push_back(Fx::Notice { text: "Side quest: 2 turns left to win".into(), color: ACCENT });
            }
            Some(crate::logic::campaign::SideQuest::Villages) => {
                let threatened = self.b.villages.iter().enumerate().find(|(i, v)| {
                    !v.visited && !self.warned_villages.contains(i) && self.b.living(Team::Enemy).any(|e| self.b.units[e].pos.manhattan(v.pos) <= 3)
                });
                if let Some((i, _)) = threatened {
                    self.warned_villages.push(i);
                    self.fx.push_back(Fx::Notice { text: "Side quest: enemies are near a village you haven't visited!".into(), color: ACCENT });
                }
            }
            _ => {}
        }
    }

    fn move_with_fx(&mut self, id: usize, dest: Pos) {
        let start = self.b.units[id].pos;
        let path = self.b.reach(id).path_to(dest).unwrap_or_else(|| vec![start, dest]);
        self.b.move_unit(id, dest);
        self.fx.push_back(Fx::Move { unit: id, path });
    }

    fn push_xp(&mut self, x: &XpEvent) {
        self.fx.push_back(Fx::Xp { unit: x.unit, from: x.before, gained: x.gained });
        if let Some(lv) = &x.level_up {
            if let Some(slot) = self.pre_level.get_mut(x.unit) {
                if slot.is_none() {
                    *slot = Some((lv.new_level - 1, lv.after.hp - lv.gains.hp));
                }
            }
            self.fx.push_back(Fx::LevelUp { unit: x.unit, lv: lv.clone() });
        }
    }

    /// A weapon or staff ran out: say so, and what the unit holds now - the next usable
    /// weapon in its items is equipped automatically; with none left it can't attack.
    /// Turns the fight close-ups on or off (from the Settings panel).
    pub fn set_scenes(&mut self, on: bool) {
        self.scenes = on;
    }

    /// The weapon `unit` fights with in the current close-up (the one it started the
    /// fight with, even if it broke), else its equipped weapon.
    fn fight_weapon(&self, unit: usize) -> Option<Weapon> {
        match &self.scene {
            Some(sc) if sc.a == unit => sc.w.0.clone(),
            Some(sc) if sc.d == unit => sc.w.1.clone(),
            _ => self.b.units[unit].weapon(),
        }
    }

    fn push_broken(&mut self, unit: usize, item: &str, staff: bool) {
        let un = &self.b.units[unit];
        let name = un.name.clone();
        let next = if staff {
            match un.staff_index() {
                Some(i) => format!(" Now using {}.", un.items[i].id.name()),
                None => " No staff left.".to_string(),
            }
        } else {
            match un.weapon_index() {
                Some(i) => format!(" Now using {}.", un.items[i].id.name()),
                None => format!(" {} has no weapon left and can't attack.", name),
            }
        };
        audio::sfx(audio::Sfx::Miss);
        self.fx.push_back(Fx::Notice { text: format!("{}'s {} broke!{}", name, item, next), color: BAD });
    }

    fn push_combat(&mut self, r: &CombatReport) {
        self.fx.push_back(Fx::CombatBegin { a: r.attacker, d: r.defender, f: Box::new(r.forecast.clone()), w: Box::new(r.weapons.clone()) });
        for s in &r.outcome.strikes {
            let (by, target) = match s.by {
                Side::Attacker => (r.attacker, r.defender),
                Side::Defender => (r.defender, r.attacker),
            };
            self.fx.push_back(Fx::Strike { by, target, hit: s.hit, crit: s.crit, damage: s.damage, hp_after: s.target_hp });
        }
        self.fx.push_back(Fx::CombatEnd);
        for &d in &r.deaths {
            let un = &self.b.units[d];
            // In the arena the loser yields, unless permadeath is on: then a fighter of
            // yours who falls dies, as in battle (gladiators still yield).
            let line = if self.arena && self.b.permadeath && un.team == Team::Player {
                crate::logic::campaign::last_words(&un.name, un.team, false, true)
            } else if self.arena {
                Some(if un.team == Team::Player { if un.is_lord { "Enough... I yield. You win this bout." } else { "I yield! It's up to you now." } } else { "I yield! The crowd is yours." })
            } else {
                crate::logic::campaign::last_words(&un.name, un.team, un.is_boss, self.b.permadeath)
            };
            if let Some(line) = line {
                self.fx.push_back(Fx::Say { speaker: un.name.clone(), text: line.to_string() });
            }
            self.fx.push_back(Fx::Die { unit: d });
        }
        for (u, item) in r.broken.clone() {
            if self.b.units[u].team == Team::Player {
                self.push_broken(u, item, false);
            }
        }
        for (boss, item) in std::mem::take(&mut self.b.boss_drops) {
            self.fx.push_back(Fx::Notice { text: format!("{} left behind {} {}: it goes to the convoy.", boss, a_or_an(item.name()), item.name()), color: GOOD });
        }
        if let Some(x) = &r.xp {
            self.push_xp(x);
        }
        self.danger = None;
    }

    /// Range: On / Off, remembered for the next battles.
    fn toggle_range(&mut self) {
        self.show_danger = !self.show_danger;
        super::settings::set(super::settings::Settings { enemy_range: self.show_danger, ..super::settings::get() });
    }

    fn compute_danger(&self) -> HashSet<Pos> {
        let mut set = HashSet::new();
        for id in self.b.living(Team::Enemy).filter(|i| self.b.unit_visible(*i)) {
            let reach = self.b.reach(id);
            set.extend(self.b.threat_tiles(id, &reach));
        }
        set
    }

    // ----------------------------------------------------------------- input

    fn select(&mut self, id: usize) -> Mode {
        let reach = self.b.reach(id);
        let dests = reach.stoppable.iter().copied().collect();
        let threat = self.b.threat_tiles(id, &reach);
        self.inspect = Some(self.b.units[id].pos);
        self.inspect_range = None;
        self.move_pick = None;
        if self.b.phase == Phase::Player && !self.arena && self.b.undos_used < crate::logic::battle::UNDOS_PER_BATTLE {
            self.pending_snap = Some((id, self.b.clone()));
        }
        Mode::Selected { unit: id, reach, dests, threat }
    }

    fn tap_idle(&mut self, p: Pos) -> Mode {
        self.inspect = Some(p);
        self.inspect_range = None;
        if let Some(id) = self.b.unit_at(p).filter(|i| self.b.unit_visible(*i)) {
            let u = &self.b.units[id];
            if u.team == Team::Player && !u.done {
                return self.select(id);
            }
            if u.team == Team::Enemy {
                let reach = self.b.reach(id);
                let threat = self.b.threat_tiles(id, &reach);
                self.inspect_range = Some((reach.stoppable.into_iter().collect(), threat));
            }
        }
        Mode::Idle
    }

    fn choose_target(&mut self, unit: usize, t: usize, kind: TargetKind) {
        if kind == TargetKind::Attack {
            let d = self.b.units[unit].pos.manhattan(self.b.units[t].pos);
            self.b.units[unit].equip_for_range(d);
        }
    }

    fn handle_map_tap(&mut self, lay: &Layout, input: &mut Input) {
        if self.b.phase != Phase::Player {
            return;
        }
        let Some(tap) = input.take() else { return };
        self.tools_open = false;
        let Some((x, y)) = lay.tile_at(tap) else { return };
        let p = Pos::new(x, y);
        let mode = std::mem::replace(&mut self.mode, Mode::Idle);
        self.mode = match mode {
            Mode::Idle => self.tap_idle(p),
            Mode::Selected { unit, reach, dests, threat } => {
                if dests.contains(&p) && super::settings::get().confirm_move && self.move_pick != Some(p) {
                    // Confirm Move: the first tap only marks the tile.
                    self.move_pick = Some(p);
                    Mode::Selected { unit, reach, dests, threat }
                } else if dests.contains(&p) {
                    self.move_pick = None;
                    let from = self.b.units[unit].pos;
                    let path = reach.path_to(p).unwrap_or_else(|| vec![from, p]);
                    self.b.move_unit(unit, p);
                    self.fx.push_back(Fx::Move { unit, path });
                    self.inspect = Some(p);
                    Mode::Menu { unit, from }
                } else if self.b.unit_at(p).is_some() || !threat.contains(&p) {
                    self.tap_idle(p)
                } else {
                    Mode::Selected { unit, reach, dests, threat }
                }
            }
            Mode::Drop { unit, from, tiles } => {
                if tiles.contains(&p) {
                    if let Some(t) = self.b.drop_carried(unit, p) {
                        self.vis_pos[t] = pv(p);
                        self.vis_alpha[t] = 1.0;
                        self.b.finish_action(unit);
                        self.inspect = None;
                        self.danger = None;
                    }
                    Mode::Idle
                } else {
                    Mode::Drop { unit, from, tiles }
                }
            }
            Mode::Target { unit, from, targets, kind, chosen } => match self.b.unit_at(p).filter(|t| targets.contains(t)) {
                Some(t) if chosen == Some(t) => self.execute(unit, t, kind),
                Some(t) => {
                    self.choose_target(unit, t, kind);
                    Mode::Target { unit, from, targets, kind, chosen: Some(t) }
                }
                None => Mode::Target { unit, from, targets, kind, chosen },
            },
            other => other,
        };
    }

    fn execute(&mut self, unit: usize, target: usize, kind: TargetKind) -> Mode {
        if kind == TargetKind::Trade {
            let from = self.trade_origin.take().unwrap_or(self.b.units[unit].pos);
            return Mode::Trade { unit, from, partner: target };
        }
        match kind {
            TargetKind::Heal => {
                let r = self.b.heal(unit, target);
                self.fx.push_back(Fx::Heal { target: r.target, amount: r.amount, hp_after: r.hp_after });
                if let Some(name) = r.broken {
                    self.push_broken(unit, name, true);
                }
                if let Some(x) = &r.xp {
                    self.push_xp(x);
                }
            }
            TargetKind::Attack => {
                let r = self.b.attack(unit, target);
                self.push_combat(&r);
            }
            TargetKind::Steal => {
                let bag_full = self.b.units[unit].items.len() >= crate::logic::items::MAX_ITEMS;
                let foe = self.b.units[target].name.clone();
                if let Some(idx) = self.steal_item(unit, target) {
                    match self.b.steal(unit, target, idx) {
                        Ok(item) => {
                            audio::sfx(audio::Sfx::Steal);
                            let to = if bag_full { " (bag full: sent to the convoy)" } else { "" };
                            self.fx.push_back(Fx::Notice { text: format!("Stole {} {} from {}!{}", a_or_an(item.name()), item.name(), foe, to), color: GOOD });
                            // Took its last weapon: say so (it will flee from now on).
                            let t = &self.b.units[target];
                            if t.weapon().is_none() && t.class.info().kinds.iter().any(|k| *k != WeaponKind::Staff) {
                                self.fx.push_back(Fx::Notice { text: format!("{} is unarmed!", foe), color: GOOD });
                            }
                        }
                        Err(()) => {
                            audio::sfx(audio::Sfx::Miss);
                            self.fx.push_back(Fx::Notice { text: format!("{} noticed! Steal failed.", foe), color: BAD });
                        }
                    }
                }
                self.steal_pick = (usize::MAX, 0);
            }
            TargetKind::Talk => {
                let name = self.b.units[target].name.clone();
                let lines = self.talks.iter().find(|(n, _)| *n == name).map(|(_, l)| l.clone()).unwrap_or_default();
                for line in lines {
                    self.fx.push_back(Fx::Say { speaker: line.speaker.to_string(), text: line.text.to_string() });
                }
                self.b.recruit(target);
                self.fx.push_back(Fx::Recruit { unit: target });
                self.fx.push_back(Fx::Notice { text: format!("{} joined the army!", name), color: GOOD });
            }
            TargetKind::Trade => unreachable!(),
            TargetKind::Rescue => {
                if self.b.rescue(unit, target) {
                    self.vis_alpha[target] = 0.0;
                    self.fx.push_back(Fx::Notice { text: format!("{} carries {} to safety.", self.b.units[unit].name, self.b.units[target].name), color: ALLY });
                }
            }
        }
        self.b.finish_action(unit);
        self.inspect = None;
        self.danger = None;
        Mode::Idle
    }

    fn reward_text(&self, r: Reward) -> String {
        match r {
            Reward::Gold(g) => format!("The villagers give you {} gold.", g),
            Reward::Item(i) => format!("The villagers give you a {}: {}.", i.name(), i.description()),
            Reward::Repair => "The village smith restores your weapons.".to_string(),
        }
    }

    // ----------------------------------------------------------------- panel

    /// The action menu for `unit`, in display order (top to bottom).
    fn menu_acts(&self, unit: usize) -> Vec<Act> {
        let pos = self.b.units[unit].pos;
        let b = &self.b;
        let mut v = Vec::new();
        let mut add = |c: bool, a: Act| {
            if c {
                v.push(a);
            }
        };
        add(!b.targets_from(unit, pos).is_empty(), Act::Attack);
        add(b.can_transform(unit), Act::Transform);
        add(!b.heal_targets_from(unit, pos).is_empty(), Act::Heal);
        add(!b.talk_targets_from(unit, pos).is_empty(), Act::Talk);
        add(!b.steal_targets_from(unit, pos).is_empty(), Act::Steal);
        add(!b.rescue_targets_from(unit, pos).is_empty(), Act::Rescue);
        add(!b.drop_tiles_from(unit, pos).is_empty(), Act::Drop);
        add(b.can_seize(unit), Act::Seize);
        add(!b.door_targets_from(unit, pos).is_empty(), Act::Unlock);
        add(b.can_open_chest(unit), Act::Open);
        add(b.can_visit(unit), Act::Visit);
        add(!b.units[unit].items.is_empty(), Act::Items);
        add(!b.trade_targets_from(unit, pos).is_empty(), Act::Trade);
        v.extend([Act::Status, Act::Wait, Act::Cancel]);
        v
    }

    /// Runs the chosen action-menu command.
    fn do_act(&mut self, act: Act, unit: usize, from: Pos) -> Mode {
        let pos = self.b.units[unit].pos;
        match act {
            Act::Cancel => {
                self.b.move_unit(unit, from);
                self.vis_pos[unit] = pv(from);
                self.select(unit)
            }
            Act::Wait => {
                self.b.finish_action(unit);
                self.inspect = None;
                self.danger = None;
                Mode::Idle
            }
            Act::Status => Mode::Status { unit, back: Some((unit, from)) },
            Act::Attack => {
                let targets = self.b.targets_from(unit, pos);
                let first = targets[0];
                self.choose_target(unit, first, TargetKind::Attack);
                Mode::Target { unit, from, chosen: Some(first), targets, kind: TargetKind::Attack }
            }
            Act::Heal => {
                let t = self.b.heal_targets_from(unit, pos);
                Mode::Target { unit, from, chosen: t.first().copied(), targets: t, kind: TargetKind::Heal }
            }
            Act::Talk => {
                let t = self.b.talk_targets_from(unit, pos);
                Mode::Target { unit, from, chosen: t.first().copied(), targets: t, kind: TargetKind::Talk }
            }
            Act::Steal => {
                let t = self.b.steal_targets_from(unit, pos);
                Mode::Target { unit, from, chosen: t.first().copied(), targets: t, kind: TargetKind::Steal }
            }
            Act::Rescue => {
                let t = self.b.rescue_targets_from(unit, pos);
                Mode::Target { unit, from, chosen: t.first().copied(), targets: t, kind: TargetKind::Rescue }
            }
            Act::Drop => Mode::Drop { unit, from, tiles: self.b.drop_tiles_from(unit, pos) },
            Act::Trade => {
                self.trade_origin = Some(from);
                let t = self.b.trade_targets_from(unit, pos);
                Mode::Target { unit, from, chosen: t.first().copied(), targets: t, kind: TargetKind::Trade }
            }
            Act::Items => Mode::Items { unit, from },
            Act::Transform => {
                self.b.transform(unit);
                audio::sfx(audio::Sfx::LevelUp);
                super::haptics::buzz(60);
                self.fx.push_back(Fx::Transform { unit });
                let name = self.b.units[unit].name.clone();
                self.fx.push_back(Fx::Notice { text: format!("{} takes dragon form! (3 turns)", name), color: ACCENT });
                self.b.finish_action(unit);
                self.danger = None;
                Mode::Idle
            }
            Act::Seize => {
                self.b.seize(unit);
                self.b.finish_action(unit);
                Mode::Idle
            }
            Act::Unlock => {
                for d in self.b.door_targets_from(unit, pos) {
                    self.b.unlock(unit, d);
                }
                audio::sfx(audio::Sfx::Door);
                self.fx.push_back(Fx::Notice { text: "The door swings open.".into(), color: INK });
                self.b.finish_action(unit);
                self.danger = None;
                Mode::Idle
            }
            Act::Open => {
                if let Some(rw) = self.b.open_chest(unit) {
                    audio::sfx(audio::Sfx::Chest);
                    let t = match rw {
                        Reward::Gold(g) => format!("The chest holds {} gold.", g),
                        Reward::Item(i) => format!("The chest holds a {}: {}.", i.name(), i.description()),
                        Reward::Repair => "The chest holds a whetstone: weapons restored.".to_string(),
                    };
                    self.fx.push_back(Fx::Say { speaker: String::new(), text: t });
                }
                self.b.finish_action(unit);
                Mode::Idle
            }
            Act::Visit => {
                let overflow_before = self.b.overflow.len();
                if let Some(r) = self.b.visit(unit) {
                    let mut t = self.reward_text(r);
                    let name = self.b.units[unit].name.clone();
                    if self.b.overflow.len() > overflow_before {
                        t.push_str(&format!(" {}'s bag is full: it goes to the convoy after the battle.", name));
                    } else if matches!(r, Reward::Item(_)) {
                        t.push_str(&format!(" {} puts it in their bag.", name));
                    }
                    self.fx.push_back(Fx::Say { speaker: String::new(), text: t });
                }
                self.b.finish_action(unit);
                Mode::Idle
            }
        }
    }

    /// Where the floating menu goes: the side of the screen away from the acting unit.
    fn float_rect(&self, lay: &Layout) -> Rect {
        let focus = match &self.mode {
            Mode::Selected { unit, .. } | Mode::Menu { unit, .. } | Mode::Items { unit, .. } | Mode::Trade { unit, .. } => Some(*unit),
            Mode::Target { unit, .. } => Some(*unit),
            _ => None,
        };
        let u = lay.u;
        let m = u * 0.6;
        let (sw, sh) = (screen_width(), screen_height());
        if let Mode::Menu { unit, .. } = &self.mode {
            // Command list right beside the unit.
            let n = self.menu_acts(*unit).len();
            let w = (u * 10.5).floor();
            let h = act_row_h(u, n) * n as f32 + u * 1.6;
            let t = lay.tile_rect(self.vis_pos[*unit].x, self.vis_pos[*unit].y);
            let x = if t.x + t.w + u * 0.4 + w < sw - m { t.x + t.w + u * 0.4 } else { t.x - u * 0.4 - w };
            // Keep it above the unit / terrain windows along the bottom (see `hud_bottom`)
            // when there is room, so it never covers them.
            let hud_top = sh - (u * 4.6).floor() - m - u * 0.3;
            let y = (t.center().y - h / 2.0).clamp(m, (hud_top - h).max(m));
            return Rect::new(x.clamp(m, sw - w - m), y, w, h);
        }
        let r = lay.panel;
        let h = match &self.mode {
            Mode::Target { .. } => (u * 21.5).min(r.h),
            _ => (u * 26.0).min(r.h),
        };
        let fx = focus.map(|i| lay.tile_rect(self.vis_pos[i].x, self.vis_pos[i].y).center().x).unwrap_or(0.0);
        let x = if fx > sw * 0.5 { m } else { r.x };
        Rect::new(x, ((sh - h) / 2.0).floor(), r.w, h)
    }

    /// Map HUD for idle/enemy phases: turn and objective, the inspected unit and tile,
    /// and End Turn / Range / Zoom buttons.
    fn hud(&mut self, lay: &Layout, input: &mut Input) {
        let u = lay.u;
        let w = screen_width();
        let m = u * 0.6;
        if matches!(self.mode, Mode::Over { .. }) {
            return;
        }
        // Turn / objective chip (top-left).
        let (phase_text, phase_color) = match self.b.phase {
            Phase::Player => ("Player Phase", ALLY),
            Phase::Enemy => ("Enemy Phase", BAD),
        };
        let line2 = if self.b.phase == Phase::Enemy {
            if self.fast { "Fast-forward on".to_string() } else { "Tap to fast-forward".to_string() }
        } else {
            self.b.objective_text()
        };
        // Side quest with live progress, under the main goal.
        let side = if self.skirmish || self.b.phase == Phase::Enemy {
            None
        } else {
            crate::logic::campaign::objectives(Some(self.chapter), &self.b).into_iter().find(|l| l.kind == "Side")
        };
        let line3 = side.as_ref().map(|l| {
            let mark = match l.state {
                crate::logic::campaign::GoalState::Done => " - done",
                crate::logic::campaign::GoalState::Failed => " - missed",
                crate::logic::campaign::GoalState::Open => "",
            };
            let short = l.text.split(" (reward").next().unwrap_or(&l.text).to_string();
            (format!("Side: {}: {}{}", short, l.progress, super::i18n::tr(mark)), l.state)
        });
        let widest = line3.as_ref().map_or(0.0, |(t, _)| text_w(t, u * 0.62));
        let cw = (text_w(&line2, u * 0.75).max(text_w("Turn 00  Player Phase", u * 0.85)).max(widest) + u * 2.6).min(w * 0.55);
        let chip = Rect::new(m, m, cw, if line3.is_some() { u * 3.9 } else { u * 3.1 });
        window(chip, 0.92);
        text(&format!("Turn {}", self.b.turn), chip.x + u * 1.1, chip.y + u * 1.45, u * 0.85, INK);
        text_right(phase_text, chip.x + chip.w - u * 1.1, chip.y + u * 1.45, u * 0.85, phase_color);
        text(&line2, chip.x + u * 1.1, chip.y + u * 2.45, u * 0.72, ACCENT);
        if let Some((t, st)) = &line3 {
            let c = match st {
                crate::logic::campaign::GoalState::Done => GOOD,
                crate::logic::campaign::GoalState::Failed => BAD,
                crate::logic::campaign::GoalState::Open => rgb(190, 214, 255),
            };
            text(t, chip.x + u * 1.1, chip.y + u * 3.3, u * 0.62, c);
        }

        // Minimap on maps bigger than the screen.
        if lay.scrollable() && self.show_minimap {
            self.minimap(lay, input, Rect::new(m, chip.y + chip.h + u * 0.4, 0.0, 0.0));
        }

        // Buttons (top-right), player phase only.
        if self.b.phase == Phase::Player && self.fx.is_empty() && matches!(self.mode, Mode::Idle) {
            let bw = (u * 7.6).floor();
            let bh = (u * 1.9).floor();
            let x = w - bw - m;
            let mut y = m;
            #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
            let scripted = crate::debug_script::END_TURN.swap(false, std::sync::atomic::Ordering::Relaxed);
            #[cfg(any(target_os = "android", target_arch = "wasm32"))]
            let scripted = false;
            if button(input, Rect::new(x, y, bw, bh), "End Turn", ButtonStyle::Primary, u * 0.9) || scripted {
                for i in self.b.living(Team::Player).collect::<Vec<_>>() {
                    self.b.finish_action(i);
                }
                self.end_requested = true;
                self.inspect = None;
            }
            // Jump to the next unit that hasn't acted yet.
            y += bh + u * 0.35;
            let waiting: Vec<usize> = self.b.living(Team::Player).filter(|&i| !self.b.units[i].done && !self.b.units[i].carried).collect();
            let st = if waiting.is_empty() { ButtonStyle::Disabled } else { ButtonStyle::Normal };
            if self.arena {
                // One fighter, so no Next Unit: a way out instead.
                if button(input, Rect::new(x, y, bw, bh), "Give Up", ButtonStyle::Normal, u * 0.9) {
                    self.tools_open = false;
                    self.give_up_confirm = true;
                }
            } else if button(input, Rect::new(x, y, bw, bh), "Next Unit", st, u * 0.9) && !waiting.is_empty() {
                let id = match self.next_pick {
                    Some(last) => waiting.iter().copied().find(|&i| i > last).unwrap_or(waiting[0]),
                    None => waiting[0],
                };
                self.next_pick = Some(id);
                let p = self.b.units[id].pos;
                self.cam_target = Some(lay.centred_on(pv(p)));
                self.tools_open = false;
                self.inspect = Some(p);
                self.mode = self.tap_idle(p);
            }
            // Third row: a quick Range toggle beside Menu; everything else lives in the
            // Menu panel, so the right side of the map stays clear.
            y += bh + u * 0.35;
            let rw = ((bw - u * 0.35) * 0.5).floor();
            let rr = Rect::new(x, y, rw, bh);
            if button(input, rr, "Range", ButtonStyle::Normal, u * 0.9) {
                self.toggle_range();
                self.danger = None;
            }
            // A small light on the top-right corner: green while the enemy range is shown.
            let (lx, ly) = (rr.x + rr.w - u * 0.3, rr.y + u * 0.3);
            draw_circle(lx, ly, u * 0.26, Color::new(0.05, 0.05, 0.1, 0.9));
            draw_circle(lx, ly, u * 0.18, if self.show_danger { GOOD } else { Color::new(0.35, 0.37, 0.45, 1.0) });
            if button(input, Rect::new(x + bw - rw, y, rw, bh), "Menu", ButtonStyle::Normal, u * 0.9) {
                self.tools_open = true;
            }
            // Fourth row: Undo, once a unit has acted (a few per battle).
            if self.undo_snap.is_some() && !self.arena {
                y += bh + u * 0.35;
                let left = crate::logic::battle::UNDOS_PER_BATTLE.saturating_sub(self.b.undos_used);
                let st = if left > 0 { ButtonStyle::Normal } else { ButtonStyle::Disabled };
                if button(input, Rect::new(x, y, bw, bh), &format!("Undo ({} left)", left), st, u * 0.85) && left > 0 {
                    self.undo();
                }
            }
            // Zoom - / + under the minimap (or under the turn box on small maps).
            let below = if lay.scrollable() && self.show_minimap {
                let (mw, mh) = (self.b.map.width as f32, self.b.map.height as f32);
                let cell = ((u * 8.5) / mw).min((u * 5.5) / mh).floor().max(2.0);
                chip.y + chip.h + u * 0.4 + mh * cell + u * 0.8
            } else {
                chip.y + chip.h
            };
            let zw = (u * 5.6).floor();
            self.zoom_buttons(lay, input, m + zw, below + u * 0.4, zw);
        } else {
            self.tools_open = false;
            // Enemy phase: a Pause button (top-right), checked before any tap speeds it up.
            if self.b.phase == Phase::Enemy && !matches!(self.mode, Mode::Over { .. }) {
                let bw = (u * 7.6).floor();
                if button(input, Rect::new(w - bw - m, m, bw, (u * 1.9).floor()), "Pause", ButtonStyle::Normal, u * 0.9) {
                    self.paused = true;
                }
            }
        }

        // Selecting a unit: its windows and a Cancel button.
        if let Mode::Selected { unit, .. } = self.mode {
            let p = self.b.units[unit].pos;
            let _ = self.hud_bottom(lay, p);
            let bw = (u * 7.6).floor();
            if self.fx.is_empty() && button(input, Rect::new(w - bw - m, m, bw, (u * 1.9).floor()), "Cancel", ButtonStyle::Normal, u * 0.9) {
                self.inspect = None;
                self.move_pick = None;
                self.mode = Mode::Idle;
            }
            if self.move_pick.is_some() {
                // Confirm Move hint under Cancel.
                let hint = "Tap the marked tile again to move.";
                let fs = u * 0.7;
                let hw = text_w(hint, fs) + u * 1.6;
                let hr = Rect::new(w - hw - m, m + u * 2.3, hw, u * 1.6);
                window(hr, 0.92);
                text_centered(hint, hr.x + hr.w / 2.0, hr.y + hr.h / 2.0 + fs * 0.34, fs, ACCENT);
            }
            return;
        }
        if let Some(p) = self.inspect {
            if let Some((r, id)) = self.hud_bottom(lay, p) {
                if self.fx.is_empty() && matches!(self.mode, Mode::Idle) && input.tapped_in(r) {
                    self.mode = Mode::Status { unit: id, back: None };
                }
            }
        }
    }

    /// Full-screen profile of `unit`; arrows page through that unit's side.
    fn status_screen(&mut self, unit: usize, back: Option<(usize, Pos)>, input: &mut Input) {
        let un = &self.b.units[unit];
        let bonds: Vec<String> = self
            .b
            .supports
            .iter()
            .filter(|st| st.level > 0 && st.involves(&un.name))
            .map(|st| format!("{}  {}", st.partner(&un.name).unwrap_or(""), crate::logic::supports::level_name(st.level)))
            .collect();
        let team = un.team;
        let paging = back.is_none();
        match super::profile::draw(un, &bonds, input, self.time, paging) {
            super::profile::ProfileExit::Stay => {}
            super::profile::ProfileExit::Close => {
                self.mode = match back {
                    Some((u, from)) => Mode::Menu { unit: u, from },
                    None => Mode::Idle,
                };
            }
            dir => {
                let list: Vec<usize> = (0..self.b.units.len()).filter(|&i| self.b.units[i].alive && self.b.units[i].team == team && self.b.unit_visible(i)).collect();
                if let Some(k) = list.iter().position(|&i| i == unit) {
                    let n = list.len();
                    let next = match dir {
                        super::profile::ProfileExit::Prev => list[(k + n - 1) % n],
                        _ => list[(k + 1) % n],
                    };
                    self.mode = Mode::Status { unit: next, back: None };
                    self.inspect = Some(self.b.units[next].pos);
                }
            }
        }
    }

    /// Overview of the whole map at `at` (top-left corner): terrain colours, unit dots and
    /// the current view. Tapping it moves the camera there.
    fn minimap(&mut self, lay: &Layout, input: &mut Input, at: Rect) {
        let u = lay.u;
        let (mw, mh) = (self.b.map.width as f32, self.b.map.height as f32);
        let cell = ((u * 8.5) / mw).min((u * 5.5) / mh).floor().max(2.0);
        let r = Rect::new(at.x, at.y, mw * cell + u * 0.8, mh * cell + u * 0.8);
        window(r, 0.9);
        let ox = r.x + u * 0.4;
        let oy = r.y + u * 0.4;
        let seen = self.b.visible();
        for y in 0..self.b.map.height {
            for x in 0..self.b.map.width {
                let p = Pos::new(x, y);
                let c = mini_color(self.b.map.at(p), self.b.biome);
                let fogged = seen.as_ref().is_some_and(|v| !v.contains(&p));
                let c = if fogged { Color::new(c.r * 0.45, c.g * 0.45, c.b * 0.55, 1.0) } else { c };
                draw_rectangle(ox + x as f32 * cell, oy + y as f32 * cell, cell, cell, c);
            }
        }
        for (i, un) in self.b.units.iter().enumerate() {
            if !un.alive || !self.b.unit_visible(i) {
                continue;
            }
            let c = match un.team {
                Team::Player => rgb(90, 150, 255),
                Team::Ally => rgb(90, 230, 110),
                Team::Enemy if un.is_boss => rgb(250, 210, 60),
                Team::Enemy => rgb(240, 70, 60),
            };
            let d = (cell * 0.8).max(2.0);
            if super::settings::get().team_shapes && d >= 4.0 {
                team_badge(un.team, ox + un.pos.x as f32 * cell + (cell - d) / 2.0, oy + un.pos.y as f32 * cell + (cell - d) / 2.0, d, 1.0);
            } else {
                draw_rectangle(ox + un.pos.x as f32 * cell + (cell - d) / 2.0, oy + un.pos.y as f32 * cell + (cell - d) / 2.0, d, d, c);
            }
        }
        let v = lay.view_tiles();
        draw_rectangle_lines(ox + self.cam.x * cell, oy + self.cam.y * cell, v.x.min(mw) * cell, v.y.min(mh) * cell, 2.0, Color::new(1.0, 1.0, 1.0, 0.9));
        let inner = Rect::new(ox, oy, mw * cell, mh * cell);
        if matches!(self.mode, Mode::Idle | Mode::Selected { .. }) && input.tapped_in(inner) {
            if let Some(tp) = input_last_tap() {
                let tile = vec2((tp.x - ox) / cell, (tp.y - oy) / cell);
                self.cam_target = Some(lay.centred_on(tile - vec2(0.5, 0.5)));
            }
        }
    }

    /// Unit window + terrain window along the bottom, on the side away from tile `p`.
    fn hud_bottom(&self, lay: &Layout, p: Pos) -> Option<(Rect, usize)> {
        let u = lay.u;
        let (w, h) = (screen_width(), screen_height());
        let m = u * 0.6;
        let tr = lay.tile_rect(p.x as f32, p.y as f32);
        let left = tr.center().x > w * 0.5;
        let th = (u * 4.6).floor();
        let tw = (u * 8.6).floor();
        let y = h - th - m;
        let unit = self.b.unit_at(p).filter(|&i| self.b.unit_visible(i));
        let uw = (u * 13.0).floor();
        let (tx, ux) = if left { (m, m + tw + u * 0.4) } else { (w - tw - m, w - tw - m - u * 0.4 - uw) };
        // Terrain
        let t = self.b.map.at(p);
        let r = Rect::new(tx, y, tw, th);
        window(r, 0.94);
        let icon = (u * 2.2).floor();
        draw_rectangle(r.x + u * 0.9 - 2.0, r.y + u * 0.9 - 2.0, icon + 4.0, icon + 4.0, rgb(14, 16, 34));
        let opened = self.b.chest_at(p).is_some_and(|c| c.opened) || self.b.village_at(p).is_some_and(|v| v.visited);
        gfx::draw_terrain_icon(t, r.x + u * 0.9, r.y + u * 0.9, icon, p.x, p.y, self.time, opened);
        text(t.name(), r.x + icon + u * 1.4, r.y + u * 1.8, u * 0.85, INK);
        if t.move_cost(MoveType::Infantry).is_none() {
            text("Impassable", r.x + u * 0.9, r.y + th - u * 0.9, u * 0.7, DIM);
        } else {
            text(&format!("Def+{}  Avo+{}", t.defense(), t.avoid()), r.x + u * 0.9, r.y + th - u * 0.9, u * 0.7, rgb(190, 220, 255));
        }
        // Unit
        if let Some(id) = unit {
            let un = &self.b.units[id];
            let r = Rect::new(ux, y, uw, th);
            window(r, 0.94);
            let ps = th - u * 1.6;
            gfx::draw_portrait_of(&un.name, Some(UnitLook::of(un)), r.x + u * 0.8, r.y + u * 0.8, ps);
            let x = r.x + ps + u * 1.3;
            let iw = r.x + r.w - u * 0.9 - x;
            text(&un.name, x, r.y + u * 1.6, u * 0.9, team_ink(self.vis_team[id]));
            text(&format!("Lv{} {}", self.shown_level(id), un.class.name()), x, r.y + u * 2.55, u * 0.65, DIM);
            hp_bar(x, r.y + u * 3.0, iw, u * 0.45, self.vis_hp[id], self.shown_max_hp(id));
            text_right(&format!("HP {}/{}", self.vis_hp[id], self.shown_max_hp(id)), x + iw, r.y + th - u * 0.55, u * 0.65, INK);
            return Some((r, id));
        }
        None
    }

    fn panel(&mut self, lay: &Layout, input: &mut Input) -> BattleExit {
        let r = lay.panel;
        let u = lay.u;
        window(r, 0.95);
        let pad = (u * 0.9).floor();
        let inner = Rect::new(r.x + pad, r.y + pad, r.w - pad * 2.0, r.h - pad * 2.0);
        let mut y = inner.y + u * 1.2;

        let idle_fx = self.fx.is_empty();
        let mut col = ButtonColumn::grid(inner, u, if matches!(self.mode, Mode::Trade { .. }) { 2 } else { 1 });

        let mode = std::mem::replace(&mut self.mode, Mode::Idle);
        self.mode = if !idle_fx || self.b.phase != Phase::Player {
            mode
        } else if let Mode::Menu { unit, from } = mode {
            let acts = self.menu_acts(unit);
            let rh = act_row_h(u, acts.len());
            let mut chosen = None;
            for (k, act) in acts.iter().enumerate() {
                let rr = Rect::new(r.x + u * 0.5, r.y + u * 0.8 + k as f32 * rh, r.w - u * 1.0, rh);
                if menu_row(input, rr, act.label(), k == 0, true, u) {
                    chosen = Some(*act);
                }
            }
            match chosen {
                Some(a) => self.do_act(a, unit, from),
                None => Mode::Menu { unit, from },
            }
        } else {
            self.panel_buttons(mode, &mut col, input, u)
        };
        let bottom = col.top() - u * 0.5;

        // Content
        match &self.mode {
            Mode::Target { unit, chosen: Some(t), kind, .. } => {
                match kind {
                    TargetKind::Heal => self.heal_preview(inner.x, y, inner.w, u, *unit, *t),
                    TargetKind::Attack => {
                        let f = self.b.forecast(*unit, *t);
                        self.forecast_box(inner.x, y, inner.w, u, *unit, *t, &f);
                    }
                    TargetKind::Steal => {
                        text_centered("Steal", inner.x + inner.w / 2.0, y, u * 0.9, ACCENT);
                        if let Some(i) = self.steal_item(*unit, *t) {
                            let tu = &self.b.units[*t];
                            let held = tu.weapon_index() == Some(i);
                            let name = format!("{}{}", tu.items[i].name(), if held { super::i18n::tr(" (in hand)") } else { "".into() });
                            text_centered(&name, inner.x + inner.w / 2.0, y + u * 1.5, u * 1.0, GOOD);
                            text_centered(&format!("from {}", tu.name), inner.x + inner.w / 2.0, y + u * 2.6, u * 0.75, DIM);
                            let ch = self.b.steal_chance(*unit, *t, i);
                            text_centered(&format!("Chance {}%", ch), inner.x + inner.w / 2.0, y + u * 3.9, u * 0.95, ACCENT);
                            // Why it is higher: the wounded and level bonuses (before the boss halving).
                            let (wb, lb) = self.b.steal_bonus(*unit, *t);
                            let mut why = Vec::new();
                            if wb > 0 {
                                why.push(format!("+{} wounded", wb));
                            }
                            if lb > 0 {
                                why.push(format!("+{} level", lb));
                            }
                            if !why.is_empty() {
                                text_centered(&why.join(", "), inner.x + inner.w / 2.0, y + u * 4.9, u * 0.62, GOOD);
                            }
                        }
                    }
                    TargetKind::Rescue => {
                        text_centered("Rescue", inner.x + inner.w / 2.0, y, u * 0.9, ACCENT);
                        text_centered(&self.b.units[*t].name, inner.x + inner.w / 2.0, y + u * 1.5, u * 1.1, ALLY);
                        text_centered("Carry them out of danger.", inner.x + inner.w / 2.0, y + u * 2.8, u * 0.7, DIM);
                        text_centered("While carrying: -15 Hit / Avoid.", inner.x + inner.w / 2.0, y + u * 3.8, u * 0.65, DIM);
                    }
                    TargetKind::Trade => {
                        text_centered("Trade", inner.x + inner.w / 2.0, y, u * 0.9, ACCENT);
                        text_centered(&self.b.units[*t].name, inner.x + inner.w / 2.0, y + u * 1.5, u * 1.1, ALLY);
                        text_centered("Swap items - doesn't end the turn.", inner.x + inner.w / 2.0, y + u * 2.8, u * 0.7, DIM);
                    }
                    TargetKind::Talk => {
                        text_centered("Talk", inner.x + inner.w / 2.0, y, u * 0.9, ACCENT);
                        text_centered(&self.b.units[*t].name, inner.x + inner.w / 2.0, y + u * 1.5, u * 1.1, BAD);
                        text_centered("seems willing to listen...", inner.x + inner.w / 2.0, y + u * 2.8, u * 0.75, DIM);
                    }
                }
                text("Tap the target again to confirm.", inner.x, bottom, u * 0.6, DIM);
            }
            Mode::Target { .. } => {}
            Mode::EnemyPhase { .. } => {
                text("The enemy is moving...", inner.x, y, u * 0.9, DIM);
                let hint = if self.fast { "Fast-forward on" } else { "Tap to fast-forward" };
                text(hint, inner.x, y + u * 1.2, u * 0.75, if self.fast { ACCENT } else { DIM });
            }
            Mode::Trade { unit, partner, .. } => {
                let (a, b) = (&self.b.units[*unit], &self.b.units[*partner]);
                text(&format!("{} {}/{}", a.name, a.items.len(), MAX_ITEMS), inner.x, y, u * 0.9, ALLY);
                text_right(&format!("{} {}/{}", b.name, b.items.len(), MAX_ITEMS), inner.x + inner.w, y, u * 0.9, ALLY);
                y += u * 1.0;
                text("Tap an item to hand it over.", inner.x, y, u * 0.7, DIM);
            }
            Mode::Items { unit, .. } => {
                let un = &self.b.units[*unit];
                text(&format!("{}'s items", un.name), inner.x, y, u, ALLY);
                y += u * 1.2;
                text("Tap an item: weapons are equipped,", inner.x, y, u * 0.7, DIM);
                y += u * 0.9;
                text("other items are used (ends turn).", inner.x, y, u * 0.7, DIM);
            }
            Mode::Menu { .. } => {}
            Mode::Drop { unit, .. } => {
                let who = self.b.units[*unit].carrying.map(|t| self.b.units[t].name.clone()).unwrap_or_default();
                text_centered("Drop", inner.x + inner.w / 2.0, y, u * 0.9, ACCENT);
                text_centered(&who, inner.x + inner.w / 2.0, y + u * 1.5, u * 1.1, ALLY);
                text_centered("Tap a blue tile to set them down.", inner.x + inner.w / 2.0, y + u * 2.8, u * 0.7, DIM);
            }
            _ => {
                let unit = match &self.mode {
                    Mode::Selected { unit, .. } => Some(*unit),
                    _ => self.inspect.and_then(|p| self.b.unit_at(p)),
                };
                let tile = match unit {
                    Some(id) => Some(self.b.units[id].pos),
                    None => self.inspect,
                };
                if let Some(id) = unit {
                    y = self.unit_info(inner.x, y, inner.w, u, id, bottom);
                    y += u * 0.3;
                }
                if let Some(p) = tile {
                    if y < bottom {
                        self.terrain_info(inner.x, y, u, p);
                    }
                } else if y + u * 3.0 < bottom && matches!(self.mode, Mode::Idle) && self.b.phase == Phase::Player {
                    for h in ["Tap a blue unit to move it.", "Tap an enemy to see its range.", "Grey units have already acted."] {
                        text(h, inner.x, y, u * 0.75, DIM);
                        y += u * 1.0;
                    }
                }
            }
        }
        BattleExit::Stay
    }

    fn panel_buttons(&mut self, mode: Mode, col: &mut ButtonColumn, input: &mut Input, u: f32) -> Mode {
        match mode {
            Mode::Idle => {
                let label = if self.show_danger { "Enemy Range: On" } else { "Enemy Range: Off" };
                if button(input, col.next(), label, ButtonStyle::Normal, u) {
                    self.toggle_range();
                    self.danger = None;
                }
                if !self.arena && button(input, col.next(), "Save / Load", ButtonStyle::Normal, u) {
                    self.open_saves();
                }
                if button(input, col.next(), "End Turn", ButtonStyle::Danger, u) {
                    for i in self.b.living(Team::Player).collect::<Vec<_>>() {
                        self.b.finish_action(i);
                    }
                    self.end_requested = true;
                    self.inspect = None;
                }
                Mode::Idle
            }
            Mode::Selected { unit, reach, dests, threat } => {
                if button(input, col.next(), "Cancel", ButtonStyle::Normal, u) {
                    self.inspect = None;
                    Mode::Idle
                } else {
                    Mode::Selected { unit, reach, dests, threat }
                }
            }
            Mode::Drop { unit, from, tiles } => {
                if button(input, col.next(), "Back", ButtonStyle::Normal, u) {
                    return Mode::Menu { unit, from };
                }
                Mode::Drop { unit, from, tiles }
            }
            Mode::Trade { unit, from, partner } => {
                let mut next = Mode::Trade { unit, from, partner };
                if button(input, col.next(), "Done", ButtonStyle::Primary, u) {
                    next = Mode::Menu { unit, from };
                }
                let _ = col.next(); // keep "Done" alone on its row
                let rows = (self.b.units[unit].items.len().max(self.b.units[partner].items.len()) + 1).min(MAX_ITEMS);
                for slot in (0..rows).rev() {
                    for (who, other) in [(unit, partner), (partner, unit)] {
                        let r = col.next();
                        let Some(it) = self.b.units[who].items.get(slot).copied() else {
                            button(input, r, "-", ButtonStyle::Disabled, u);
                            continue;
                        };
                        // Legendary weapons stay with their hero.
                        let room = self.b.units[other].items.len() < MAX_ITEMS && !it.id.unbreakable();
                        let style = if room { ButtonStyle::Normal } else { ButtonStyle::Disabled };
                        let n = if it.id.unbreakable() { String::new() } else { it.uses.to_string() };
                        let label = if who == unit { format!("{} {} >", it.name(), n) } else { format!("< {} {}", it.name(), n) };
                        if button(input, r, &label, style, u) && self.b.trade_item(who, slot, other) {
                            self.fx.push_back(Fx::Notice { text: format!("{} -> {}", it.id.name(), self.b.units[other].name), color: INK });
                        }
                    }
                }
                next
            }
            Mode::Items { unit, from } => {
                if button(input, col.next(), "Back", ButtonStyle::Normal, u) {
                    return Mode::Menu { unit, from };
                }
                let items = self.b.units[unit].items.clone();
                let mut next = Mode::Items { unit, from };
                for (idx, it) in items.iter().enumerate().rev() {
                    let usable = self.b.units[unit].can_use(it.id);
                    let equipped = self.b.units[unit].weapon_index() == Some(idx);
                    let label = format!("{}{}", if equipped { "* " } else { "" }, super::i18n::tr(&it.label()));
                    let style = if usable { ButtonStyle::Normal } else { ButtonStyle::Disabled };
                    let br = col.next();
                    let pressed = button(input, br, &label, style, u);
                    gfx::draw_item_icon(it.id, br.x + u * 0.5, br.y + (br.h - u * 1.3) / 2.0, u * 1.3);
                    if pressed {
                        match self.b.use_item(unit, idx) {
                            ItemUse::Equipped => {
                                self.fx.push_back(Fx::Notice { text: format!("Equipped {}", it.id.name()), color: INK });
                            }
                            ItemUse::Healed { amount, hp_after } => {
                                self.fx.push_back(Fx::Heal { target: unit, amount, hp_after });
                                self.b.finish_action(unit);
                                self.inspect = None;
                                next = Mode::Idle;
                            }
                            ItemUse::Boosted { stat, gain } => {
                                let names = ["HP", self.b.units[unit].pow_label(), "Skl", "Spd", "Lck", "Def", "Res"];
                                self.fx.push_back(Fx::Notice { text: format!("{}: {} +{}!", self.b.units[unit].name, names[stat.min(6)], gain), color: GOOD });
                                audio::sfx(audio::Sfx::LevelUp);
                                self.vis_hp[unit] = self.b.units[unit].hp;
                                self.b.finish_action(unit);
                                self.inspect = None;
                                next = Mode::Idle;
                            }
                            ItemUse::Promoted(p) => {
                                self.fx.push_back(Fx::Promote { unit, p });
                                self.b.finish_action(unit);
                                self.inspect = None;
                                next = Mode::Idle;
                            }
                            ItemUse::CannotUse => {
                                let why = match it.id.info().kind {
                                    ItemKind::Seal => "Needs level 10 or higher.",
                                    ItemKind::Heal(_) => "HP is already full.",
                                    ItemKind::Weapon(_) => "Can't wield that.",
                                    ItemKind::Key(_) => "Stand next to a door or on a chest.",
                                    ItemKind::Boost(..) => "That stat is already at its limit.",
                                };
                                self.fx.push_back(Fx::Notice { text: why.into(), color: DIM });
                            }
                        }
                    }
                }
                next
            }
            Mode::Target { unit, from, targets, kind, chosen } => {
                if button(input, col.next(), "Back", ButtonStyle::Normal, u) {
                    return Mode::Menu { unit, from };
                }
                let Some(t) = chosen else { return Mode::Target { unit, from, targets, kind, chosen } };
                let label = match kind {
                    TargetKind::Attack => "Attack!",
                    TargetKind::Heal => "Heal!",
                    TargetKind::Talk => "Talk!",
                    TargetKind::Steal => "Steal!",
                    TargetKind::Trade => "Trade!",
                    TargetKind::Rescue => "Rescue!",
                };
                if button(input, col.next(), label, ButtonStyle::Primary, u) {
                    return self.execute(unit, t, kind);
                }
                if kind == TargetKind::Steal {
                    let n = self.b.steal_options(unit, t).len();
                    if n > 1 && button(input, col.next(), "Other item >", ButtonStyle::Normal, u) {
                        let cur = if self.steal_pick.0 == t { self.steal_pick.1 } else { 0 };
                        self.steal_pick = (t, (cur + 1) % n);
                    }
                }
                if kind == TargetKind::Attack {
                    let dist = self.b.units[unit].pos.manhattan(self.b.units[t].pos);
                    let options: Vec<usize> = self.b.units[unit].attack_weapons().into_iter().filter(|(_, w)| w.in_range(dist)).map(|(i, _)| i).collect();
                    if options.len() > 1 {
                        let name = self.b.units[unit].weapon().map(|w| w.name).unwrap_or("-");
                        if button(input, col.next(), &format!("Weapon: {} >", name), ButtonStyle::Normal, u) {
                            // Equip the next in-range weapon (inventory order rotates).
                            let cur = self.b.units[unit].weapon_index().unwrap_or(0);
                            let nxt = options.iter().copied().find(|&i| i > cur).unwrap_or(options[0]);
                            self.b.units[unit].equip(nxt);
                        }
                    }
                }
                Mode::Target { unit, from, targets, kind, chosen }
            }
            other => other,
        }
    }

    /// The item index (in the target's bag) the thief is going for.
    fn steal_item(&self, thief: usize, target: usize) -> Option<usize> {
        let opts = self.b.steal_options(thief, target);
        let k = if self.steal_pick.0 == target { self.steal_pick.1 } else { 0 };
        opts.get(k.min(opts.len().saturating_sub(1))).copied()
    }

    /// Level shown for unit `id` (the old one while its level-up hasn't played yet).
    fn shown_level(&self, id: usize) -> i32 {
        self.pre_level.get(id).copied().flatten().map_or(self.b.units[id].level, |p| p.0)
    }

    /// Max HP shown for unit `id` (see `shown_level`).
    fn shown_max_hp(&self, id: usize) -> i32 {
        self.pre_level.get(id).copied().flatten().map_or(self.b.units[id].stats.hp, |p| p.1)
    }

    fn unit_info(&self, x: f32, mut y: f32, w: f32, u: f32, id: usize, bottom: f32) -> f32 {
        let un = &self.b.units[id];
        let hp = self.vis_hp[id];
        text(&un.name, x, y, u * 1.15, team_ink(self.vis_team[id]));
        text_right(&format!("Lv {}", self.shown_level(id)), x + w, y, u, INK);
        y += u * 1.05;
        let role = if un.is_lord {
            format!("{} (Lord)", un.class.name())
        } else if un.is_boss {
            format!("{} (Boss)", un.class.name())
        } else if un.talk {
            format!("{} (Talk?)", un.class.name())
        } else {
            un.class.name().to_string()
        };
        text(&role, x, y, u * 0.85, DIM);
        if un.team == Team::Player {
            text_right(&format!("EXP {}", un.xp), x + w, y, u * 0.85, DIM);
        }
        let bonds: Vec<String> = self
            .b
            .supports
            .iter()
            .filter(|st| st.level > 0 && st.involves(&un.name))
            .map(|st| {
                let p = st.partner(&un.name).unwrap_or("");
                let near = self.b.active_partners(id, un.pos).iter().any(|(n, _)| n == p);
                format!("{} {}{}", p, crate::logic::supports::level_name(st.level), if near { "*" } else { "" })
            })
            .collect();
        if !bonds.is_empty() {
            y += u * 0.85;
            text(&format!("Support: {}", bonds.join(", ")), x, y, u * 0.65, GOOD);
        }
        y += u * 0.6;
        let max = self.shown_max_hp(id);
        hp_bar(x, y, w * 0.6, u * 0.55, hp, max);
        text_right(&format!("HP {}/{}", hp, max), x + w, y + u * 0.55, u * 0.85, INK);
        y += u * 1.75;
        let s = un.stats;
        let vals = [(un.pow_label(), s.pow), ("Skl", s.skl), ("Spd", s.spd), ("Lck", s.lck), ("Def", s.def), ("Res", s.res)];
        let cw = w / 3.0;
        for (i, (name, v)) in vals.iter().enumerate() {
            let cx = x + (i % 3) as f32 * cw;
            let cy = y + (i / 3) as f32 * u * 1.05;
            text(name, cx, cy, u * 0.85, DIM);
            text_right(&v.to_string(), cx + cw - u * 0.6, cy, u * 0.85, INK);
        }
        y += u * 2.2;
        let eq = un.weapon_index();
        for (i, it) in un.items.iter().enumerate() {
            if y > bottom - u * 1.6 {
                break;
            }
            let c = if Some(i) == eq { ACCENT } else if un.can_use(it.id) { INK } else { DIM };
            text(&format!("{}{}", if Some(i) == eq { "* " } else { "  " }, super::i18n::tr(&it.label())), x, y, u * 0.72, c);
            y += u * 0.85;
        }
        text(&format!("Mov {}", un.mov()), x, y, u * 0.72, DIM);
        y + u * 0.4
    }

    fn terrain_info(&self, x: f32, y: f32, u: f32, p: Pos) {
        let t = self.b.map.at(p);
        let mut s = format!("{}  Def +{}  Avo +{}", t.name(), t.defense(), t.avoid());
        if t.heal_percent() > 0 {
            s.push_str(&format!("  Heal {}%", t.heal_percent()));
        }
        if t.move_cost(MoveType::Infantry).is_none() {
            s = format!("{}  (impassable)", t.name());
        }
        if let Some(v) = self.b.village_at(p) {
            s.push_str(if v.visited { "  (visited)" } else { "  Visit!" });
        }
        text(&s, x, y + u * 0.3, u * 0.72, rgb(170, 200, 150));
    }

    #[allow(clippy::too_many_arguments)]
    fn forecast_box(&self, x: f32, mut y: f32, w: f32, u: f32, att: usize, def: usize, f: &Forecast) {
        let a = &self.b.units[att];
        let d = &self.b.units[def];
        let lx = x + w * 0.22;
        let rx = x + w * 0.78;
        // Every piece shrinks to its column, so long translations never spill out.
        let side = w * 0.42;
        let fit = |s: &str, max: f32, size: f32| super::widgets::shrink_to(s, max, size);
        text_centered("Combat Forecast", x + w / 2.0, y, fit("Combat Forecast", w * 0.95, u * 0.9), ACCENT);
        y += u * 1.4;
        text_centered(&a.name, lx, y, fit(&a.name, side, u), team_ink(a.team));
        text_centered(&d.name, rx, y, fit(&d.name, side, u), team_ink(d.team));
        y += u * 0.8;
        let tri = |s: &SideForecast| match s.triangle {
            1 => ("+", GOOD),
            -1 => ("-", BAD),
            _ => ("", DIM),
        };
        let (ta, ca) = tri(&f.attacker);
        let (td, cd) = tri(&f.defender);
        let aw = a.weapon().map(|w| super::i18n::tr(w.name).into_owned()).unwrap_or_else(|| "-".into());
        let dw = d.weapon().map(|w| super::i18n::tr(w.name).into_owned()).unwrap_or_else(|| "-".into());
        let (aw, dw) = (format!("{} {}", aw, ta), format!("{} {}", dw, td));
        text_centered(&aw, lx, y, fit(&aw, side, u * 0.65), ca);
        text_centered(&dw, rx, y, fit(&dw, side, u * 0.65), cd);
        // Slayer weapons (and bows on fliers): flag the multiplied might.
        let mult = |me: &crate::logic::unit::Unit, foe: &crate::logic::unit::Unit| me.weapon().map_or(1, |w| combat::effectiveness(&w, foe));
        let (ma, md) = (mult(a, d), mult(d, a));
        if ma > 1 || md > 1 {
            y += u * 0.8;
            if ma > 1 {
                let s = format!("Effective x{}!", ma);
                text_centered(&s, lx, y, fit(&s, side, u * 0.65), ACCENT);
            }
            if md > 1 {
                let s = format!("Effective x{}!", md);
                text_centered(&s, rx, y, fit(&s, side, u * 0.65), ACCENT);
            }
        }
        y += u * 1.3;

        let after = |me: &SideForecast, foe: &SideForecast| (me.hp - foe.damage * foe.strikes).max(0);
        let rows: [(&str, String, String); 4] = [
            ("HP", format!("{} > {}", f.attacker.hp, after(&f.attacker, &f.defender)), format!("{} > {}", f.defender.hp, after(&f.defender, &f.attacker))),
            ("Dmg", dmg_str(&f.attacker), dmg_str(&f.defender)),
            ("Hit", pct_str(&f.attacker, f.attacker.hit), pct_str(&f.defender, f.defender.hit)),
            ("Crit", pct_str(&f.attacker, f.attacker.crit), pct_str(&f.defender, f.defender.crit)),
        ];
        for (label, l, r) in rows.iter() {
            draw_rectangle(x, y - u * 0.85, w, u * 1.15, Color::new(1.0, 1.0, 1.0, 0.04));
            text_centered(l, lx, y, u, INK);
            text_centered(label, x + w / 2.0, y, fit(label, w * 0.26, u * 0.8), ACCENT);
            text_centered(r, rx, y, u, INK);
            y += u * 1.3;
        }
        if f.defender.strikes == 0 {
            let s = format!("{} cannot counter", d.name);
            text_centered(&s, x + w / 2.0, y, fit(&s, w * 0.95, u * 0.7), GOOD);
        }
    }

    fn heal_preview(&self, x: f32, mut y: f32, w: f32, u: f32, healer: usize, target: usize) {
        let h = &self.b.units[healer];
        let t = &self.b.units[target];
        let amount = h.staff().map(|s| combat::heal_amount(h, &s)).unwrap_or(0).min(t.stats.hp - t.hp);
        text_centered("Heal", x + w / 2.0, y, u * 0.9, ACCENT);
        y += u * 1.5;
        text_centered(&t.name, x + w / 2.0, y, u * 1.1, ALLY);
        y += u * 1.4;
        text_centered(&format!("HP {} > {} / {}", t.hp, t.hp + amount, t.stats.hp), x + w / 2.0, y, u, GOOD);
        y += u * 1.2;
        let s = format!("+{} HP, +{} EXP for {}", amount, combat::HEAL_XP, h.name);
        text_centered(&s, x + w / 2.0, y, super::widgets::shrink_to(&s, w * 0.95, u * 0.7), DIM);
    }

    // ------------------------------------------------------------------- map

    fn draw_pos(&self, i: usize) -> Vec2 {
        let mut v = self.vis_pos[i];
        if !self.fx_started {
            return v;
        }
        match self.fx.front() {
            Some(Fx::Move { unit, path }) if *unit == i && path.len() > 1 => {
                let f = (self.fx_t / STEP_TIME).min((path.len() - 1) as f32);
                let k = (f.floor() as usize).min(path.len() - 1);
                let frac = f - k as f32;
                let a = pv(path[k]);
                let b = pv(path[(k + 1).min(path.len() - 1)]);
                v = a.lerp(b, frac);
            }
            Some(Fx::Strike { by, target, hit, .. }) => {
                if *by == i {
                    let dir = (self.vis_pos[*target] - self.vis_pos[i]).normalize_or_zero();
                    let k = (self.fx_t / 0.25).min(1.0);
                    v += dir * 0.3 * (k * PI).sin();
                }
                if *target == i && *hit && self.fx_t > 0.12 && self.fx_t < 0.4 {
                    v.x += (self.fx_t * 90.0).sin() * 0.06;
                }
            }
            _ => {}
        }
        v
    }

    fn draw_alpha(&self, i: usize) -> f32 {
        if self.fx_started {
            match self.fx.front() {
                Some(Fx::Die { unit }) if *unit == i => {
                    return (1.0 - self.fx_t / 0.7).max(0.0) * if (self.fx_t * 20.0) as i32 % 2 == 0 { 1.0 } else { 0.5 };
                }
                Some(Fx::Spawn { unit }) if *unit == i => return (self.fx_t / 0.5).min(1.0),
                _ => {}
            }
        }
        self.vis_alpha[i]
    }

    /// Range overlay: a translucent fill with a bright edge so every tile reads as a square.
    fn shade(&self, lay: &Layout, p: Pos, c: Color) {
        let r = lay.tile_rect(p.x as f32, p.y as f32);
        draw_rectangle(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, c);
        let e = Color::new((c.r * 0.5 + 0.5).min(1.0), (c.g * 0.5 + 0.5).min(1.0), (c.b * 0.5 + 0.5).min(1.0), (c.a + 0.35).min(0.85));
        let t = (lay.tile * 0.035).max(1.5);
        draw_rectangle_lines(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, t, e);
    }

    fn cursor(&self, lay: &Layout, p: Pos, c: Color) {
        let r = lay.tile_rect(p.x as f32, p.y as f32);
        let pulse = ((self.time * 5.0).sin() * 0.5 + 0.5) * lay.tile * 0.05;
        let t = (lay.tile * 0.08).max(2.0);
        let (x, y, w, h) = (r.x - pulse, r.y - pulse, r.w + pulse * 2.0, r.h + pulse * 2.0);
        let l = w * 0.3;
        let shadow = Color::new(0.0, 0.0, 0.0, 0.5);
        for (cx, cy, sx, sy) in [(x, y, 1.0, 1.0), (x + w, y, -1.0, 1.0), (x, y + h, 1.0, -1.0), (x + w, y + h, -1.0, -1.0)] {
            draw_rectangle(cx.min(cx + l * sx) + 2.0, cy.min(cy + t * sy) + 2.0, l, t, shadow);
            draw_rectangle(cx.min(cx + t * sx) + 2.0, cy.min(cy + l * sy) + 2.0, t, l, shadow);
            draw_rectangle(cx.min(cx + l * sx), cy.min(cy + t * sy), l, t, c);
            draw_rectangle(cx.min(cx + t * sx), cy.min(cy + l * sy), t, l, c);
        }
        // Bouncing pointer above the tile.
        let bounce = ((self.time * 6.0).sin() * 0.5 + 0.5) * r.h * 0.12;
        let (px, py) = (r.x + r.w / 2.0, r.y - r.h * 0.12 - bounce);
        let s = r.w * 0.16;
        draw_triangle(vec2(px - s - 2.0, py - s - 2.0), vec2(px + s + 2.0, py - s - 2.0), vec2(px, py + 2.0), Color::new(0.15, 0.08, 0.02, 1.0));
        draw_triangle(vec2(px - s, py - s), vec2(px + s, py - s), vec2(px, py), c);
        draw_triangle(vec2(px - s * 0.5, py - s * 0.9), vec2(px, py - s * 0.9), vec2(px - s * 0.1, py - s * 0.3), Color::new(1.0, 1.0, 0.85, 0.8));
    }


    /// Behind the map: the whole map stretched over the view, softened and darkened,
    /// so dragging past an edge shows a blurred map instead of black.
    fn draw_backdrop(&self, lay: &Layout) {
        let m = &self.b.map;
        let v = lay.view();
        if self.arena {
            // Beyond the arena: the dim upper stands.
            draw_rectangle(v.x, v.y, v.w, v.h, rgb(38, 24, 15));
            return;
        }
        let (cw, ch) = (v.w / m.width as f32, v.h / m.height as f32);
        // Three offset passes blend the blocks into each other (a cheap blur).
        for (pass, (dx, dy, a)) in [(0.0, 0.0, 1.0), (0.5, 0.35, 0.45), (-0.4, -0.5, 0.35)].into_iter().enumerate() {
            let grow = if pass == 0 { 1.0 } else { 1.6 };
            for y in 0..m.height {
                for x in 0..m.width {
                    let c = mini_color(m.at(Pos::new(x, y)), self.b.biome);
                    let rx = v.x + (x as f32 + dx - (grow - 1.0) / 2.0) * cw;
                    let ry = v.y + (y as f32 + dy - (grow - 1.0) / 2.0) * ch;
                    draw_rectangle(rx, ry, cw * grow + 1.0, ch * grow + 1.0, Color::new(c.r, c.g, c.b, a));
                }
            }
        }
        draw_rectangle(v.x, v.y, v.w, v.h, Color::new(0.03, 0.04, 0.1, 0.55));
    }

    /// Arena look (see `paint_arena`); the crowd cheers harder during a fight.
    fn draw_arena_dressing(&self, lay: &Layout) {
        let won = matches!(self.mode, Mode::Over { victory: true });
        paint_arena(&self.b.map, lay.visible(), |x, y| lay.tile_rect(x as f32, y as f32), self.time, self.combat_pair.is_some() || won);
    }

    fn draw_map(&self, lay: &Layout) {
        gfx::set_biome(self.b.biome);
        self.draw_backdrop(lay);
        let m = &self.b.map;
        let (vx0, vy0, vx1, vy1) = lay.visible();
        gfx::draw_terrain_map(
            m.width,
            m.height,
            (vx0, vy0, vx1, vy1),
            |x, y| m.at(Pos::new(x, y)),
            |x, y| lay.tile_rect(x as f32, y as f32),
            |x, y| {
                let p = Pos::new(x, y);
                self.b.village_at(p).is_some_and(|v| v.visited) || self.b.chest_at(p).is_some_and(|c| c.opened)
            },
            self.time,
        );
        if self.arena {
            self.draw_arena_dressing(lay);
        }
        // Tone the terrain down a touch so the units stand out against busy tile art.
        {
            let a = lay.tile_rect(vx0 as f32, vy0 as f32);
            let b = lay.tile_rect(vx1 as f32, vy1 as f32);
            draw_rectangle(a.x, a.y, b.x + b.w - a.x, b.y + b.h - a.y, Color::new(0.02, 0.03, 0.08, 0.14));
        }
        if let Objective::Seize(p) = self.b.objective {
            let a = 0.5 + 0.5 * (self.time * 3.0).sin();
            let r = lay.tile_rect(p.x as f32, p.y as f32);
            draw_rectangle_lines(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, 3.0, Color::new(1.0, 0.85, 0.3, a));
        }

        // Fog of war
        if let Some(seen) = self.b.visible() {
            for y in vy0..=vy1 {
                for x in vx0..=vx1 {
                    let p = Pos::new(x, y);
                    if !seen.contains(&p) {
                        let r = lay.tile_rect(x as f32, y as f32);
                        draw_rectangle(r.x, r.y, r.w + 1.0, r.h + 1.0, Color::new(0.02, 0.03, 0.08, 0.55));
                    }
                }
            }
        }

        // Where this round's reinforcements will appear.
        if self.b.phase == Phase::Player {
            let turn = self.b.turn;
            let pulse = 0.5 + 0.5 * (self.time * 5.0).sin();
            for (_, u) in self.b.reinforcements.iter().filter(|(t, _)| *t <= turn) {
                let r = lay.tile_rect(u.pos.x as f32, u.pos.y as f32);
                draw_rectangle(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, Color::new(0.9, 0.15, 0.15, 0.18 + 0.2 * pulse));
                draw_rectangle_lines(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, 3.0, Color::new(1.0, 0.3, 0.3, 0.6 + 0.4 * pulse));
                text_centered("!", r.x + r.w / 2.0, r.y + r.h * 0.68, r.h * 0.6, Color::new(1.0, 0.85, 0.85, 0.9));
            }
        }

        if let (Some(d), true) = (&self.danger, self.show_danger) {
            for p in d {
                self.shade(lay, *p, Color::new(0.6, 0.1, 0.5, 0.28));
            }
        }
        if let Some((moves, threat)) = &self.inspect_range {
            for p in threat.difference(moves) {
                self.shade(lay, *p, Color::new(1.0, 0.55, 0.1, 0.32));
            }
            for p in moves {
                self.shade(lay, *p, Color::new(1.0, 0.0, 0.05, 0.5));
            }
        }
        let pulse = (self.time * 4.0).sin() * 0.08;
        match &self.mode {
            Mode::Selected { unit, dests, threat, reach } => {
                let heal = self.b.units[*unit].attack_range().is_none();
                let edge = if heal { Color::new(0.1, 0.9, 0.35, 0.45) } else { Color::new(1.0, 0.0, 0.05, 0.55) };
                for p in threat.difference(dests) {
                    self.shade(lay, *p, edge);
                }
                for p in dests {
                    self.shade(lay, *p, Color::new(0.15, 0.4, 1.0, 0.5 + pulse));
                }
                // Confirm Move: the marked tile and the path to it.
                if let Some(mp) = self.move_pick.filter(|p| dests.contains(p)) {
                    if let Some(path) = reach.path_to(mp) {
                        for step in path.iter().skip(1) {
                            let r = lay.tile_rect(step.x as f32, step.y as f32);
                            draw_circle(r.x + r.w / 2.0, r.y + r.h / 2.0, r.w * 0.11, Color::new(1.0, 0.86, 0.35, 0.95));
                        }
                    }
                    self.cursor(lay, mp, ACCENT);
                }
            }
            Mode::Drop { tiles, .. } => {
                for p in tiles {
                    self.shade(lay, *p, Color::new(0.15, 0.4, 1.0, 0.5 + pulse));
                }
            }
            Mode::Target { targets, chosen, kind, .. } => {
                let c = match kind {
                    TargetKind::Attack => Color::new(1.0, 0.2, 0.2, 0.42 + pulse),
                    TargetKind::Heal => Color::new(0.2, 0.95, 0.4, 0.4 + pulse),
                    TargetKind::Talk => Color::new(0.3, 0.7, 1.0, 0.42 + pulse),
                    TargetKind::Steal => Color::new(1.0, 0.85, 0.2, 0.42 + pulse),
                    TargetKind::Trade => Color::new(0.4, 0.8, 1.0, 0.36 + pulse),
                    TargetKind::Rescue => Color::new(0.3, 0.6, 1.0, 0.42 + pulse),
                };
                for t in targets {
                    self.shade(lay, self.b.units[*t].pos, c);
                }
                if let Some(t) = chosen {
                    self.cursor(lay, self.b.units[*t].pos, ACCENT);
                }
            }
            _ => {}
        }

        let mut order: Vec<usize> = (0..self.vis_pos.len()).collect();
        order.sort_by(|a, b| self.draw_pos(*a).y.partial_cmp(&self.draw_pos(*b).y).unwrap_or(std::cmp::Ordering::Equal));
        for i in order {
            let alpha = self.draw_alpha(i);
            if alpha <= 0.0 || (self.vis_team[i] == Team::Enemy && !self.b.unit_visible(i)) {
                continue;
            }
            let un = &self.b.units[i];
            if un.carried {
                continue;
            }
            let v = self.draw_pos(i);
            if v.x < lay.cam.x - 1.0 || v.y < lay.cam.y - 1.0 || v.x > lay.cam.x + lay.view_tiles().x || v.y > lay.cam.y + lay.view_tiles().y {
                continue;
            }
            let r = lay.tile_rect(v.x, v.y);
            let moving = matches!(self.mode, Mode::Selected { unit, .. } if unit == i);
            let bob = !un.done && (((self.time * if moving { 6.0 } else { 2.0 }) + i as f32 * 0.37) as i32 % 2 == 0);
            let inset = r.w * 0.06;
            // Mid-Transform: the old form until the flash.
            let early = self.fx_started && matches!(self.fx.front(), Some(Fx::Transform { unit }) if *unit == i) && self.fx_t < TRANSFORM_TIME * TRANSFORM_SWAP;
            let mut lk = if early {
                let mut before = un.clone();
                before.dragon_turns = 0;
                UnitLook::of(&before)
            } else {
                UnitLook::of(un)
            };
            lk.team = self.vis_team[i];
            // Units keep their standing (idle) animation while they glide along a move path;
            // `walking` only turns them to face the way they go.
            let walking = self.fx_started && matches!(self.fx.front(), Some(Fx::Move { unit, .. }) if *unit == i);
            let pose = crate::ui::sprites::Pose::Idle;
            let face_left = lk.team == Team::Enemy || (walking && matches!(self.fx.front(), Some(Fx::Move { path, .. }) if path.len() >= 2 && {
                let step = ((self.fx_t / STEP_TIME) as usize).min(path.len() - 2);
                path[step + 1].x < path[step].x
            }));
            // Team ring at the feet: blue ours, red enemy, green ally - readable at a glance.
            {
                let tc = match lk.team {
                    Team::Player => rgb(70, 140, 255),
                    Team::Enemy => rgb(235, 60, 60),
                    Team::Ally => rgb(80, 210, 110),
                };
                let fade = if un.done { 0.35 } else { 1.0 } * alpha;
                let (fx, fy) = (r.x + r.w / 2.0, r.y + r.h * 0.86);
                draw_ellipse(fx, fy, r.w * 0.36, r.h * 0.11, 0.0, Color::new(0.0, 0.0, 0.0, 0.35 * fade));
                let ring = Color::new(tc.r, tc.g, tc.b, 0.9 * fade);
                let thick = (r.w * 0.045).max(2.0);
                if super::settings::get().team_shapes {
                    // Settings > Team Shapes: a shape per team as well as a colour (circle
                    // ours, diamond enemy, square ally), plus the same shape as a badge.
                    team_shape(lk.team, fx, fy, r.w * 0.36, r.h * 0.12, thick, ring);
                    let bs = (r.w * 0.13).max(5.0);
                    let (bx, by) = (r.x + r.w - bs * 1.1, r.y + r.h * 0.62);
                    team_badge(lk.team, bx, by, bs, fade);
                } else {
                    draw_ellipse_lines(fx, fy, r.w * 0.34, r.h * 0.1, 0.0, thick, ring);
                }
            }
            gfx::draw_unit_posed(lk, r.x + inset, r.y + inset * 1.5, r.w - inset * 2.0, un.done, alpha, bob, face_left, pose);
            // Marker icons in the tile's top-left corner: a crown for the lord, a red "!"
            // for a boss, a speech bubble for someone who can be talked to.
            if un.is_boss || un.is_lord || un.talk {
                let ms = (r.w * 0.34).max(12.0);
                let (mx, my) = (r.x + r.w * 0.01, r.y + r.h * 0.0);
                let bob_y = (self.time * 3.0 + i as f32).sin() * r.h * 0.02;
                let tint = Color::new(1.0, 1.0, 1.0, alpha);
                if un.talk && !un.is_lord {
                    // Speech bubble: white rounded box with a tail and three dots.
                    let (bw, bh) = (ms, ms * 0.72);
                    let (bx, by) = (mx, my + bob_y);
                    draw_rectangle(bx - 1.5, by - 1.5, bw + 3.0, bh + 3.0, Color::new(0.05, 0.05, 0.1, alpha));
                    draw_rectangle(bx, by, bw, bh, Color::new(1.0, 1.0, 1.0, alpha));
                    draw_triangle(vec2(bx + bw * 0.2, by + bh), vec2(bx + bw * 0.45, by + bh), vec2(bx + bw * 0.18, by + bh * 1.35), Color::new(1.0, 1.0, 1.0, alpha));
                    for d in 0..3 {
                        draw_circle(bx + bw * (0.27 + d as f32 * 0.23), by + bh * 0.5, bw * 0.07, Color::new(0.2, 0.55, 0.25, alpha));
                    }
                } else {
                    let name = if un.is_boss { "warning" } else { "crown" };
                    if !crate::ui::sprites::draw_ui_icon(name, mx, my + bob_y, ms, tint) {
                        let c = if un.is_boss { ACCENT } else { rgb(120, 200, 255) };
                        draw_rectangle(r.x + r.w * 0.06, r.y + r.h * 0.06, r.w * 0.12, r.w * 0.12, Color::new(c.r, c.g, c.b, alpha));
                    }
                }
            }
            let bw = r.w * 0.8;
            hp_bar(r.x + (r.w - bw) / 2.0, r.y + r.h - r.h * 0.1, bw, (r.h * 0.09).max(3.0), self.vis_hp[i], self.shown_max_hp(i));
            if un.carrying.is_some() {
                // Carry badge: a small blue shield with a plus.
                let (bx, by, bs) = (r.x + r.w * 0.68, r.y + r.h * 0.04, r.w * 0.26);
                draw_rectangle(bx - 1.0, by - 1.0, bs + 2.0, bs + 2.0, Color::new(0.05, 0.08, 0.2, alpha));
                draw_rectangle(bx, by, bs, bs, Color::new(0.25, 0.5, 1.0, alpha));
                draw_rectangle(bx + bs * 0.4, by + bs * 0.15, bs * 0.2, bs * 0.7, Color::new(1.0, 1.0, 1.0, alpha));
                draw_rectangle(bx + bs * 0.15, by + bs * 0.4, bs * 0.7, bs * 0.2, Color::new(1.0, 1.0, 1.0, alpha));
            }
        }

        match &self.mode {
            Mode::Menu { unit, .. } => {
                if self.fx.is_empty() {
                    self.cursor(lay, self.b.units[*unit].pos, ACCENT)
                }
            }
            Mode::Selected { unit, .. } | Mode::Items { unit, .. } => self.cursor(lay, self.b.units[*unit].pos, ACCENT),
            Mode::Idle => {
                if let Some(p) = self.inspect {
                    self.cursor(lay, p, INK);
                }
            }
            _ => {}
        }

        for f in &self.floats {
            let r = lay.tile_rect(f.pos.x, f.pos.y - f.t * 0.6);
            let mut c = f.color;
            c.a = (1.0 - f.t).clamp(0.0, 1.0);
            text_centered(&f.text, r.x + r.w / 2.0, r.y + r.h * 0.2, lay.tile * 0.42, c);
        }

        // Hide anything scrolled outside the viewport.
        let bg = rgb(16, 16, 30);
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, lay.oy, bg);
        draw_rectangle(0.0, lay.oy + lay.map_h, sw, sh, bg);
        draw_rectangle(0.0, 0.0, lay.ox, sh, bg);
        draw_rectangle(lay.ox + lay.map_w, 0.0, sw, sh, bg);
        if lay.scrollable() {
            // Scroll position indicators.
            let v = lay.view_tiles();
            let bw = lay.map_w * (v.x / lay.cols as f32).min(1.0);
            let bx = lay.ox + lay.map_w * (lay.cam.x / lay.cols as f32);
            draw_rectangle(bx, lay.oy + lay.map_h - 4.0, bw, 4.0, Color::new(1.0, 1.0, 1.0, 0.35));
            let bh = lay.map_h * (v.y / lay.rows as f32).min(1.0);
            let by = lay.oy + lay.map_h * (lay.cam.y / lay.rows as f32);
            draw_rectangle(lay.ox + lay.map_w - 4.0, by, 4.0, bh, Color::new(1.0, 1.0, 1.0, 0.35));
        }
    }

    // -------------------------------------------------------------- overlays

    fn draw_overlays(&self, lay: &Layout) {
        let u = lay.u;
        let map = Rect::new(lay.ox, lay.oy, lay.map_w, lay.map_h);

        if self.scene.is_some() {
            self.draw_scene();
            return;
        }
        if let Some((a, d)) = self.combat_pair {
            let w = map.w * 0.8;
            let h = u * 3.4;
            let r = Rect::new(map.x + (map.w - w) / 2.0, map.y + u * 0.5, w, h);
            frame(r);
            for (k, id) in [a, d].into_iter().enumerate() {
                let un = &self.b.units[id];
                let x = r.x + u + k as f32 * (w / 2.0);
                let bw = w / 2.0 - u * 2.0;
                text(&un.name, x, r.y + u * 1.4, u, team_ink(self.vis_team[id]));
                text_right(&format!("{}", self.vis_hp[id]), x + bw, r.y + u * 1.4, u, INK);
                hp_bar(x, r.y + u * 2.0, bw, u * 0.6, self.vis_hp[id], self.shown_max_hp(id));
            }
            text_centered("vs", r.x + w / 2.0, r.y + u * 1.4, u * 0.8, DIM);
        }

        if !self.fx_started {
            return;
        }
        // Hand-made map effects on the unit's tile.
        {
            let on_tile = |unit: usize, name: &str, p: f32, scale: f32| {
                let r = lay.tile_rect(self.vis_pos[unit].x, self.vis_pos[unit].y);
                crate::ui::sprites::draw_fx(name, p, r.x + r.w / 2.0, r.y + r.h * 0.45, r.w * scale, false, 1.0);
            };
            match self.fx.front() {
                Some(Fx::Heal { target, .. }) => on_tile(*target, "heal", self.fx_t / 0.8, 1.6),
                Some(Fx::Die { unit }) => on_tile(*unit, "defeat", self.fx_t / 0.7, 1.5),
                Some(Fx::Spawn { unit }) => on_tile(*unit, "arrival", self.fx_t / 0.5, 1.6),
                Some(Fx::LevelUp { unit, .. }) => on_tile(*unit, "levelup", (self.fx_t / 1.2).fract(), 1.8),
                Some(Fx::Transform { unit }) => {
                    let r = lay.tile_rect(self.vis_pos[*unit].x, self.vis_pos[*unit].y);
                    draw_transform(r, self.fx_t / TRANSFORM_TIME, self.time);
                }
                _ => {}
            }
        }
        match self.fx.front() {
            Some(Fx::Card { top, title, sub }) => {
                let (sw, sh) = (screen_width(), screen_height());
                let k = self.fx_t / 2.8;
                let a = (k * 5.0).min(1.0).min((1.0 - k) * 5.0).clamp(0.0, 1.0);
                draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.02, 0.06, 0.78 * a));
                let cy = sh * 0.45;
                // Fixed size: the card only fades in and out.
                let lw = sw * 0.55;
                let gold = Color::new(0.93, 0.76, 0.3, a);
                draw_rectangle(sw / 2.0 - lw / 2.0, cy + u * 1.0, lw, 3.0, gold);
                draw_rectangle(sw / 2.0 - lw / 2.0, cy - u * 3.4, lw, 3.0, gold);
                for (dx, sx) in [(-1.0, sw / 2.0 - lw / 2.0), (1.0, sw / 2.0 + lw / 2.0)] {
                    draw_poly(sx + dx * 6.0, cy + u * 1.0 + 1.5, 4, 7.0, 45.0, gold);
                    draw_poly(sx + dx * 6.0, cy - u * 3.4 + 1.5, 4, 7.0, 45.0, gold);
                }
                text_centered(top, sw / 2.0, cy - u * 2.0, u * 0.9, Color::new(0.85, 0.85, 0.95, a));
                let mut size = u * 2.0;
                while size > u && text_w(title, size) > lw - u * 2.0 {
                    size -= 2.0;
                }
                text_outlined(title, sw / 2.0, cy + u * 0.2, size, Color::new(1.0, 0.86, 0.45, a));
                text_centered(sub, sw / 2.0, cy + u * 2.6, u * 0.85, Color::new(0.92, 0.92, 0.96, a));
            }
            Some(Fx::Banner { text: t, color }) => {
                let k = self.fx_t / 1.3;
                let a = (k * 6.0).min(1.0).min((1.0 - k) * 6.0).clamp(0.0, 1.0);
                let h = u * 3.2;
                let y = map.y + map.h / 2.0 - h / 2.0;
                let slide = (1.0 - (k * 5.0).min(1.0)) * map.w * 0.2;
                draw_rectangle(map.x, y, map.w, h, Color::new(0.05, 0.05, 0.1, 0.85 * a));
                draw_rectangle(map.x, y, map.w, 3.0, Color::new(color.r, color.g, color.b, a));
                draw_rectangle(map.x, y + h - 3.0, map.w, 3.0, Color::new(color.r, color.g, color.b, a));
                let mut c = *color;
                c.a = a;
                let size = (u * 1.9).min(map.w * 0.9 / (t.len() as f32 * 0.55).max(1.0));
                text_centered(t, map.x + map.w / 2.0 + slide, y + h / 2.0 + size * 0.33, size, c);
            }
            Some(Fx::Notice { text: t, color }) => {
                let a = (self.fx_t * 6.0).min(1.0).min((1.2 - self.fx_t) * 6.0).clamp(0.0, 1.0);
                let w = (text_w(t, u) + u * 2.0).min(map.w);
                let r = Rect::new(map.x + (map.w - w) / 2.0, map.y + map.h * 0.18, w, u * 2.0);
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.08, 0.08, 0.16, 0.9 * a));
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(color.r, color.g, color.b, a));
                let mut c = *color;
                c.a = a;
                text_centered(t, r.x + w / 2.0, r.y + u * 1.35, u, c);
            }
            Some(Fx::Xp { unit, from, gained }) => {
                let un = &self.b.units[*unit];
                let w = map.w * 0.5;
                let h = u * 3.0;
                let r = Rect::new(map.x + (map.w - w) / 2.0, map.y + map.h - h - u, w, h);
                frame(r);
                let k = (self.fx_t / 0.8).min(1.0);
                let shown = (*from as f32 + *gained as f32 * k).min(100.0);
                text(&format!("{}  +{} EXP", un.name, gained), r.x + u, r.y + u * 1.3, u * 0.9, INK);
                let bx = r.x + u;
                let bw = w - u * 2.0;
                draw_rectangle(bx, r.y + u * 1.8, bw, u * 0.6, rgb(20, 20, 24));
                draw_rectangle(bx + 1.0, r.y + u * 1.8 + 1.0, (bw - 2.0) * shown / 100.0, u * 0.6 - 2.0, ACCENT);
            }
            Some(Fx::LevelUp { unit, lv }) => {
                let un = &self.b.units[*unit];
                let sub = format!("{}  {}  Lv {}", un.name, un.class.name(), lv.new_level);
                stat_popup(map, u, "LEVEL UP!", &sub, un.pow_label(), lv.gains.to_array(), lv.after.to_array(), self.fx_t);
            }
            Some(Fx::Promote { unit, p }) => {
                let un = &self.b.units[*unit];
                let sub = format!("{}: {} > {}", un.name, p.from.name(), p.to.name());
                stat_popup(map, u, "PROMOTION!", &sub, un.pow_label(), p.gains.to_array(), un.stats.to_array(), self.fx_t);
            }
            Some(Fx::Say { speaker, text: t }) => {
                let look = self.b.units.iter().find(|u| !speaker.is_empty() && u.name == *speaker).map(UnitLook::of);
                dialogue_box(map, u, speaker, t, look, self.fx_t);
            }
            _ => {}
        }
    }

    /// Close-up side view of the current fight. Player units stand on the right.
    fn draw_scene(&self) {
        let Some(sc) = &self.scene else { return };
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        let t = self.time;
        // Arena bouts are fought in the arena hall, not in the open (its floor is sand).
        let indoor = self.arena || matches!(sc.terrain, Terrain::Floor | Terrain::Pillar | Terrain::Throne | Terrain::Gate | Terrain::Wall);

        // Current strike, if any, and its progress (0..1 over the strike).
        let strike = match self.fx.front() {
            Some(Fx::Strike { by, target, hit, crit, damage, hp_after, .. }) if self.fx_started => Some((*by, *target, *hit, *crit, *damage, *hp_after)),
            _ => None,
        };
        let dur = self.fx_duration().unwrap_or(SCENE_STRIKE).max(0.01);
        let k = (self.fx_t / dur).clamp(0.0, 1.0);
        let impact = SCENE_IMPACT / SCENE_STRIKE;
        let crit_flash = matches!(strike, Some((.., true, _, _))) && strike.is_some_and(|s| s.2) && k > impact && k < impact + 0.18;
        let hit_now = strike.is_some_and(|s| s.2) && k > impact && k < impact + 0.15;
        let shake = if crit_flash {
            ((t * 70.0).sin() * u * 0.5, (t * 53.0).cos() * u * 0.4)
        } else if hit_now {
            ((t * 80.0).sin() * u * 0.15, (t * 61.0).cos() * u * 0.1)
        } else {
            (0.0, 0.0)
        };
        let biome = self.b.biome;

        // Backdrop: a hand-painted scene for the region when there is one (ground included),
        // otherwise the one drawn in code below.
        let painted = {
            use crate::logic::terrain::Biome;
            let name = if indoor { "fight_castle" } else { match biome {
                Biome::Meadow => "fight_meadow",
                Biome::Autumn => "fight_autumn",
                Biome::Snow => "fight_snow",
                Biome::Marsh => "fight_marsh",
                Biome::Ash => "fight_ash",
                Biome::Desert => "fight_desert",
            } };
            crate::ui::portraits::draw_background_at_horizon(name, 0.6, (h * 0.6).floor())
        };
        if painted {
        } else if indoor {
            // Castle hall: stone blocks, arched windows with light, banners, torches.
            gradient(Rect::new(0.0, 0.0, w, h * 0.62), rgb(54, 52, 70), rgb(36, 34, 48));
            let bh = (h * 0.045).floor();
            let mut row = 0;
            let mut yy = 0.0;
            while yy < h * 0.62 {
                let bw = bh * 2.2;
                let off = if row % 2 == 0 { 0.0 } else { bw / 2.0 };
                let mut xx = -off;
                while xx < w {
                    draw_rectangle_lines(xx, yy, bw, bh, 1.5, Color::new(0.1, 0.1, 0.14, 0.6));
                    xx += bw;
                }
                yy += bh;
                row += 1;
            }
            for k in 0..3 {
                let wx = w * (0.2 + k as f32 * 0.3);
                let ww = w * 0.07;
                let (wy, wh) = (h * 0.1, h * 0.28);
                draw_rectangle(wx - ww / 2.0, wy, ww, wh, rgb(120, 150, 210));
                draw_circle(wx, wy, ww / 2.0, rgb(120, 150, 210));
                draw_rectangle(wx - 2.0, wy - ww / 2.0, 4.0, wh + ww / 2.0, rgb(40, 38, 52));
                draw_rectangle(wx - ww / 2.0, wy + wh * 0.45, ww, 4.0, rgb(40, 38, 52));
                // light beam onto the floor
                draw_triangle(vec2(wx - ww / 2.0, wy + wh), vec2(wx + ww / 2.0, wy + wh), vec2(wx + ww * 1.6, h * 0.62), Color::new(0.8, 0.85, 1.0, 0.08));
                draw_triangle(vec2(wx - ww / 2.0, wy + wh), vec2(wx + ww * 1.6, h * 0.62), vec2(wx + ww * 0.2, h * 0.62), Color::new(0.8, 0.85, 1.0, 0.08));
            }
            for k in 0..2 {
                let bx = w * (0.35 + k as f32 * 0.3) - u * 0.8;
                let c = if k == 0 { rgb(150, 30, 40) } else { rgb(40, 60, 150) };
                draw_rectangle(bx, h * 0.06, u * 1.6, h * 0.24, c);
                draw_triangle(vec2(bx, h * 0.3), vec2(bx + u * 1.6, h * 0.3), vec2(bx + u * 0.8, h * 0.34), c);
                draw_rectangle(bx + u * 0.6, h * 0.12, u * 0.4, h * 0.1, rgb(230, 190, 80));
            }
            for k in 0..4 {
                let tx = w * (0.05 + k as f32 * 0.3);
                let fl = (t * 9.0 + k as f32).sin() * 0.5 + 0.5;
                draw_circle(tx, h * 0.3, u * (1.8 + fl * 0.3), Color::new(1.0, 0.55, 0.2, 0.12));
                draw_rectangle(tx - 2.0, h * 0.3, 4.0, u * 1.0, rgb(70, 50, 30));
                draw_circle(tx, h * 0.29, u * 0.35, rgb(255, 150, 50));
            }
        } else {
            use crate::logic::terrain::Biome;
            let (sky_t, sky_b, cloud, hill_far, hill_near) = match biome {
                Biome::Meadow => (rgb(92, 150, 236), rgb(186, 220, 250), Color::new(1.0, 1.0, 1.0, 0.85), rgb(110, 160, 120), rgb(84, 140, 90)),
                Biome::Autumn => (rgb(120, 140, 210), rgb(250, 200, 150), Color::new(1.0, 0.95, 0.9, 0.8), rgb(170, 120, 70), rgb(176, 96, 48)),
                Biome::Snow => (rgb(150, 170, 200), rgb(220, 230, 244), Color::new(0.95, 0.97, 1.0, 0.9), rgb(200, 212, 230), rgb(236, 242, 250)),
                Biome::Desert => (rgb(96, 160, 230), rgb(250, 226, 170), Color::new(1.0, 1.0, 1.0, 0.5), rgb(222, 176, 110), rgb(236, 196, 126)),
                Biome::Marsh => (rgb(110, 136, 150), rgb(176, 192, 180), Color::new(0.85, 0.9, 0.88, 0.7), rgb(90, 118, 96), rgb(66, 100, 74)),
                Biome::Ash => (rgb(46, 30, 34), rgb(150, 66, 40), Color::new(0.3, 0.25, 0.25, 0.7), rgb(70, 54, 54), rgb(48, 38, 40)),
            };
            gradient(Rect::new(0.0, 0.0, w, h * 0.62), sky_t, sky_b);
            if biome == Biome::Ash {
                draw_circle(w * 0.75, h * 0.42, h * 0.16, Color::new(1.0, 0.45, 0.15, 0.25));
            } else if biome == Biome::Desert {
                draw_circle(w * 0.8, h * 0.14, h * 0.07, Color::new(1.0, 0.95, 0.7, 0.9));
            }
            for (cx, cy, r) in [(0.2, 0.15, 0.06), (0.27, 0.13, 0.045), (0.7, 0.2, 0.05), (0.78, 0.18, 0.07)] {
                let drift = ((t * 0.01 + cx) % 1.2 - 0.1) * w;
                draw_circle(drift, h * cy, h * r, cloud);
                draw_circle(drift + h * r * 0.9, h * cy + h * r * 0.2, h * r * 0.7, cloud);
            }
            for x in 0..12 {
                let px = w * x as f32 / 10.0 - (t * 4.0) % (w / 10.0);
                draw_circle(px, h * 0.6, h * 0.14, hill_far);
            }
            // Region scenery between the hill layers.
            match biome {
                Biome::Snow => {
                    for k in 0..9 {
                        let px = w * (k as f32 + 0.3) / 8.5;
                        let ph = h * (0.12 + (k % 3) as f32 * 0.03);
                        let base = h * 0.6;
                        draw_triangle(vec2(px - ph * 0.3, base), vec2(px + ph * 0.3, base), vec2(px, base - ph), rgb(40, 86, 72));
                        draw_triangle(vec2(px - ph * 0.18, base - ph * 0.5), vec2(px + ph * 0.18, base - ph * 0.5), vec2(px, base - ph), rgb(236, 242, 250));
                    }
                }
                Biome::Desert => {
                    for k in 0..4 {
                        let px = w * (0.12 + k as f32 * 0.26);
                        let ch = h * (0.16 + (k % 2) as f32 * 0.06);
                        draw_rectangle(px, h * 0.6 - ch, u * 1.1, ch, rgb(210, 168, 110));
                        draw_rectangle(px - u * 0.25, h * 0.6 - ch, u * 1.6, u * 0.4, rgb(196, 152, 96));
                        if k % 2 == 1 {
                            draw_rectangle(px - u * 2.0, h * 0.6 - ch - u * 0.4, u * 4.0, u * 0.4, rgb(196, 152, 96));
                        }
                    }
                }
                Biome::Ash => {
                    let (vx, vy) = (w * 0.3, h * 0.6);
                    draw_triangle(vec2(vx - h * 0.25, vy), vec2(vx + h * 0.25, vy), vec2(vx - h * 0.04, vy - h * 0.26), rgb(60, 40, 42));
                    draw_triangle(vec2(vx - h * 0.04, vy - h * 0.26), vec2(vx + h * 0.06, vy - h * 0.26), vec2(vx + h * 0.25, vy), rgb(60, 40, 42));
                    draw_rectangle(vx - h * 0.04, vy - h * 0.265, h * 0.1, h * 0.01, rgb(250, 120, 40));
                    for k in 0..5 {
                        let p = (t * 0.15 + k as f32 * 0.2) % 1.0;
                        draw_circle(vx + p * h * 0.08, vy - h * 0.28 - p * h * 0.25, h * (0.03 + p * 0.05), Color::new(0.25, 0.22, 0.22, 0.5 * (1.0 - p)));
                    }
                }
                Biome::Autumn => {
                    for k in 0..8 {
                        let px = w * (k as f32 + 0.5) / 8.0;
                        let c = [rgb(214, 124, 46), rgb(190, 70, 42), rgb(226, 178, 66)][k % 3];
                        draw_rectangle(px - 3.0, h * 0.54, 6.0, h * 0.07, rgb(90, 58, 36));
                        draw_circle(px, h * 0.52, h * 0.05, c);
                    }
                }
                Biome::Marsh => {
                    for k in 0..20 {
                        let px = w * k as f32 / 19.0;
                        draw_line(px, h * 0.62, px + 3.0, h * (0.55 + (k % 3) as f32 * 0.01), 2.0, rgb(70, 96, 60));
                    }
                    let drift = (t * 8.0) % w;
                    draw_rectangle(0.0, h * 0.5, w, h * 0.06, Color::new(0.85, 0.9, 0.88, 0.18));
                    draw_circle(drift, h * 0.53, h * 0.06, Color::new(0.9, 0.95, 0.92, 0.15));
                }
                Biome::Meadow => {}
            }
            for x in 0..9 {
                let px = w * x as f32 / 7.0 + w * 0.05;
                draw_circle(px, h * 0.68, h * 0.12, hill_near);
            }
        }
        let gt = (h * 0.13).floor();
        let gy = (h * 0.6).floor();
        let cols = (w / gt).ceil() as i32 + 1;
        if !painted {
            for row in 0..4 {
                for c in 0..cols {
                    gfx::draw_terrain(sc.terrain, c as f32 * gt, gy + row as f32 * gt, gt, c, row, t, false);
                }
            }
            draw_rectangle(0.0, gy, w, h * 0.02, Color::new(0.0, 0.0, 0.0, 0.18));
        }
        if !indoor {
            use crate::logic::terrain::Biome;
            let (n, c, speed, size_p) = match biome {
                Biome::Snow => (70, Color::new(1.0, 1.0, 1.0, 0.9), 0.06, 0.006),
                Biome::Ash => (60, Color::new(1.0, 0.5, 0.2, 0.8), -0.03, 0.004),
                Biome::Autumn => (24, Color::new(0.85, 0.4, 0.15, 0.9), 0.04, 0.008),
                Biome::Desert => (30, Color::new(1.0, 0.9, 0.7, 0.5), 0.01, 0.003),
                _ => (0, WHITE, 0.0, 0.0),
            };
            for i in 0..n {
                let fx = ((i * 7919) % 1000) as f32 / 1000.0;
                let fy = ((i * 104_729) % 1000) as f32 / 1000.0;
                let y = (fy + t * speed * (1.0 + (i % 3) as f32 * 0.3)).rem_euclid(1.0) * h * 0.75;
                let x = (fx * w + (t * 0.7 + i as f32).sin() * u * 0.8).rem_euclid(w);
                draw_circle(x, y, h * size_p * (1.0 + (i % 2) as f32 * 0.5), c);
            }
        }

        // Fighters: player side on the right.
        let (left_id, right_id) = if self.b.units[sc.a].team != Team::Enemy { (sc.d, sc.a) } else { (sc.a, sc.d) };
        let size = (h * 0.36).floor();
        let base_y = gy - size * 0.92;
        let home = |id: usize| if id == right_id { w * 0.66 } else { w * 0.34 - size };
        let mut xs = [(left_id, home(left_id)), (right_id, home(right_id))];
        // A fighter already brought to 0 HP stays gone for the rest of the scene.
        let mut alphas = [left_id, right_id].map(|id| if self.vis_hp[id] <= 0 { 0.0f32 } else { 1.0 });
        // Flying shot: position, weapon kind, and heading (radians, for the arrow's arc).
        let mut projectile: Option<(f32, f32, WeaponKind, f32)> = None;
        // Dragon breath: (attacker, target, how far the flame has reached, how far its tail
        // has left the mouth, critical) - a stream of fire from the mouth, not a ball.
        let mut breath: Option<(usize, usize, f32, f32, bool)> = None;
        if let Some((by, target, hit, crit, _dmg, hp_after)) = strike {
            let dir = if by == right_id { -1.0 } else { 1.0 };
            let kind = self.fight_weapon(by).map(|w| w.kind).unwrap_or(WeaponKind::Sword);
            // Bows, tomes, the ballista and dragon breath (range 2) fly across the gap.
            let ranged = matches!(kind, WeaponKind::Bow | WeaponKind::Magic | WeaponKind::Siege) || (kind == WeaponKind::Dragon && self.fight_weapon(by).is_some_and(|w| w.max_range > 1));
            let gap = (home(right_id) - home(left_id)) - size * 0.55;
            for (id, x) in xs.iter_mut() {
                if *id == by && !ranged {
                    let lunge = if k < impact {
                        (k / impact).powf(2.0)
                    } else if k < impact + 0.12 {
                        1.0
                    } else {
                        (1.0 - (k - impact - 0.12) / (1.0 - impact - 0.12)).max(0.0)
                    };
                    *x += dir * gap * lunge;
                }
                if *id == by && ranged && k < impact {
                    *x -= dir * u * 0.5 * (k / impact * PI).sin();
                }
                if *id == target && k > impact {
                    let after = (k - impact) / (1.0 - impact);
                    if hit {
                        *x += dir * (after * 30.0).sin() * u * 0.35 * (1.0 - after);
                    } else {
                        *x += dir * u * 2.5 * (after * PI).sin();
                    }
                }
            }
            let breathing = kind == WeaponKind::Dragon && ranged;
            if breathing {
                // From the open-mouth frame of the attack until just after the hit.
                let start = (impact + 0.25) / 3.0 - 0.03;
                let end = impact + 0.14;
                if k > start && k < end {
                    breath = Some((by, target, ((k - start) / (impact - start)).min(1.0), ((k - impact) / (end - impact)).max(0.0), crit));
                }
            }
            if ranged && !breathing && k > impact * 0.35 && k < impact {
                let p = (k - impact * 0.35) / (impact * 0.65);
                let from = home(by) + size * 0.5;
                let to = home(target) + size * 0.5;
                let arc = if kind == WeaponKind::Bow { size * 0.35 } else { 0.0 };
                let lift = (p * PI).sin() * arc;
                // Heading along the arc: up on the way out, down on the way in.
                let heading = (-(p * PI).cos() * PI * arc).atan2(to - from);
                projectile = Some((from + (to - from) * p, base_y + size * 0.45 - lift, kind, heading));
            }
            if hp_after == 0 && k > impact {
                let i = if target == left_id { 0 } else { 1 };
                alphas[i] = (1.0 - (k - impact) / (1.0 - impact) * 1.2).max(0.0);
            }
        }
        for (slot, (id, x)) in xs.iter().enumerate() {
            let un = &self.b.units[*id];
            let mut lk = UnitLook::of(un);
            // The weapon it fought with, even if that broke during the fight.
            if let Some(fw) = self.fight_weapon(*id) {
                lk.weapon = fw.kind;
            }
            lk.team = self.vis_team[*id];
            let bob = ((t * 2.5) as i32 + slot as i32) % 2 == 0;
            let sink = (1.0 - alphas[slot]) * size * 0.25;
            if let Some((by, _, _, true, _, _)) = strike {
                if by == *id && k < impact {
                    let p = (t * 18.0).sin().abs();
                    draw_circle(x + size * 0.5, base_y + size * 0.5, size * (0.45 + p * 0.08), Color::new(1.0, 0.85, 0.3, 0.18 + p * 0.12));
                }
            }
            if let Some((by, ..)) = strike {
                if by == *id && k > 0.05 && k < impact {
                    let a = 1.0 - k / impact;
                    for d in 0..4 {
                        let dx = (d as f32 - 1.5) * size * 0.12;
                        draw_circle(x + size * 0.5 + dx, gy - size * 0.02, size * (0.05 + (1.0 - a) * 0.05), Color::new(0.85, 0.8, 0.7, 0.35 * a));
                    }
                }
            }
            // Hand-made sprites swing on the strike and flinch when struck.
            let pose = match strike {
                Some((by, _, _, true, ..)) if by == *id && k < impact + 0.25 => crate::ui::sprites::Pose::Crit((k / (impact + 0.25)).min(0.999)),
                Some((by, ..)) if by == *id && k < impact + 0.25 => crate::ui::sprites::Pose::Attack((k / (impact + 0.25)).min(0.999)),
                Some((_, target, true, ..)) if target == *id && k > impact && k < impact + 0.35 => crate::ui::sprites::Pose::Hit,
                _ => crate::ui::sprites::Pose::Idle,
            };
            gfx::draw_unit_posed(lk, x + shake.0, base_y + shake.1 + sink, size, false, alphas[slot], bob, *id == right_id, pose);
            if let Some((_, target, true, _, _, _)) = strike {
                if target == *id && k > impact && k < impact + 0.1 && ((t * 40.0) as i32) % 2 == 0 {
                    draw_rectangle(x + size * 0.2, base_y + size * 0.1, size * 0.6, size * 0.85, Color::new(1.0, 0.2, 0.2, 0.25));
                }
            }
        }

        // Projectiles and impact effects
        if let Some((by, target, head, tail, crit)) = breath {
            let bx = xs.iter().find(|(id, _)| *id == by).map(|(_, x)| *x).unwrap_or(0.0) + shake.0;
            let tx = xs.iter().find(|(id, _)| *id == target).map(|(_, x)| *x).unwrap_or(0.0) + size * 0.5;
            let mouth = breath_mouth(bx, base_y + shake.1, size, by == right_id, crit);
            draw_breath(mouth, vec2(tx, base_y + size * 0.45), head, tail, t, size, crit);
        }
        if let Some((px, py, kind, heading)) = projectile {
            let dir = if heading.cos() >= 0.0 { 1.0 } else { -1.0 };
            match kind {
                WeaponKind::Bow => draw_arrow(px, py, heading, size),
                WeaponKind::Siege => {
                    // A ballista bolt: longer, thicker, with a broad head and fins.
                    draw_line(px - dir * u * 3.2, py, px, py, 6.0, rgb(110, 72, 36));
                    for k in [-1.0, 1.0] {
                        draw_triangle(vec2(px - dir * u * 3.2, py), vec2(px - dir * u * 2.6, py), vec2(px - dir * u * 3.4, py + k * u * 0.45), rgb(200, 190, 170));
                    }
                    draw_triangle(vec2(px + dir * u * 1.0, py), vec2(px, py - u * 0.5), vec2(px, py + u * 0.5), rgb(220, 224, 236));
                }
                _ => {
                    let el = strike.and_then(|s| self.fight_weapon(s.0)).map(|w| w.element).unwrap_or(Element::Fire);
                    draw_spell_bolt(el, px, py, dir, t, size);
                }
            }
        }
        if let Some((by, target, hit, crit, dmg, _)) = strike {
            let tx = xs.iter().find(|(id, _)| *id == target).map(|(_, x)| *x).unwrap_or(0.0) + size * 0.5;
            let ty = base_y + size * 0.45;
            // Hand-made hit effects: a slash, thrust, chop or arrow burst on the target,
            // and a golden flash on critical hits.
            let kind = self.fight_weapon(by).map(|w| w.kind).unwrap_or(WeaponKind::Sword);
            let art_hit = match kind {
                WeaponKind::Sword => Some("slash"),
                WeaponKind::Lance => Some("thrust"),
                WeaponKind::Axe => Some("chop"),
                WeaponKind::Fist => Some("punch"),
                // Claws in human form, fire breath as a dragon.
                WeaponKind::Dragon => Some(if self.fight_weapon(by).is_some_and(|w| w.max_range > 1) { "fire" } else { "claw" }),
                WeaponKind::Siege => Some("blast"),
                WeaponKind::Bow => Some("arrow_hit"),
                WeaponKind::Magic => Some(match self.fight_weapon(by).map(|w| w.element) {
                    Some(Element::Thunder) => "thunder",
                    Some(Element::Wind) => "wind",
                    Some(Element::Light) => "light",
                    Some(Element::Dark) => "dark",
                    _ => "fire",
                }),
                _ => None,
            };
            let hit_len = 0.32;
            let mut art_drawn = false;
            if hit && k > impact - 0.04 && k < impact + hit_len {
                let p = (k - (impact - 0.04)) / (hit_len + 0.04);
                let flip = tx < w / 2.0;
                if let Some(name) = art_hit {
                    let s = if kind == WeaponKind::Magic { size * 1.3 } else { size * 1.1 };
                    art_drawn = crate::ui::sprites::draw_fx(name, p, tx, ty, s, flip, 1.0);
                }
                if crit {
                    crate::ui::sprites::draw_fx("crit", p, tx, ty, size * 1.4, flip, 1.0);
                }
            }
            if k > impact && k < impact + 0.2 && hit && !art_drawn {
                let a = 1.0 - (k - impact) / 0.2;
                if kind == WeaponKind::Magic {
                    let el = self.fight_weapon(by).map(|w| w.element).unwrap_or(Element::Fire);
                    let (glow, _) = spell_colors(el);
                    draw_circle(tx, ty, size * 0.45 * (1.0 - a * 0.5), Color::new(glow.r, glow.g, glow.b, 0.6 * a));
                    if el == Element::Thunder {
                        // a jagged bolt from above
                        let mut y0 = ty - size * 0.9;
                        let mut x0 = tx;
                        for i in 0..5 {
                            let x1 = tx + if i % 2 == 0 { size * 0.12 } else { -size * 0.12 };
                            let y1 = y0 + size * 0.2;
                            draw_line(x0, y0, x1, y1, 4.0, Color::new(1.0, 1.0, 0.7, a));
                            x0 = x1;
                            y0 = y1;
                        }
                    }
                } else {
                    for i in 0..5 {
                        let ang = i as f32 * 1.256 + t * 3.0;
                        let r0 = size * 0.1;
                        let r1 = size * (0.25 + 0.2 * (1.0 - a));
                        draw_line(tx + ang.cos() * r0, ty + ang.sin() * r0, tx + ang.cos() * r1, ty + ang.sin() * r1, 4.0, Color::new(1.0, 1.0, 0.85, a));
                    }
                    let dir = if tx > w / 2.0 { 1.0 } else { -1.0 };
                    let col = match kind {
                        WeaponKind::Axe => Color::new(1.0, 0.65, 0.3, a),
                        WeaponKind::Lance => Color::new(0.8, 0.9, 1.0, a),
                        _ => Color::new(1.0, 1.0, 1.0, a),
                    };
                    if kind == WeaponKind::Lance {
                        draw_line(tx - dir * size * 0.6, ty, tx + dir * size * 0.2, ty, 6.0, col);
                        draw_line(tx - dir * size * 0.5, ty - 4.0, tx + dir * size * 0.1, ty - 4.0, 2.0, Color::new(1.0, 1.0, 1.0, a));
                    } else if kind != WeaponKind::Bow {
                        for i in 0..14 {
                            let f = i as f32 / 13.0;
                            let ang = -1.2 + f * 2.4;
                            let rr = size * 0.42;
                            let cx = tx - dir * size * 0.15;
                            let thick = 2.0 + (1.0 - (f - 0.5).abs() * 2.0) * 6.0;
                            draw_circle(cx + dir * ang.cos() * rr, ty + ang.sin() * rr, thick, col);
                        }
                    }
                }
            }
            if k > impact {
                let rise = (k - impact) / (1.0 - impact);
                let (label, c) = if !hit {
                    ("MISS".to_string(), DIM)
                } else if dmg == 0 {
                    ("NO DAMAGE".to_string(), DIM)
                } else {
                    (format!("{}", dmg), if crit { ACCENT } else { INK })
                };
                let size_t = if crit && hit { u * 2.6 } else { u * 1.8 };
                text_outlined(&label, tx, base_y - u * 0.5 - rise * u * 2.0, size_t, Color::new(c.r, c.g, c.b, 1.0 - rise * 0.6));
            }
            if crit && hit && k < impact {
                text_outlined("CRITICAL!", w / 2.0, h * 0.18, u * 2.4, Color::new(1.0, 0.85, 0.3, 0.6 + 0.4 * (t * 20.0).sin().abs()));
            }
        }
        if crit_flash {
            let a = 1.0 - (k - impact) / 0.18;
            draw_rectangle(0.0, 0.0, w, h, Color::new(1.0, 1.0, 1.0, 0.65 * a));
        }

        // Stat panels along the bottom
        let ph = h * 0.22;
        let py = h - ph;
        for (slot, id) in [left_id, right_id].into_iter().enumerate() {
            let un = &self.b.units[id];
            let side = if id == sc.a { &sc.f.attacker } else { &sc.f.defender };
            let r = Rect::new(slot as f32 * w / 2.0, py, w / 2.0, ph);
            let (top, bot) = match self.vis_team[id] {
                Team::Player => (rgb(66, 96, 200), rgb(22, 34, 96)),
                Team::Ally => (rgb(60, 150, 80), rgb(20, 70, 34)),
                Team::Enemy => (rgb(190, 60, 56), rgb(84, 20, 26)),
            };
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.03, 0.03, 0.08, 1.0));
            gradient(Rect::new(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0), top, bot);
            draw_rectangle_lines(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, 3.0, rgb(210, 220, 250));
            draw_rectangle_lines(r.x + 9.0, r.y + 9.0, r.w - 18.0, r.h - 18.0, 1.5, rgb(220, 186, 96));
            let x = r.x + u;
            text(&un.name, x, r.y + u * 1.6, u * 1.2, INK);
            let wn = self.fight_weapon(id).map(|w| w.name).unwrap_or("-");
            text_right(wn, r.x + r.w - u, r.y + u * 1.6, u * 0.9, ACCENT);
            let stats = if side.strikes == 0 {
                "HIT --  DMG --  CRT --".to_string()
            } else {
                format!("HIT {}  DMG {}{}  CRT {}", side.hit, side.damage, if side.strikes > 1 { " x2" } else { "" }, side.crit)
            };
            text(&stats, x, r.y + u * 3.0, u * 0.85, DIM);
            let mut hp = self.vis_hp[id];
            if let Some((_, target, true, _, _, hp_after)) = strike {
                if target == id && k > impact {
                    let p = ((k - impact) / 0.35).min(1.0);
                    hp = (hp as f32 + (hp_after - hp) as f32 * p).round() as i32;
                }
            }
            text(&format!("HP {}", hp), x, r.y + ph - u * 1.0, u * 1.1, INK);
            hp_bar(x + u * 4.2, r.y + ph - u * 1.7, r.w - u * 5.5, u * 0.8, hp, self.shown_max_hp(id));
        }
        text_right("Tap to skip", w - u * 0.5, u * 1.2, u * 0.7, Color::new(1.0, 1.0, 1.0, 0.6));
    }

    fn over_screen(&mut self, lay: &Layout, input: &mut Input, victory: bool) -> BattleExit {
        let u = lay.u;
        let map = Rect::new(lay.ox, lay.oy, lay.map_w, lay.map_h);
        if self.arena && victory {
            // The crowd throws flowers; the winnings float up.
            let petals = [rgb(240, 90, 110), rgb(250, 210, 80), rgb(250, 250, 250), rgb(200, 120, 220)];
            for i in 0..60u32 {
                let seed = i.wrapping_mul(2_654_435_761);
                let x0 = map.x + (seed % 1000) as f32 / 1000.0 * map.w;
                let speed = 0.25 + ((seed >> 10) % 100) as f32 / 300.0;
                let t = (self.time * speed + (seed >> 20) as f32 / 4096.0) % 1.0;
                let x = x0 + (self.time * 2.0 + i as f32).sin() * u * 0.8;
                let y = map.y + t * map.h;
                let c = petals[(i % 4) as usize];
                draw_circle(x, y, u * 0.18, c);
                draw_circle(x + u * 0.15, y + u * 0.05, u * 0.12, c);
            }
        }
        draw_rectangle(map.x, map.y, map.w, map.h, Color::new(0.0, 0.0, 0.0, 0.45));
        let players: Vec<usize> = (0..self.b.units.len()).filter(|&i| self.b.units[i].team == Team::Player).collect();
        let w = (map.w * 0.7).max(u * 16.0).min(screen_width() - u);
        let report = (victory && !self.skirmish).then(|| crate::logic::campaign::battle_report(self.chapter, &self.b));
        let extra = if report.is_some() { u * 3.2 } else if self.arena { u * 3.6 } else { 0.0 };
        let h = (u * 9.2 + extra + players.len() as f32 * u * 1.0).min(screen_height() - u);
        let r = Rect::new(map.x + (map.w - w) / 2.0, (map.y + (map.h - h) / 2.0).max(0.0), w, h);
        frame(r);
        // Permadeath in the arena: Kael's fall ends the campaign; other fighters who fell are lost.
        let leader_fell = self.arena
            && self.b.permadeath
            && self.b.arena_leader.as_ref().is_some_and(|l| self.b.units.iter().any(|u| &u.name == l && !u.alive));
        let arena_dead: Vec<&str> = if self.arena && self.b.permadeath {
            self.b.units.iter().filter(|u| u.team == Team::Player && !u.alive).map(|u| u.name.as_str()).collect()
        } else {
            Vec::new()
        };
        let (title, c) = match (victory, self.arena) {
            _ if leader_fell => ("GAME OVER", BAD),
            (true, true) => ("ARENA VICTORY", ACCENT),
            (true, false) => ("CHAPTER CLEAR", ACCENT),
            (false, true) => ("ARENA DEFEAT", BAD),
            (false, false) => ("DEFEAT", BAD),
        };
        text_centered(title, r.x + w / 2.0, r.y + u * 2.0, u * 1.8, c);
        let sub = if victory {
            format!("{} - {} {}", self.title, self.b.turn, if self.b.turn == 1 { "turn" } else { "turns" })
        } else {
            let lord = self.b.units.iter().find(|u| u.is_lord).map(|u| u.name.as_str()).unwrap_or("The lord");
            if leader_fell {
                format!("{} has fallen in the arena. The campaign ends here.", self.b.arena_leader.as_deref().unwrap_or("Kael"))
            } else if arena_dead.len() > 1 {
                "Your fighters have fallen.".to_string()
            } else if let Some(name) = arena_dead.first() {
                format!("{} has fallen.", name)
            } else if self.arena && !self.b.units.iter().any(|u| u.is_lord) {
                "Your fighters are helped from the arena floor.".to_string()
            } else if self.arena {
                format!("{} is helped from the arena floor.", lord)
            } else {
                format!("{} has fallen.", lord)
            }
        };
        text_centered(&sub, r.x + w / 2.0, r.y + u * 3.3, u * 0.8, INK);
        let mut y = r.y + u * 4.6;
        if self.arena {
            // The money, big and clear, and a word from the Arena Master.
            let (gold, gc, say) = if victory {
                (format!("+{} G", self.arena_bet * 2), ACCENT, "\"What a bout! Your winnings, as promised.\"")
            } else {
                (format!("-{} G", self.arena_bet), BAD, if arena_dead.is_empty() { "\"Hah! The crowd loved it. Come back stronger.\"" } else { "\"...The crowd falls silent.\"" })
            };
            text_centered(&gold, r.x + w / 2.0, y + u * 0.9, u * 1.6, gc);
            text_centered(&format!("Arena Master: {}", say), r.x + w / 2.0, y + u * 2.1, u * 0.7, DIM);
            y += u * 3.6;
        }
        if victory && !self.arena {
            if let Some(name) = crate::logic::campaign::battle_mvp(&self.b, &self.start_records) {
                text_centered(&format!("MVP of the battle: {}", name), r.x + w / 2.0, r.y + u * 4.3, u * 0.8, ACCENT);
                y += u * 0.7;
            }
        }
        if let Some(rep) = &report {
            // Rating badge and side quest result.
            let bs = u * 2.6;
            let bx = r.x + w - u - bs;
            let by = r.y + u * 0.8;
            let col = match rep.rating {
                'S' => rgb(250, 200, 60),
                'A' => rgb(120, 220, 120),
                'B' => rgb(110, 170, 255),
                'C' => rgb(200, 200, 210),
                _ => rgb(220, 110, 100),
            };
            draw_rectangle(bx - 3.0, by - 3.0, bs + 6.0, bs + 6.0, Color::new(0.05, 0.04, 0.1, 1.0));
            draw_rectangle(bx, by, bs, bs, Color::new(col.r * 0.35, col.g * 0.35, col.b * 0.35, 1.0));
            draw_rectangle_lines(bx, by, bs, bs, 3.0, col);
            text_centered(&rep.rating.to_string(), bx + bs / 2.0, by + bs * 0.75, u * 2.0, col);
            text_centered("RANK", bx + bs / 2.0, by + bs + u * 0.7, u * 0.6, DIM);
            text(&format!("Turns {} (par {})   Losses {}", rep.turns, rep.par, rep.losses), r.x + u, y, u * 0.75, INK);
            y += u * 1.1;
            if let Some((q, done)) = rep.quest {
                let (mark, qc) = if done { ("Side quest complete!", GOOD) } else { ("Side quest missed", DIM) };
                text(&format!("{}  {}", mark, q.text()), r.x + u, y, u * 0.75, qc);
                // Say what the side quest pays and where it goes, so it isn't mistaken for village loot.
                if done && !self.skirmish {
                    if let Some((_, reward)) = crate::logic::campaign::side_quest(self.chapter) {
                        let t = match reward {
                            Reward::Gold(g) => format!("Side quest reward: {} gold", g),
                            Reward::Item(i) if crate::logic::campaign::side_reward_note(self.chapter).is_empty() => format!("Side quest reward: {} (sent to the convoy)", i.name()),
                            Reward::Item(i) => format!("Side quest reward: {} (in the convoy for New Game+)", i.name()),
                            Reward::Repair => "Side quest reward: weapons restored".to_string(),
                        };
                        y += u * 1.0;
                        text(&t, r.x + u, y, u * 0.7, ACCENT);
                    }
                }
            }
            y += u * 1.4;
        }
        for i in players {
            let un = &self.b.units[i];
            text(&format!("{}  Lv {} {}", un.name, un.level, un.class.name()), r.x + u, y, u * 0.75, ALLY);
            let (status, sc) = if un.alive {
                (format!("HP {}/{}", un.hp, un.stats.hp), INK)
            } else if leader_fell && self.b.arena_leader.as_deref() == Some(un.name.as_str()) {
                ("Fallen - the campaign ends".to_string(), BAD)
            } else if un.is_legend() {
                ("Retreated - will return".to_string(), DIM)
            } else if self.arena && self.b.permadeath {
                ("Fallen - lost forever".to_string(), BAD)
            } else if self.arena {
                ("Knocked out - recovers at camp".to_string(), DIM)
            } else if self.b.permadeath {
                ("Fallen - lost forever".to_string(), BAD)
            } else {
                ("Retreated - will return".to_string(), DIM)
            };
            text_right(&status, r.x + w - u, y, u * 0.75, sc);
            y += u * 1.0;
        }
        let bw = (w - u * 3.0) / 2.0;
        let bh = u * 2.1;
        let by = r.y + h - bh - u * 0.8;
        let mut exit = BattleExit::Stay;
        // Rewarded ads: the chapter's gold again on a chapter clear, or the bet back after
        // an arena defeat (Test builds: a stand-in advert; hidden with no ad system).
        use super::ads::{self, Placement};
        let ad = if !ads::ads_on() || leader_fell {
            None
        } else if victory && !self.skirmish {
            let g = self.b.gold + crate::logic::campaign::chapter(self.chapter).reward_gold;
            (g > 0).then_some((Placement::DoubleGold, g, "Gold doubled"))
        } else if !victory && self.arena && (self.refund_ok || self.ad_bonus > 0) {
            Some((Placement::ArenaRefund, self.arena_bet, "Bet returned"))
        } else {
            None
        };
        if let Some((p, g, _)) = ad {
            if ads::take_reward(p) && self.ad_bonus == 0 {
                self.ad_bonus = g;
            }
        }
        let full = Rect::new(r.x + u, by, w - u * 2.0, bh);
        let (ad_r, main_r) = match ad {
            Some(_) => (Some(Rect::new(r.x + u, by, bw, bh)), Rect::new(r.x + u * 2.0 + bw, by, bw, bh)),
            None => (None, full),
        };
        if let (Some(ar), Some((p, g, done))) = (ad_r, ad) {
            if self.ad_bonus > 0 {
                button(input, ar, &format!("{} (+{} G)", done, self.ad_bonus), ButtonStyle::Disabled, u * 0.8);
            } else {
                let label = if ads::remove_ads() { format!("Bonus: +{} G", g) } else { format!("Watch ad: +{} G", g) };
                if button(input, ar, &label, ButtonStyle::Normal, u * 0.8) {
                    ads::request_ad(p);
                }
            }
        }
        if victory {
            if button(input, main_r, "Continue", ButtonStyle::Primary, u) {
                exit = BattleExit::Victory;
            }
        } else if self.skirmish {
            let label = if leader_fell { "Title" } else if self.arena { "Back to Camp" } else { "Retreat to Camp" };
            if button(input, main_r, label, ButtonStyle::Primary, u) {
                exit = BattleExit::Camp;
            }
        } else {
            if button(input, Rect::new(r.x + u, by, bw, bh), "Retry Chapter", ButtonStyle::Primary, u) {
                exit = BattleExit::Retry;
            }
            if button(input, Rect::new(r.x + u * 2.0 + bw, by, bw, bh), "Title", ButtonStyle::Normal, u) {
                exit = BattleExit::Title;
            }
        }
        exit
    }
}

/// Level-up / promotion window.
#[allow(clippy::too_many_arguments)]
fn stat_popup(map: Rect, u: f32, title: &str, sub: &str, pow_label: &str, gains: [i32; 7], after: [i32; 7], t: f32) {
    let w = (map.w * 0.6).max(u * 14.0).min(map.w);
    let h = u * 9.5;
    let r = Rect::new(map.x + (map.w - w) / 2.0, map.y + (map.h - h) / 2.0, w, h);
    frame(r);
    text_centered(title, r.x + w / 2.0, r.y + u * 1.6, u * 1.4, ACCENT);
    text_centered(sub, r.x + w / 2.0, r.y + u * 2.8, u * 0.9, INK);
    let cw = (w - u * 2.0) / 2.0;
    for i in 0..7 {
        let col = (i % 2) as f32;
        let row = (i / 2) as f32;
        let x = r.x + u + col * cw;
        let y = r.y + u * 4.4 + row * u * 1.15;
        let name = if i == 1 { pow_label } else { STAT_NAMES[i] };
        let is = u * 0.95;
        let drawn = crate::ui::sprites::stat_icon(name).is_some_and(|n| crate::ui::sprites::draw_ui_icon(n, x, y - is * 0.8, is, WHITE));
        text(name, if drawn { x + is + u * 0.25 } else { x }, y, u * 0.9, DIM);
        text_right(&after[i].to_string(), x + cw * 0.6, y, u * 0.9, INK);
        if gains[i] > 0 {
            text(&format!("+{}", gains[i]), x + cw * 0.66, y, u * 0.9, GOOD);
        }
    }
    if t > 0.3 {
        text_centered("Tap to continue", r.x + w / 2.0, r.y + h - u * 0.6, u * 0.7, DIM);
    }
}

/// Dialogue box along the bottom of `area` with an optional portrait.
/// Story-style dialogue: a large portrait standing over the scene (allies on the left,
/// enemies on the right), a name tag, and a wide text window along the bottom.
pub fn dialogue_box(area: Rect, u: f32, speaker: &str, body: &str, look: Option<UnitLook>, t: f32) {
    let h = (u * 5.6).min(area.h * 0.36).floor();
    let r = Rect::new(area.x + u * 0.5, area.y + area.h - h - u * 0.5, area.w - u, h);
    let enemy = matches!(look.map(|l| l.team), Some(Team::Enemy));
    let art = super::portraits::get(speaker);
    // Big portrait rising from behind the text window, sliding in at the start of a line.
    if art.is_some() || look.is_some() {
        let ps = (area.h * 0.62).min(area.w * 0.4).floor();
        let slide = (1.0 - (t * 6.0).min(1.0)) * u * 2.0;
        let x = if enemy { r.x + r.w - ps - u * 0.5 + slide } else { r.x + u * 0.5 - slide };
        let y = r.y - ps + h * 0.42;
        match art {
            Some(tex) => {
                draw_texture_ex(&tex, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(ps, ps)), flip_x: enemy, ..Default::default() });
            }
            None => match look.and_then(|l| super::portraits::class_face(l.class, l.team, l.female())) {
                // A generic speaker (no portrait of their own): their class's common face.
                Some(tex) => {
                    draw_texture_ex(&tex, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(ps, ps)), flip_x: enemy, ..Default::default() });
                }
                None => {
                    let s = ps * 0.6;
                    gfx::draw_portrait(look.unwrap(), x + (ps - s) / 2.0, y + ps - s, s);
                }
            },
        }
    }
    window(r, 0.97);
    let tx = r.x + u * 1.4;
    let mut y = r.y + u * 1.9;
    if !speaker.is_empty() {
        // Name tag on the window's top edge.
        let c = if enemy { Color::new(0.75, 0.2, 0.2, 1.0) } else { Color::new(0.22, 0.36, 0.82, 1.0) };
        let nw = text_w(speaker, u * 0.95) + u * 2.4;
        let nx = if enemy { r.x + r.w - nw - u * 1.0 } else { r.x + u * 1.0 };
        let tag = Rect::new(nx, r.y - u * 1.2, nw, u * 1.9);
        draw_rectangle(tag.x - 2.0, tag.y - 2.0, tag.w + 4.0, tag.h + 4.0, Color::new(0.03, 0.03, 0.08, 0.9));
        gradient(tag, shade_c(c, 1.3), c);
        draw_rectangle_lines(tag.x, tag.y, tag.w, tag.h, 2.0, Color::new(0.95, 0.86, 0.55, 1.0));
        text_centered(speaker, tag.x + tag.w / 2.0, tag.y + u * 1.3, u * 0.95, Color::new(1.0, 1.0, 1.0, 1.0));
        y += u * 0.3;
    }
    // Long lines (German, French...) shrink a little until they fit the window.
    let room = r.y + r.h - u * 0.5 - (y - u * 0.9);
    let mut size = u * 1.0;
    let mut lines = wrap(body, r.w - u * 2.8, size);
    while lines.len() as f32 * size * 1.3 > room && size > u * 0.7 {
        size *= 0.94;
        lines = wrap(body, r.w - u * 2.8, size);
    }
    // Typewriter reveal.
    // `wrap` has already translated the lines; the part shown is drawn as is.
    let total: usize = lines.iter().map(|l| l.chars().count()).sum();
    let mut shown = ((t * super::settings::text_cps()) as usize).min(total);
    for line in lines {
        if shown == 0 {
            break;
        }
        let n = line.chars().count().min(shown);
        let part: String = line.chars().take(n).collect();
        text_raw(&part, tx, y, size, INK);
        shown -= n;
        y += size * 1.3;
    }
    if t > 0.3 && ((t * 3.0) as i32 % 2) == 0 {
        let (cx, cy) = (r.x + r.w - u * 1.4, r.y + r.h - u * 1.1);
        draw_triangle(vec2(cx - u * 0.4, cy - u * 0.25), vec2(cx + u * 0.4, cy - u * 0.25), vec2(cx, cy + u * 0.3), ACCENT);
    }
}

fn shade_c(c: Color, k: f32) -> Color {
    Color::new((c.r * k).min(1.0), (c.g * k).min(1.0), (c.b * k).min(1.0), c.a)
}

fn dmg_str(s: &SideForecast) -> String {
    match s.strikes {
        0 => "--".into(),
        1 => s.damage.to_string(),
        n => format!("{} x{}", s.damage, n),
    }
}

fn pct_str(s: &SideForecast, v: i32) -> String {
    if s.strikes == 0 {
        "--".into()
    } else {
        format!("{}%", v)
    }
}

/// Where the last consumed tap landed (for widgets that need the exact point).
fn input_last_tap() -> Option<Vec2> {
    super::widgets::last_tap()
}

/// Glow and core colours of a spell, by element.
/// Where Korrath's dragon breath leaves his mouth, for the fight sprite drawn in the
/// `size` box at (`x`, `y`) (measured on the battle sheets: the normal attack's open-mouth
/// frame, and the critical's big fireball).
pub fn breath_mouth(x: f32, y: f32, size: f32, face_left: bool, crit: bool) -> Vec2 {
    let k = size * 1.25 / 128.0;
    let (ahead, up) = if crit { (112.0, 130.0) } else { (82.0, 81.0) };
    let dir = if face_left { -1.0 } else { 1.0 };
    vec2(x + size / 2.0 + dir * ahead * k, y + size * 0.97 - up * k)
}

/// A rolling stream of fire from `mouth` toward `to`: `head` (0..1) is how far it has
/// reached, `tail` (0..1) how far its end has left the mouth (it trails off after the hit).
/// It widens as it travels, flickers, and sheds embers; a critical is bigger and hotter.
pub fn draw_breath(mouth: Vec2, to: Vec2, head: f32, tail: f32, t: f32, size: f32, crit: bool) {
    let scale = if crit { 1.45 } else { 1.0 };
    let fade = 1.0 - tail;
    let span = to - mouth;
    // Blobs close enough to overlap into one continuous flame.
    let n = ((span.length() / (size * 0.035)).ceil() as usize).clamp(24, 120);
    let hash = |i: usize, s: u32| ((i as u32).wrapping_mul(2_654_435_761).wrapping_add(s.wrapping_mul(40_503)) % 1000) as f32 / 1000.0;
    let blobs: Vec<(Vec2, f32)> = (0..n)
        .filter_map(|i| {
            let f = i as f32 / (n - 1) as f32;
            if f > head || f < tail {
                return None;
            }
            // Turbulence: each blob churns up and down and swells at its own pace.
            let wob = ((t * 22.0 + i as f32 * 0.9).sin() * 0.6 + (hash(i, 1) - 0.5)) * size * 0.07 * f;
            let flick = 0.8 + 0.35 * (t * 31.0 + hash(i, 2) * 6.3).sin().abs();
            // Thin at the mouth, billowing toward the target.
            let r = size * (0.045 + 0.16 * f.sqrt()) * scale * flick;
            Some((mouth + span * f + vec2(0.0, wob), r))
        })
        .collect();
    // A rolling ball of fire leads the stream until it lands.
    let front = (tail <= 0.0 && head > 0.05).then(|| {
        let r = size * 0.2 * scale * (0.9 + 0.15 * (t * 25.0).sin());
        (mouth + span * head, r)
    });
    let layers = [
        (1.35, Color::new(0.7, 0.1, 0.03, 0.22)),
        (1.0, Color::new(0.95, 0.3, 0.05, 0.55)),
        (0.7, Color::new(1.0, 0.55, 0.1, 0.75)),
        (0.42, Color::new(1.0, 0.82, 0.3, 0.85)),
        (0.2, Color::new(1.0, 0.97, 0.8, 0.9)),
    ];
    for (m, c) in layers {
        for (p, r) in blobs.iter().chain(front.iter()) {
            draw_circle(p.x, p.y, r * m, Color::new(c.r, c.g, c.b, c.a * fade));
        }
    }
    // Embers drifting up off the stream.
    for j in 0..(if crit { 22 } else { 14 }) {
        let f = tail + (head - tail) * ((j as f32 * 0.618 + t * 0.9).fract());
        let life = (t * 2.3 + j as f32 * 0.37).fract();
        let p = mouth + span * f + vec2((hash(j, 3) - 0.5) * size * 0.3, -life * size * 0.35 - size * 0.1 * f);
        let s = (size * 0.022).max(2.0);
        draw_rectangle(p.x, p.y, s, s, Color::new(1.0, 0.75, 0.25, 0.85 * fade * (1.0 - life)));
    }
}

/// An arrow in flight at (`x`, `y`), pointing along `heading` (radians): an outlined
/// wooden shaft, a steel head, red-and-white fletching and a faint speed streak.
pub fn draw_arrow(x: f32, y: f32, heading: f32, size: f32) {
    let d = vec2(heading.cos(), heading.sin());
    let n = vec2(-d.y, d.x);
    let tip = vec2(x, y) + d * size * 0.08;
    let head_base = vec2(x, y);
    let tail = head_base - d * size * 0.42;
    let ink = Color::new(0.12, 0.08, 0.05, 0.95);
    let w = (size * 0.022).max(2.0);
    // Speed streak.
    for i in 1..4 {
        let o = tail - d * size * 0.07 * i as f32;
        draw_line(o.x, o.y, (o - d * size * 0.12).x, (o - d * size * 0.12).y, 1.5, Color::new(1.0, 1.0, 1.0, 0.28 - i as f32 * 0.07));
    }
    // Shaft with a dark outline.
    draw_line(tail.x, tail.y, head_base.x, head_base.y, w + 2.0, ink);
    draw_line(tail.x, tail.y, head_base.x, head_base.y, w, rgb(166, 112, 60));
    // Fletching: two feathers each side.
    for (k, c) in [(1.0, rgb(236, 236, 228)), (-1.0, rgb(206, 58, 48))] {
        let a = tail + d * size * 0.11;
        let b = tail + n * k * size * 0.045 - d * size * 0.01;
        draw_triangle(tail, a, b, ink);
        draw_triangle(tail + d * size * 0.01, a - d * size * 0.01, b + n * -k * size * 0.006, c);
    }
    // Steel head, outlined.
    let hw = size * 0.04;
    draw_triangle(tip + d * 2.0, head_base + n * (hw + 1.5) - d * 1.5, head_base - n * (hw + 1.5) - d * 1.5, ink);
    draw_triangle(tip, head_base + n * hw, head_base - n * hw, rgb(214, 220, 232));
    draw_triangle(tip, head_base + n * hw, head_base, rgb(244, 246, 252));
}

/// A spell flying at (`x`, `y`) toward `dir` (+1 right, -1 left), drawn per element:
/// a fire comet, a crackling thunder orb, spinning wind blades, a radiant star of light,
/// or a swirling dark orb.
pub fn draw_spell_bolt(el: Element, x: f32, y: f32, dir: f32, t: f32, size: f32) {
    let c = vec2(x, y);
    let back = vec2(-dir, 0.0);
    // The fire comet has its long tail; the others are drawn a little larger to match.
    let s = if matches!(el, Element::Fire | Element::None) { size } else { size * 1.3 };
    match el {
        Element::Thunder => {
            // Trail of sparks.
            for i in 1..7 {
                let p = c + back * s * 0.07 * i as f32 + vec2(0.0, ((t * 40.0 + i as f32 * 2.1).sin()) * s * 0.03);
                draw_rectangle(p.x, p.y, 3.0, 3.0, Color::new(1.0, 0.95, 0.5, 0.75 - i as f32 * 0.1));
            }
            draw_circle(c.x, c.y, s * 0.13, Color::new(1.0, 0.9, 0.2, 0.25));
            draw_circle(c.x, c.y, s * 0.075, Color::new(1.0, 0.95, 0.45, 0.85));
            draw_circle(c.x, c.y, s * 0.04, Color::new(1.0, 1.0, 0.92, 1.0));
            // Jagged arcs crackling around it, changing every few frames.
            let tick = (t * 14.0) as i32;
            for k in 0..4 {
                let mut ang = k as f32 * 1.57 + tick as f32 * 0.9;
                let mut p0 = c + vec2(ang.cos(), ang.sin()) * s * 0.05;
                for j in 0..3 {
                    ang += if (tick + k + j) % 2 == 0 { 0.45 } else { -0.35 };
                    let r = s * (0.08 + 0.05 * j as f32);
                    let p1 = c + vec2(ang.cos(), ang.sin()) * r;
                    draw_line(p0.x, p0.y, p1.x, p1.y, 2.5, Color::new(1.0, 0.98, 0.7, 0.9));
                    p0 = p1;
                }
            }
        }
        Element::Wind => {
            // Three crescent blades spinning around a pale core, with a soft swirl behind.
            for i in 1..6 {
                let p = c + back * s * 0.08 * i as f32;
                draw_circle_lines(p.x, p.y, s * (0.05 + 0.012 * i as f32), 2.0, Color::new(0.75, 1.0, 0.8, 0.4 - i as f32 * 0.06));
            }
            draw_circle(c.x, c.y, s * 0.06, Color::new(0.85, 1.0, 0.9, 0.6));
            for k in 0..3 {
                let base = t * 14.0 + k as f32 * 2.094;
                for j in 0..9 {
                    let a = base + j as f32 * 0.16;
                    let r = s * 0.12;
                    let w = s * 0.03 * (1.0 - (j as f32 - 4.0).abs() / 5.0);
                    let p = c + vec2(a.cos(), a.sin()) * r;
                    draw_circle(p.x, p.y, w.max(1.0), Color::new(0.55, 1.0, 0.65, 0.9));
                }
            }
        }
        Element::Light => {
            // A radiant star: rotating rays, a white-gold glow, and sparkles left behind.
            for i in 1..6 {
                let p = c + back * s * 0.09 * i as f32 + vec2(0.0, ((i * 37) % 7) as f32 / 7.0 * s * 0.06 - s * 0.03);
                let r = (s * 0.02).max(2.0) * (1.0 - i as f32 * 0.12);
                draw_line(p.x - r, p.y, p.x + r, p.y, 1.5, Color::new(1.0, 1.0, 0.85, 0.7 - i as f32 * 0.1));
                draw_line(p.x, p.y - r, p.x, p.y + r, 1.5, Color::new(1.0, 1.0, 0.85, 0.7 - i as f32 * 0.1));
            }
            draw_circle(c.x, c.y, s * 0.15, Color::new(1.0, 0.95, 0.7, 0.22));
            for k in 0..8 {
                let a = t * 3.0 + k as f32 * 0.785;
                let len = if k % 2 == 0 { s * 0.16 } else { s * 0.1 };
                let e = c + vec2(a.cos(), a.sin()) * len;
                draw_line(c.x, c.y, e.x, e.y, 2.5, Color::new(1.0, 0.96, 0.7, 0.85));
            }
            draw_circle(c.x, c.y, s * 0.06, Color::new(1.0, 0.98, 0.85, 1.0));
        }
        Element::Dark => {
            // A swirling orb: smoke trailing behind, wisps circling a black-violet core.
            for i in 1..7 {
                let p = c + back * s * 0.07 * i as f32 + vec2(0.0, (t * 9.0 + i as f32).sin() * s * 0.025);
                draw_circle(p.x, p.y, s * (0.07 - 0.007 * i as f32), Color::new(0.3, 0.08, 0.4, 0.45 - i as f32 * 0.06));
            }
            draw_circle(c.x, c.y, s * 0.12, Color::new(0.55, 0.2, 0.8, 0.35));
            draw_circle(c.x, c.y, s * 0.08, Color::new(0.25, 0.05, 0.35, 0.95));
            draw_circle(c.x, c.y, s * 0.04, Color::new(0.75, 0.45, 1.0, 0.9));
            for k in 0..5 {
                let a = -t * 7.0 + k as f32 * 1.257;
                let p = c + vec2(a.cos(), a.sin() * 0.7) * s * 0.11;
                draw_circle(p.x, p.y, s * 0.018, Color::new(0.8, 0.5, 1.0, 0.85));
            }
        }
        // Fire (and any other tome): a comet of flame.
        _ => {
            let from = c + back * s * 0.45;
            draw_breath_scaled(from, c, t, s * 0.5);
            draw_circle(c.x, c.y, s * 0.11, Color::new(1.0, 0.45, 0.08, 0.75));
            draw_circle(c.x, c.y, s * 0.07, Color::new(1.0, 0.78, 0.25, 0.95));
            draw_circle(c.x, c.y, s * 0.035, Color::new(1.0, 0.97, 0.8, 1.0));
        }
    }
}

/// A short flame tail from `from` to `to` (the fire bolt's comet tail).
fn draw_breath_scaled(from: Vec2, to: Vec2, t: f32, size: f32) {
    draw_breath(from, to, 1.0, 0.0, t, size, false);
}

fn spell_colors(el: Element) -> (Color, Color) {
    match el {
        Element::Thunder => (Color::new(1.0, 0.9, 0.2, 0.35), rgb(255, 250, 170)),
        Element::Dark => (Color::new(0.6, 0.2, 0.9, 0.35), rgb(220, 160, 255)),
        Element::Wind => (Color::new(0.4, 1.0, 0.6, 0.35), rgb(210, 255, 220)),
        Element::Light => (Color::new(1.0, 1.0, 0.8, 0.4), rgb(255, 255, 240)),
        _ => (Color::new(1.0, 0.5, 0.1, 0.35), rgb(255, 210, 120)),
    }
}

/// Flat colour of a terrain tile (minimap and the blurred backdrop past the map edge).
fn mini_color(t: Terrain, biome: crate::logic::terrain::Biome) -> Color {
    match t {
        Terrain::Plains | Terrain::Village => match biome {
            crate::logic::terrain::Biome::Snow => rgb(220, 228, 240),
            crate::logic::terrain::Biome::Desert => rgb(222, 190, 120),
            crate::logic::terrain::Biome::Ash => rgb(106, 96, 94),
            crate::logic::terrain::Biome::Autumn => rgb(146, 156, 74),
            crate::logic::terrain::Biome::Marsh => rgb(96, 128, 74),
            crate::logic::terrain::Biome::Meadow => rgb(96, 156, 70),
        },
        Terrain::Forest => match biome {
            crate::logic::terrain::Biome::Autumn => rgb(196, 100, 44),
            crate::logic::terrain::Biome::Ash => rgb(62, 54, 54),
            _ => rgb(40, 104, 52),
        },
        Terrain::Mountain => rgb(150, 124, 92),
        Terrain::Water => rgb(52, 98, 190),
        Terrain::Bridge => rgb(150, 110, 70),
        Terrain::Fort => rgb(170, 170, 176),
        Terrain::Wall | Terrain::Pillar => rgb(70, 70, 84),
        Terrain::Floor | Terrain::Gate | Terrain::Chest => rgb(128, 132, 146),
        Terrain::Door => rgb(110, 76, 44),
        Terrain::Throne => rgb(200, 160, 60),
    }
}

/// Arena look: an oval wooden floor (worn in the middle, sawdust in the cracks) with
/// a rail, posts for cover, and tiered stands packed with spectators (hair, shirts,
/// some waving banners) and torches at the bends. The crowd cheers during fights.
fn blit_tile(tex: &Texture2D, r: Rect) {
    draw_texture_ex(tex, r.x.round(), r.y.round(), WHITE, DrawTextureParams { dest_size: Some(vec2(r.w.ceil() + 1.0, r.h.ceil() + 1.0)), ..Default::default() });
}

pub fn paint_arena(m: &crate::logic::map::Map, visible: (i32, i32, i32, i32), tile: impl Fn(i32, i32) -> Rect, time: f32, fighting: bool) {
    let (vx0, vy0, vx1, vy1) = visible;
    let hash = |x: i32, y: i32, k: u32| -> u32 {
        let mut h = (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663) ^ k.wrapping_mul(83_492_791);
        h ^= h >> 13;
        h = h.wrapping_mul(0x5bd1_e995);
        h ^ (h >> 15)
    };
    let is_stand = |x: i32, y: i32| !m.in_bounds(Pos::new(x, y)) || m.at(Pos::new(x, y)) == Terrain::Wall;
    // Rows back from the floor (1 = front row).
    let depth = |x: i32, y: i32| -> i32 {
        for d in 1..4 {
            for dy in -d..=d {
                for dx in -d..=d {
                    if !is_stand(x + dx, y + dy) {
                        return d;
                    }
                }
            }
        }
        4
    };
    // Floor centre, for the worn patch.
    let (mut cx, mut cy, mut n) = (0.0, 0.0, 0.0);
    for y in 0..m.height {
        for x in 0..m.width {
            if !is_stand(x, y) {
                cx += x as f32;
                cy += y as f32;
                n += 1.0;
            }
        }
    }
    let (cx, cy) = if n > 0.0 { (cx / n, cy / n) } else { (0.0, 0.0) };
    let shirts = [rgb(178, 52, 46), rgb(52, 92, 170), rgb(206, 168, 62), rgb(66, 126, 70), rgb(132, 70, 140), rgb(196, 118, 52), rgb(86, 88, 100), rgb(214, 210, 196), rgb(120, 40, 40), rgb(40, 70, 110)];
    let skins = [rgb(240, 202, 162), rgb(212, 160, 118), rgb(164, 112, 76), rgb(112, 74, 50)];
    let hairs = [rgb(40, 28, 20), rgb(92, 60, 32), rgb(170, 120, 60), rgb(200, 190, 170), rgb(20, 20, 24), rgb(140, 50, 30)];
    let banners = [rgb(190, 40, 40), rgb(40, 80, 170), rgb(220, 180, 60), rgb(60, 130, 60)];
    let shade = |c: Color, k: f32| Color::new(c.r * k, c.g * k, c.b * k, 1.0);
    for y in vy0..=vy1 {
        for x in vx0..=vx1 {
            let r = tile(x, y);
            let px = r.w / 16.0;
            let t = m.at(Pos::new(x, y));
            let art = |n: &str| crate::ui::sprites::tile(n);
            if let (Terrain::Wall, Some(stand), Some(ca), Some(cb), Some(wall)) = (t, art("arena_stand"), art("arena_crowd_a"), art("arena_crowd_b"), art("castle_wall")) {
                let wall_tile = [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(dx, dy)| !is_stand(x + dx, y + dy));
                let d = if wall_tile { 1 } else { (depth(x, y)).max(2) };
                if d == 1 {
                    // The barrier wall ringing the floor: stone, a wooden rail on top, torches
                    // every few tiles and an entrance gate at each end of the long axis.
                    draw_texture_ex(&wall, r.x.round(), r.y.round(), Color::new(0.82, 0.78, 0.74, 1.0), DrawTextureParams { dest_size: Some(vec2(r.w.ceil() + 1.0, r.h.ceil() + 1.0)), ..Default::default() });
                    draw_rectangle(r.x, r.y, r.w + 1.0, r.h * 0.12, rgb(120, 80, 44));
                    draw_rectangle(r.x, r.y + r.h * 0.12, r.w + 1.0, r.h * 0.04, rgb(70, 44, 24));
                    let mid_row = m.height / 2;
                    // Gates where the middle row of the floor meets the wall, left and right.
                    // Torches placed the same on all four sides (mirrored).
                    let (mx, my) = (x.min(m.width - 1 - x), y.min(m.height - 1 - y));
                    let torch_here = (mx * 3 + my * 5) % 3 == 0 && hash(mx, my, 31) % 2 == 0;
                    let gate = y == mid_row && (!is_stand(x + 1, y) && is_stand(x - 1, y) || !is_stand(x - 1, y) && is_stand(x + 1, y));
                    if gate {
                        if let Some(g) = art("castle_gate") {
                            let gh = r.h * 0.95;
                            let gw = gh * g.width() / g.height();
                            draw_texture_ex(&g, (r.x + (r.w - gw) / 2.0).round(), (r.y + r.h - gh).round(), WHITE, DrawTextureParams { dest_size: Some(vec2(gw.round(), gh.round())), ..Default::default() });
                        }
                    } else if torch_here {
                        if let Some(torch) = art("arena_torch") {
                            let th = r.h * 0.8;
                            let tw = th * torch.width() / torch.height();
                            let flick = (time * 13.0 + x as f32).sin() * 0.5 + 0.5;
                            draw_circle(r.x + r.w * 0.5, r.y + r.h * 0.25, r.w * (0.5 + 0.06 * flick), Color::new(1.0, 0.6, 0.2, 0.16));
                            draw_texture_ex(&torch, (r.x + (r.w - tw) / 2.0).round(), (r.y + r.h * 0.08).round(), WHITE, DrawTextureParams { dest_size: Some(vec2(tw.round(), th.round())), ..Default::default() });
                        }
                    }
                    continue;
                }
                // Stands behind the wall: stone steps, darker further back, about two thirds
                // of the seats taken; the crowd bobs, and cheers harder during a fight.
                let dim = [1.0, 0.92, 0.8, 0.68][(d as usize - 1).min(3)];
                draw_texture_ex(&stand, r.x.round(), r.y.round(), Color::new(dim, dim, dim, 1.0), DrawTextureParams { dest_size: Some(vec2(r.w.ceil() + 1.0, r.h.ceil() + 1.0)), ..Default::default() });
                let h = hash(x, y, 10);
                if h % 3 == 0 {
                    continue;
                }
                let crowd = if (h >> 3) % 2 == 0 { &ca } else { &cb };
                let phase = (h % 628) as f32 / 100.0;
                let bob = (time * if fighting { 9.0 } else { 2.5 } + phase).sin().max(0.0) * r.h * if fighting { 0.06 } else { 0.025 };
                let cw = r.w * 0.96;
                let ch = cw * crowd.height() / crowd.width();
                let c = dim.max(0.7);
                draw_texture_ex(crowd, (r.x + r.w * 0.02).round(), (r.y + r.h * 0.95 - ch - bob).round(), Color::new(c, c, c, 1.0), DrawTextureParams { dest_size: Some(vec2(cw.round(), ch.round())), flip_x: (h >> 5) % 2 == 0, ..Default::default() });
                continue;
            }
            if t == Terrain::Wall {
                let d = depth(x, y);
                let dim = [1.0, 0.86, 0.72, 0.6][(d as usize - 1).min(3)];
                // Tier: bench seat, back board, shadow.
                draw_rectangle(r.x, r.y, r.w + 1.0, r.h + 1.0, shade(rgb(84, 54, 32), dim));
                draw_rectangle(r.x, r.y + r.h * 0.74, r.w + 1.0, r.h * 0.14, shade(rgb(132, 88, 50), dim));
                draw_rectangle(r.x, r.y + r.h * 0.88, r.w + 1.0, r.h * 0.12, shade(rgb(58, 36, 22), dim));
                // Torches at the bends of the front row.
                let torch = d == 1 && hash(x, y, 99) % 7 == 0;
                if torch {
                    let fx = r.x + r.w * 0.5;
                    draw_rectangle(fx - px, r.y + r.h * 0.35, px * 2.0, r.h * 0.5, rgb(70, 46, 28));
                    let flick = (time * 13.0 + x as f32).sin() * 0.5 + 0.5;
                    draw_circle(fx, r.y + r.h * 0.3, r.w * (0.42 + 0.06 * flick), Color::new(1.0, 0.6, 0.2, 0.18));
                    draw_circle(fx, r.y + r.h * 0.3, r.w * 0.12, rgb(255, 150, 40));
                    draw_circle(fx, r.y + r.h * 0.27, r.w * (0.06 + 0.02 * flick), rgb(255, 230, 140));
                    continue;
                }
                for k in 0..2u32 {
                    let h = hash(x, y, 10 + k);
                    let jitter = ((h >> 4) % 5) as f32 - 2.0;
                    let fx = r.x + r.w * (0.27 + 0.46 * k as f32) + jitter * px * 0.4;
                    let phase = (h % 628) as f32 / 100.0;
                    let cheer = fighting && h % 2 == 0;
                    let bob = (time * if fighting { 9.0 } else { 2.5 } + phase).sin().max(0.0) * px * if fighting { 2.2 } else { 0.8 };
                    let size = 1.0 - 0.06 * (d - 1) as f32;
                    let body = shade(shirts[(h % shirts.len() as u32) as usize], dim);
                    let skin = shade(skins[((h >> 8) % skins.len() as u32) as usize], dim);
                    let hair = shade(hairs[((h >> 12) % hairs.len() as u32) as usize], dim);
                    let base = r.y + r.h * 0.76 - bob;
                    // Torso with a shaded side and shoulders.
                    let tw = px * 5.0 * size;
                    let th = px * 5.0 * size;
                    draw_rectangle(fx - tw / 2.0, base - th, tw, th, body);
                    draw_rectangle(fx + tw * 0.2, base - th, tw * 0.3, th, shade(body, 0.8));
                    draw_rectangle(fx - tw / 2.0 - px * 0.6, base - th, tw + px * 1.2, px * 1.2, body);
                    // Head and hair.
                    let hw = px * 3.2 * size;
                    let hy = base - th - hw;
                    draw_rectangle(fx - hw / 2.0, hy, hw, hw, skin);
                    draw_rectangle(fx - hw / 2.0, hy, hw, hw * 0.35, hair);
                    if h % 5 == 0 {
                        draw_rectangle(fx - hw / 2.0 - px * 0.3, hy + hw * 0.2, px * 0.6, hw * 0.6, hair);
                    }
                    // Arms: up when cheering, otherwise at the sides.
                    if cheer {
                        draw_line(fx - tw / 2.0, base - th + px, fx - tw * 0.9, base - th - px * 4.0, px * 1.1, skin);
                        draw_line(fx + tw / 2.0, base - th + px, fx + tw * 0.9, base - th - px * 4.0, px * 1.1, skin);
                    } else {
                        draw_rectangle(fx - tw / 2.0 - px, base - th + px, px, th * 0.7, skin);
                        draw_rectangle(fx + tw / 2.0, base - th + px, px, th * 0.7, skin);
                    }
                    // A few wave banners on poles.
                    if h % 23 == 0 {
                        let pole_x = fx + tw / 2.0 + px;
                        draw_line(pole_x, base - th, pole_x, base - th - px * 8.0, px * 0.7, rgb(90, 70, 50));
                        let wave = (time * 4.0 + phase).sin() * px;
                        let c = banners[((h >> 3) % banners.len() as u32) as usize];
                        draw_triangle(vec2(pole_x, base - th - px * 8.0), vec2(pole_x, base - th - px * 5.0), vec2(pole_x + px * 5.0, base - th - px * 6.5 + wave), c);
                    }
                }
            } else if let Some(floor) = art("arena_floor") {
                blit_tile(&floor, r);
                if t == Terrain::Pillar {
                    if let Some(post) = art("arena_post") {
                        let ph = r.h * 0.95;
                        let pw = ph * post.width() / post.height();
                        draw_rectangle(r.x + (r.w - pw) / 2.0 + 3.0, r.y + r.h * 0.1, pw, ph * 0.9, Color::new(0.0, 0.0, 0.0, 0.3));
                        draw_texture_ex(&post, (r.x + (r.w - pw) / 2.0).round(), (r.y + r.h * 0.02).round(), WHITE, DrawTextureParams { dest_size: Some(vec2(pw.round(), ph.round())), ..Default::default() });
                    }
                }
                let th = (r.w * 0.09).max(2.0);
                let rail = rgb(150, 98, 52);
                let dark = Color::new(0.0, 0.0, 0.0, 0.25);
                if is_stand(x, y - 1) {
                    draw_rectangle(r.x, r.y + th, r.w + 1.0, th, dark);
                    draw_rectangle(r.x, r.y, r.w + 1.0, th, rail);
                }
                if is_stand(x, y + 1) {
                    draw_rectangle(r.x, r.y + r.h - th, r.w + 1.0, th, rail);
                }
                if is_stand(x - 1, y) {
                    draw_rectangle(r.x + th, r.y, th, r.h + 1.0, dark);
                    draw_rectangle(r.x, r.y, th, r.h + 1.0, rail);
                }
                if is_stand(x + 1, y) {
                    draw_rectangle(r.x + r.w - th, r.y, th, r.h + 1.0, rail);
                }
            } else {
                // Floor: four boards per tile, sawdust, worn towards the middle.
                let boards = 4;
                let bh = r.h / boards as f32;
                let wear = 1.0 - ((x as f32 - cx).powi(2) / 30.0 + (y as f32 - cy).powi(2) / 12.0).min(1.0);
                for k in 0..boards {
                    let tone = 0.86 + (hash(x, y * boards + k, 1) % 22) as f32 / 100.0 - wear * 0.1;
                    draw_rectangle(r.x, r.y + k as f32 * bh, r.w + 1.0, bh + 1.0, Color::new(0.56 * tone, 0.38 * tone, 0.21 * tone, 1.0));
                    draw_line(r.x, r.y + k as f32 * bh, r.x + r.w, r.y + k as f32 * bh, 1.0, Color::new(0.24, 0.14, 0.07, 0.75));
                    let joint = r.x + r.w * (0.2 + (hash(x, y * boards + k, 2) % 60) as f32 / 100.0);
                    draw_line(joint, r.y + k as f32 * bh, joint, r.y + (k + 1) as f32 * bh, 1.0, Color::new(0.24, 0.14, 0.07, 0.55));
                }
                for s in 0..5u32 {
                    let h = hash(x, y, 50 + s);
                    let sx = r.x + (h % 100) as f32 / 100.0 * r.w;
                    let sy = r.y + ((h >> 7) % 100) as f32 / 100.0 * r.h;
                    draw_rectangle(sx, sy, px * 0.8, px * 0.5, Color::new(0.86, 0.74, 0.5, 0.55));
                }
                if t == Terrain::Pillar {
                    // A thick wooden post with iron bands.
                    let pw = r.w * 0.42;
                    let ppx = r.x + (r.w - pw) / 2.0;
                    draw_rectangle(ppx + 3.0, r.y + r.h * 0.12, pw, r.h * 0.84, Color::new(0.0, 0.0, 0.0, 0.3));
                    draw_rectangle(ppx, r.y + r.h * 0.08, pw, r.h * 0.84, rgb(112, 72, 38));
                    draw_rectangle(ppx + pw * 0.62, r.y + r.h * 0.08, pw * 0.22, r.h * 0.84, rgb(140, 94, 52));
                    for band in [0.22, 0.78] {
                        draw_rectangle(ppx - 1.0, r.y + r.h * band, pw + 2.0, r.h * 0.06, rgb(70, 70, 78));
                    }
                    draw_rectangle(ppx - pw * 0.1, r.y + r.h * 0.04, pw * 1.2, r.h * 0.08, rgb(90, 58, 30));
                }
                // Rail and its shadow where the floor meets the stands.
                let th = (r.w * 0.09).max(2.0);
                let rail = rgb(150, 98, 52);
                let dark = Color::new(0.0, 0.0, 0.0, 0.25);
                if is_stand(x, y - 1) {
                    draw_rectangle(r.x, r.y + th, r.w + 1.0, th, dark);
                    draw_rectangle(r.x, r.y, r.w + 1.0, th, rail);
                }
                if is_stand(x, y + 1) {
                    draw_rectangle(r.x, r.y + r.h - th, r.w + 1.0, th, rail);
                }
                if is_stand(x - 1, y) {
                    draw_rectangle(r.x + th, r.y, th, r.h + 1.0, dark);
                    draw_rectangle(r.x, r.y, th, r.h + 1.0, rail);
                }
                if is_stand(x + 1, y) {
                    draw_rectangle(r.x + r.w - th, r.y, th, r.h + 1.0, rail);
                }
            }
        }
    }
}

/// A team's marker outline at the feet: an oval for your army, a diamond for enemies, a
/// flat box for allies (Settings > Team Shapes).
fn team_shape(team: Team, cx: f32, cy: f32, rx: f32, ry: f32, thick: f32, c: Color) {
    match team {
        Team::Player => draw_ellipse_lines(cx, cy, rx * 0.95, ry * 0.85, 0.0, thick, c),
        Team::Enemy => {
            let p = [vec2(cx - rx, cy), vec2(cx, cy - ry * 1.15), vec2(cx + rx, cy), vec2(cx, cy + ry * 1.15)];
            for k in 0..4 {
                draw_line(p[k].x, p[k].y, p[(k + 1) % 4].x, p[(k + 1) % 4].y, thick, c);
            }
        }
        Team::Ally => draw_rectangle_lines(cx - rx * 0.9, cy - ry, rx * 1.8, ry * 2.0, thick, c),
    }
}

/// Small filled badge in the team's shape (circle, diamond, square) with a dark outline.
fn team_badge(team: Team, x: f32, y: f32, s: f32, alpha: f32) {
    let (c, dark) = match team {
        Team::Player => (rgb(70, 140, 255), Color::new(0.02, 0.04, 0.12, alpha)),
        Team::Enemy => (rgb(235, 60, 60), Color::new(0.12, 0.02, 0.02, alpha)),
        Team::Ally => (rgb(80, 210, 110), Color::new(0.02, 0.1, 0.04, alpha)),
    };
    let c = Color::new(c.r, c.g, c.b, alpha);
    let (cx, cy, h) = (x + s / 2.0, y + s / 2.0, s / 2.0);
    match team {
        Team::Player => {
            draw_circle(cx, cy, h + 1.5, dark);
            draw_circle(cx, cy, h, c);
        }
        Team::Enemy => {
            let o = h + 2.0;
            draw_triangle(vec2(cx - o, cy), vec2(cx, cy - o), vec2(cx + o, cy), dark);
            draw_triangle(vec2(cx - o, cy), vec2(cx, cy + o), vec2(cx + o, cy), dark);
            draw_triangle(vec2(cx - h, cy), vec2(cx, cy - h), vec2(cx + h, cy), c);
            draw_triangle(vec2(cx - h, cy), vec2(cx, cy + h), vec2(cx + h, cy), c);
        }
        Team::Ally => {
            draw_rectangle(x - 1.5, y - 1.5, s + 3.0, s + 3.0, dark);
            draw_rectangle(x, y, s, s, c);
        }
    }
}

/// Row height of the action menu beside a unit: taller than other lists (easier to hit
/// with a thumb), shrinking only when a long list would not fit the screen.
fn act_row_h(u: f32, n: usize) -> f32 {
    let room = (screen_height() - u * 3.0) / n.max(1) as f32;
    (u * 2.4).min(room).max(row_h(u)).floor()
}

/// Code-drawn Transform effect over tile `r` at progress `p` (0..1): embers spiral in,
/// a white-gold flash with a pillar of light at `TRANSFORM_SWAP`, then a fire shockwave
/// and rising sparks.
pub fn draw_transform(r: Rect, p: f32, time: f32) {
    let p = p.clamp(0.0, 1.0);
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h * 0.55);
    let s = r.w;
    let ember = |a: f32| Color::new(1.0, 0.55, 0.15, a);
    let gold = |a: f32| Color::new(1.0, 0.88, 0.45, a);
    // 1. Gathering: embers on a shrinking spiral, a growing glow under the unit.
    if p < TRANSFORM_SWAP {
        let q = p / TRANSFORM_SWAP;
        draw_circle(cx, cy, s * (0.25 + 0.35 * q), Color::new(1.0, 0.45, 0.1, 0.25 * q));
        for k in 0..14 {
            let a = k as f32 / 14.0 * std::f32::consts::TAU + q * 5.0 + time * 0.5;
            let rad = s * (1.3 - 1.1 * q) * (0.8 + 0.2 * ((k * 7) % 5) as f32 / 4.0);
            let (x, y) = (cx + a.cos() * rad, cy + a.sin() * rad * 0.7);
            draw_circle(x, y, (s * 0.05).max(2.0), ember(0.4 + 0.6 * q));
            draw_circle(x, y, (s * 0.025).max(1.0), gold(1.0));
        }
    }
    // 2. Flash and pillar of light around the swap point.
    let f = 1.0 - ((p - TRANSFORM_SWAP).abs() / 0.18).min(1.0);
    if f > 0.0 {
        let pw = s * (0.3 + 0.4 * f);
        let top = r.y - s * 3.0;
        draw_rectangle(cx - pw / 2.0, top, pw, cy - top, Color::new(1.0, 0.7, 0.3, 0.4 * f));
        draw_rectangle(cx - pw / 6.0, top, pw / 3.0, cy - top, Color::new(1.0, 0.95, 0.75, 0.85 * f));
        draw_circle(cx, cy, s * (0.3 + 0.45 * f), Color::new(1.0, 0.72, 0.3, 0.55 * f));
        draw_circle(cx, cy, s * (0.15 + 0.3 * f), Color::new(1.0, 0.97, 0.85, 0.95 * f));
    }
    // 3. Shockwave and rising sparks after it.
    if p > TRANSFORM_SWAP {
        let q = (p - TRANSFORM_SWAP) / (1.0 - TRANSFORM_SWAP);
        let fade = 1.0 - q;
        let rad = s * (0.4 + 1.8 * q);
        draw_ellipse_lines(cx, cy + s * 0.25, rad, rad * 0.45, 0.0, (s * 0.09 * fade).max(1.5), ember(0.9 * fade));
        draw_ellipse_lines(cx, cy + s * 0.25, rad * 0.8, rad * 0.36, 0.0, (s * 0.05 * fade).max(1.0), gold(0.8 * fade));
        for k in 0..10 {
            let off = ((k * 37) % 10) as f32 / 10.0;
            let x = cx + (off - 0.5) * s * 1.2 + (time * 3.0 + k as f32).sin() * s * 0.05;
            let y = cy + s * 0.3 - q * s * (1.2 + off);
            draw_circle(x, y, (s * 0.06 * fade).max(1.5), ember(fade));
            draw_circle(x, y, (s * 0.03 * fade).max(1.0), gold(fade));
        }
    }
}
