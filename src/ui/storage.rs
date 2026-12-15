//! Save file location and (de)serialization.

use crate::logic::campaign::Campaign;

fn path() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    {
        // App-private internal storage; no permissions needed.
        // The Test APK has its own app id (and so its own saves).
        let pkg = if cfg!(feature = "test-build") { "com.tactics.test.emberfall" } else { "com.tactics.emberfall" };
        Some(std::path::PathBuf::from(format!("/data/data/{}/files/save.json", pkg)))
    }
    #[cfg(not(target_os = "android"))]
    {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
        Some(std::path::PathBuf::from(home).join(".emberfall").join("save.json"))
    }
}

/// How many chapter backups to keep (save.bak1 is the newest).
const BACKUPS: usize = 3;

fn backup_path(p: &std::path::Path, n: usize) -> std::path::PathBuf {
    p.with_extension(format!("bak{}", n))
}

/// Chapter stored in a save file, if it can be read.
fn chapter_of(p: &std::path::Path) -> Option<u64> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()?;
    v.get("chapter")?.as_u64()
}

pub fn save(c: &Campaign) {
    let Some(p) = path() else { return };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let Ok(json) = serde_json::to_string(c) else { return };
    // Keep the last few chapters as backups: rotate once per new chapter.
    let newest = backup_path(&p, 1);
    if chapter_of(&newest) != Some(c.chapter as u64) {
        for n in (1..BACKUPS).rev() {
            let _ = std::fs::rename(backup_path(&p, n), backup_path(&p, n + 1));
        }
        let _ = std::fs::write(&newest, &json);
    }
    let tmp = p.with_extension("tmp");
    if std::fs::write(&tmp, json).is_ok() {
        let _ = std::fs::rename(&tmp, &p);
    }
}

fn read_campaign(p: &std::path::Path) -> Option<Campaign> {
    let data = std::fs::read_to_string(p).ok()?;
    let mut c: Campaign = serde_json::from_str(&data).ok()?;
    c.upgrade();
    Some(c)
}

/// Loads the save; if it is missing or damaged, falls back to the newest backup.
pub fn load() -> Option<Campaign> {
    let p = path()?;
    read_campaign(&p).or_else(|| (1..=BACKUPS).find_map(|n| read_campaign(&backup_path(&p, n))))
}

pub fn delete() {
    if let Some(p) = path() {
        let _ = std::fs::remove_file(&p);
        for n in 1..=BACKUPS {
            let _ = std::fs::remove_file(backup_path(&p, n));
        }
    }
}

fn profile_path() -> Option<std::path::PathBuf> {
    path().map(|p| p.with_file_name("profile.json"))
}

pub fn save_profile(p: &crate::logic::profile::Profile) {
    let Some(path) = profile_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(p) {
        let tmp = path.with_extension("tmp");
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

pub fn load_profile() -> crate::logic::profile::Profile {
    profile_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

// ---------------------------------------------------------------- save slots

/// Manual save slots (on top of the automatic save).
pub const SLOTS: usize = 3;

/// A manual save: the campaign (with the battle, if saved mid-battle) and when.
#[derive(serde::Serialize, serde::Deserialize)]
struct SlotFile {
    saved_at: u64,
    campaign: Campaign,
}

/// What a slot holds, for the Save / Load list.
#[derive(Clone)]
pub struct SlotInfo {
    pub chapter: usize,
    pub title: &'static str,
    /// Turn number when saved mid-battle.
    pub turn: Option<u32>,
    pub saved_at: u64,
}

fn slot_path(n: usize) -> Option<std::path::PathBuf> {
    path().map(|p| p.with_file_name(format!("slot{}.json", n + 1)))
}

fn read_slot(n: usize) -> Option<SlotFile> {
    serde_json::from_str(&std::fs::read_to_string(slot_path(n)?).ok()?).ok()
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Writes the campaign to slot `n`. Returns false if it could not be written.
pub fn save_slot(n: usize, c: &Campaign) -> bool {
    let Some(p) = slot_path(n) else { return false };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let Ok(json) = serde_json::to_string(&SlotFile { saved_at: now(), campaign: c.clone() }) else { return false };
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, json).is_ok() && std::fs::rename(&tmp, &p).is_ok()
}

pub fn load_slot(n: usize) -> Option<Campaign> {
    let mut c = read_slot(n)?.campaign;
    c.upgrade();
    Some(c)
}

pub fn slot_info(n: usize) -> Option<SlotInfo> {
    let f = read_slot(n)?;
    let c = &f.campaign;
    Some(SlotInfo {
        chapter: c.chapter,
        title: crate::logic::campaign::chapter(c.chapter.min(crate::logic::campaign::CHAPTER_COUNT - 1)).title,
        turn: c.suspended.as_ref().map(|s| s.battle.turn),
        saved_at: f.saved_at,
    })
}

/// Seconds east of UTC for the device's time zone at `secs` (0 if unknown).
#[cfg(not(target_arch = "wasm32"))]
fn utc_offset(secs: u64) -> i64 {
    let t = secs as libc::time_t;
    // SAFETY: localtime_r only writes into the tm we pass it.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut tm).is_null() {
            0
        } else {
            tm.tm_gmtoff as i64
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn utc_offset(_secs: u64) -> i64 {
    0
}

/// When a slot was saved, in the device's local time, e.g. "28 Nov 2026, 21:35"
/// (UTC, marked as such, where the time zone is unknown).
pub fn format_time(secs: u64) -> String {
    let off = utc_offset(secs);
    let zone = if cfg!(target_arch = "wasm32") { " UTC" } else { "" };
    let local = (secs as i64 + off).max(0) as u64;
    let days = (local / 86_400) as i64;
    let rem = local % 86_400;
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{} {} {}, {:02}:{:02}{}", d, MONTHS[(m - 1) as usize], y, rem / 3600, rem % 3600 / 60, zone)
}

/// Today's day number in local time (days since 1970), for the Daily Challenge.
pub fn today() -> u64 {
    let s = now();
    ((s as i64 + utc_offset(s)).max(0) as u64) / 86_400
}

/// What the automatic save holds (shown read-only in Load Game), dated by the file.
pub fn autosave_info() -> Option<SlotInfo> {
    let p = path()?;
    let c: Campaign = serde_json::from_str(&std::fs::read_to_string(&p).ok()?).ok()?;
    let saved_at = std::fs::metadata(&p).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    Some(SlotInfo {
        chapter: c.chapter,
        title: crate::logic::campaign::chapter(c.chapter.min(crate::logic::campaign::CHAPTER_COUNT - 1)).title,
        turn: c.suspended.as_ref().map(|s| s.battle.turn),
        saved_at,
    })
}

/// Removes manual save slot `n`.
pub fn delete_slot(n: usize) -> bool {
    slot_path(n).is_some_and(|p| std::fs::remove_file(p).is_ok())
}
