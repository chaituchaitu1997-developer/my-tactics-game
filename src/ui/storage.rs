//! Save file location and (de)serialization.

use crate::logic::campaign::Campaign;

fn path() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    {
        // App-private internal storage; no permissions needed.
        Some(std::path::PathBuf::from("/data/data/com.tactics.emberfall/files/save.json"))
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
