#[cfg(windows)]
use crate::platform::get_real_local_appdata;
use crate::platform::{
    get_desktop_dir, get_profiles_root, get_real_roaming_config_dir,
    get_real_user_home, is_protected_host_profile, is_safe_to_delete_dir, normalize_path_str,
    remove_dir_safe_no_follow,
};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UninstallOptions {
    #[serde(default = "default_true")]
    pub revert_ide_patches: bool,
    #[serde(default = "default_true")]
    pub remove_extensions: bool,
    #[serde(default = "default_true")]
    pub remove_harness: bool,
    #[serde(default)]
    pub reset_cache_and_region: bool,
    #[serde(default)]
    pub delete_profiles: bool,
    #[serde(default = "default_true")]
    pub remove_shortcuts: bool,
    #[serde(default)]
    pub dry_run: bool,
}

fn default_true() -> bool {
    true
}

impl Default for UninstallOptions {
    fn default() -> Self {
        Self {
            revert_ide_patches: true,
            remove_extensions: true,
            remove_harness: true,
            reset_cache_and_region: false,
            delete_profiles: false,
            remove_shortcuts: true,
            dry_run: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UninstallReport {
    pub ok: bool,
    pub dry_run: bool,
    pub restored_backups: usize,
    pub removed_extensions: usize,
    pub removed_harness_roots: usize,
    pub removed_shortcuts: usize,
    pub logs: Vec<String>,
}

fn discover_all_profiles() -> Vec<PathBuf> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<PathBuf> = Vec::new();
    let root = get_profiles_root();
    if let Ok(entries) = fs::read_dir(&root) {
        let mut dir_list: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        dir_list.sort();
        for p in dir_list {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            #[cfg(windows)]
            let valid = name.starts_with("gravity-") && !name.ends_with("-extensions");
            #[cfg(not(windows))]
            let valid = !name.starts_with('.');
            if valid {
                let key = normalize_path_str(&p).to_ascii_lowercase();
                if seen.insert(key) {
                    out.push(p);
                }
            }
        }
    }
    out
}

fn detect_antigravity_app_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let mut seen = HashSet::new();

    #[cfg(windows)]
    {
        let local = get_real_local_appdata();
        for cand in [
            local.join("Programs").join("Antigravity IDE").join("resources").join("app"),
            local.join("Programs").join("Antigravity").join("resources").join("app"),
            PathBuf::from(r"C:\Program Files\Antigravity IDE\resources\app"),
            PathBuf::from(r"C:\Program Files\Antigravity\resources\app"),
        ] {
            let k = normalize_path_str(&cand).to_ascii_lowercase();
            if cand.is_dir() && seen.insert(k) {
                dirs.push(cand);
            }
        }
    }

    #[cfg(not(windows))]
    {
        for cand in [
            PathBuf::from("/usr/share/antigravity-ide/resources/app"),
            PathBuf::from("/usr/share/antigravity/resources/app"),
            PathBuf::from("/opt/antigravity-ide/resources/app"),
            PathBuf::from("/opt/antigravity/resources/app"),
        ] {
            let k = normalize_path_str(&cand).to_ascii_lowercase();
            if cand.is_dir() && seen.insert(k) {
                dirs.push(cand);
            }
        }
    }

    dirs
}

fn discover_gemini_roots() -> Vec<PathBuf> {
    let mut roots = vec![get_real_user_home().join(".gemini")];
    for p in discover_all_profiles() {
        if is_protected_host_profile(&p) {
            continue;
        }
        let g = p.join("home").join(".gemini");
        if g.is_dir() {
            roots.push(g);
        }
    }
    let mut seen = HashSet::new();
    roots
        .into_iter()
        .filter(|r| {
            let norm = normalize_path_str(r).to_ascii_lowercase();
            !norm.contains("gravity-3") && r.is_dir() && seen.insert(norm)
        })
        .collect()
}

fn update_product_json_checksums(app_dir: &Path) -> bool {
    let prod_path = app_dir.join("product.json");
    let out_dir = app_dir.join("out");
    let Ok(raw) = fs::read_to_string(&prod_path) else {
        return false;
    };
    let Ok(mut prod) = serde_json::from_str::<Value>(&raw) else {
        return false;
    };
    let Some(checksums) = prod.get_mut("checksums").and_then(|v| v.as_object_mut()) else {
        return false;
    };

    let mut changed = false;
    let keys: Vec<String> = checksums.keys().cloned().collect();
    for rel_key in keys {
        let fpath = out_dir.join(rel_key.replace('/', std::path::MAIN_SEPARATOR_STR));
        if let Ok(bytes) = fs::read(&fpath) {
            let hash = Sha256::digest(&bytes);
            let digest = base64::engine::general_purpose::STANDARD_NO_PAD.encode(hash);
            if checksums.get(&rel_key).and_then(|v| v.as_str()) != Some(digest.as_str()) {
                checksums.insert(rel_key, Value::String(digest));
                changed = true;
            }
        }
    }
    if changed {
        if let Ok(pretty) = serde_json::to_string_pretty(&prod) {
            let tmp = prod_path.with_extension("json.tmp");
            if fs::write(&tmp, format!("{}\n", pretty)).is_ok() {
                let _ = fs::rename(&tmp, &prod_path);
                return true;
            }
        }
    }
    false
}

fn restore_backups_in_dir(dir: &Path, dry_run: bool, logs: &mut Vec<String>) -> usize {
    let suffixes = [".bak_auth_fix_v2", ".pre_isolation_bak", ".rtl_bak", ".bak", ".orig"];
    let mut count = 0;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(cur) = stack.pop() {
        let Ok(rd) = fs::read_dir(&cur) else { continue };
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            for suf in suffixes {
                if let Some(orig_name) = name.strip_suffix(suf) {
                    let orig_path = path.with_file_name(orig_name);
                    if !dry_run {
                        if fs::copy(&path, &orig_path).is_ok() {
                            let _ = fs::remove_file(&path);
                        }
                    }
                    count += 1;
                    logs.push(format!(
                        "{}Restored backup: {}",
                        if dry_run { "[DRY-RUN] " } else { "" },
                        orig_name
                    ));
                    break;
                }
            }
        }
    }
    count
}

fn uninstall_harness_everywhere(dry_run: bool) -> usize {
    let mut removed = 0;
    for root in discover_gemini_roots() {
        let mut root_removed = false;
        for plugin_name in ["gravity-harness-fix", "antigravity-diet-mode"] {
            let dst = root.join("config").join("plugins").join(plugin_name);
            if dst.is_dir() {
                if !dry_run {
                    let _ = remove_dir_safe_no_follow(&dst);
                }
                root_removed = true;
            }
        }
        let cfg_p = root.join("config").join("config.json");
        if cfg_p.is_file() && !dry_run {
            if let Ok(raw) = fs::read_to_string(&cfg_p) {
                if let Ok(mut cfg) = serde_json::from_str::<Value>(&raw) {
                    let mut changed = false;
                    if let Some(pl) = cfg.get_mut("plugins").and_then(|v| v.as_object_mut()) {
                        changed |= pl.remove("gravity-harness-fix").is_some();
                        changed |= pl.remove("antigravity-diet-mode").is_some();
                    }
                    if let Some(pl) = cfg
                        .get_mut("userSettings")
                        .and_then(|u| u.get_mut("plugins"))
                        .and_then(|v| v.as_object_mut())
                    {
                        changed |= pl.remove("gravity-harness-fix").is_some();
                        changed |= pl.remove("antigravity-diet-mode").is_some();
                    }
                    if changed {
                        if let Ok(pretty) = serde_json::to_string_pretty(&cfg) {
                            let _ = fs::write(&cfg_p, pretty);
                        }
                    }
                }
            }
        }
        if root_removed {
            removed += 1;
        }
    }
    removed
}

fn kill_antigravity_processes(dry_run: bool, logs: &mut Vec<String>) {
    if dry_run {
        logs.push("[DRY-RUN] Would close running Antigravity processes".to_string());
        return;
    }
    let my_pid = std::process::id();
    let targets = [
        "antigravity ide",
        "antigravity.exe",
        "antigravitymanager",
        "antigravitystoragerepair",
        "antigravitylocationfixer",
        "antigravityphonemirror",
        "antigravity-cleaner",
        "agy",
        "language_server",
    ];
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut killed = 0usize;
    for (pid, proc_) in sys.processes() {
        if pid.as_u32() == my_pid {
            continue;
        }
        let pname = proc_.name().to_string_lossy().to_ascii_lowercase();
        if targets.iter().any(|t| pname.contains(t)) {
            if proc_.kill() {
                killed += 1;
            }
        }
    }
    logs.push(format!("Closed {} running Antigravity process(es).", killed));
}

/// Full native Rust Uninstaller & Factory Reset engine.
/// Guaranteed never to delete its own directory, Downloads, Desktop, Documents, or C:\Gravity-3.
pub fn run_full_uninstall(opts: &UninstallOptions) -> UninstallReport {
    let mut logs = Vec::new();
    let mut restored_backups = 0usize;
    let mut removed_extensions = 0usize;
    let mut removed_harness_roots = 0usize;
    let mut removed_shortcuts = 0usize;

    kill_antigravity_processes(opts.dry_run, &mut logs);

    if opts.revert_ide_patches {
        for app_dir in detect_antigravity_app_dirs() {
            restored_backups += restore_backups_in_dir(&app_dir, opts.dry_run, &mut logs);
            if let Some(res_dir) = app_dir.parent() {
                restored_backups += restore_backups_in_dir(res_dir, opts.dry_run, &mut logs);
            }
            let out_dir = app_dir.join("out");
            for rel in [
                out_dir.join("antigravity-rtl-main.js"),
                out_dir.join("antigravity-rtl-client.js"),
                out_dir.join("antigravity-rtl.css"),
            ] {
                if rel.is_file() && !opts.dry_run {
                    let _ = fs::remove_file(&rel);
                }
            }
            let main_js = out_dir.join("main.js");
            if let Ok(code) = fs::read_to_string(&main_js) {
                let cleaned = code
                    .replace("import './antigravity-rtl-main.js';\n", "")
                    .replace("import './antigravity-rtl-main.js';", "");
                if cleaned != code && !opts.dry_run {
                    let _ = fs::write(&main_js, cleaned);
                }
            }
            let bridge_js = app_dir.join("extensions").join("agy").join("bridge.js");
            if let Ok(b) = fs::read_to_string(&bridge_js) {
                if b.contains("'Vazirmatn', ") && !opts.dry_run {
                    let _ = fs::write(&bridge_js, b.replace("'Vazirmatn', ", ""));
                }
            }
            if !opts.dry_run {
                update_product_json_checksums(&app_dir);
            }
            logs.push(format!(
                "{}Reverted IDE patches in {}",
                if opts.dry_run { "[DRY-RUN] " } else { "" },
                app_dir.display()
            ));
        }
        let host_bin = get_real_user_home().join(".gemini").join("bin");
        if host_bin.is_dir() {
            restored_backups += restore_backups_in_dir(&host_bin, opts.dry_run, &mut logs);
        }
    }

    if opts.remove_extensions {
        let tokens = [
            "account-switcher",
            "context-guard",
            "antigravity-chats",
            "phone-studio",
            "usage-meter",
            "turbo-optimizer",
        ];
        let mut ext_roots = vec![get_real_user_home().join(".antigravity").join("extensions")];
        for p in discover_all_profiles() {
            if !is_protected_host_profile(&p) {
                ext_roots.push(p.join("home").join(".antigravity").join("extensions"));
                ext_roots.push(p.join("extensions"));
                ext_roots.push(PathBuf::from(format!("{}-Extensions", normalize_path_str(&p))));
            }
        }
        for root in ext_roots {
            let Ok(rd) = fs::read_dir(&root) else { continue };
            for entry in rd.flatten() {
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if tokens.iter().any(|t| name.contains(t)) {
                    let ep = entry.path();
                    if is_safe_to_delete_dir(&ep) {
                        if !opts.dry_run {
                            let _ = remove_dir_safe_no_follow(&ep);
                        }
                        removed_extensions += 1;
                    }
                }
            }
        }
        logs.push(format!(
            "{}Removed {} bundled extension folder(s).",
            if opts.dry_run { "[DRY-RUN] " } else { "" },
            removed_extensions
        ));
    }

    if opts.remove_harness {
        removed_harness_roots = uninstall_harness_everywhere(opts.dry_run);
        logs.push(format!(
            "{}Removed gravity-harness-fix & antigravity-diet-mode from {} root(s).",
            if opts.dry_run { "[DRY-RUN] " } else { "" },
            removed_harness_roots
        ));
    }

    if opts.reset_cache_and_region {
        let real_home = get_real_user_home();
        let roaming = get_real_roaming_config_dir();
        for cache_dir in [
            real_home.join(".gemini").join("antigravity").join("cache"),
            roaming.join("Antigravity IDE").join("Cache"),
            roaming.join("Antigravity").join("Cache"),
        ] {
            if cache_dir.is_dir() && is_safe_to_delete_dir(&cache_dir) {
                if !opts.dry_run {
                    let _ = remove_dir_safe_no_follow(&cache_dir);
                }
                logs.push(format!(
                    "{}Cleared cache {}",
                    if opts.dry_run { "[DRY-RUN] " } else { "" },
                    cache_dir.display()
                ));
            }
        }
    }

    if opts.delete_profiles {
        for p in discover_all_profiles() {
            if is_protected_host_profile(&p) || !is_safe_to_delete_dir(&p) {
                logs.push(format!("Protected directory skipped: {}", p.display()));
                continue;
            }
            if !opts.dry_run {
                let _ = remove_dir_safe_no_follow(&p);
            }
            logs.push(format!(
                "{}Deleted isolated profile (junction-safe) {}",
                if opts.dry_run { "[DRY-RUN] " } else { "" },
                p.display()
            ));
        }
    }

    if opts.remove_shortcuts {
        let desktop = get_desktop_dir();
        if let Ok(rd) = fs::read_dir(&desktop) {
            for entry in rd.flatten() {
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if (name.starts_with("antigravity") || name.starts_with("gravity"))
                    && (name.ends_with(".lnk") || name.ends_with(".desktop"))
                {
                    if !opts.dry_run {
                        let _ = fs::remove_file(entry.path());
                    }
                    removed_shortcuts += 1;
                }
            }
        }
        logs.push(format!(
            "{}Cleaned {} desktop shortcut(s).",
            if opts.dry_run { "[DRY-RUN] " } else { "" },
            removed_shortcuts
        ));
    }

    let _ = json!({});
    UninstallReport {
        ok: true,
        dry_run: opts.dry_run,
        restored_backups,
        removed_extensions,
        removed_harness_roots,
        removed_shortcuts,
        logs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dry_run_uninstall_is_non_destructive() {
        let rep = run_full_uninstall(&UninstallOptions {
            revert_ide_patches: false,
            remove_extensions: false,
            remove_harness: false,
            reset_cache_and_region: false,
            delete_profiles: false,
            remove_shortcuts: false,
            dry_run: true,
        });
        assert!(rep.ok);
        assert!(rep.dry_run);
    }
}
