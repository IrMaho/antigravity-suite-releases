use std::env;
use std::path::{Path, PathBuf};

pub fn normalize_path_str(p: &Path) -> String {
    let s = p.to_string_lossy().to_string();
    #[cfg(windows)]
    {
        s.replace('/', "\\").trim_end_matches('\\').to_string()
    }
    #[cfg(not(windows))]
    {
        if s == "/" {
            s
        } else {
            s.trim_end_matches('/').to_string()
        }
    }
}

pub fn same_path(a: &Path, b: &Path) -> bool {
    let na = normalize_path_str(a);
    let nb = normalize_path_str(b);
    #[cfg(windows)]
    {
        na.eq_ignore_ascii_case(&nb)
    }
    #[cfg(not(windows))]
    {
        na == nb
    }
}

/// Strictly protects the host session C:\Gravity-3 on Windows.
pub fn is_protected_host_profile(path: &Path) -> bool {
    #[cfg(windows)]
    {
        let norm = normalize_path_str(path);
        norm.eq_ignore_ascii_case(r"C:\Gravity-3")
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        false
    }
}

pub fn get_real_user_home() -> PathBuf {
    if let Ok(rh) = env::var("ANTIGRAVITY_REAL_HOME") {
        let p = PathBuf::from(rh.trim());
        if p.is_dir() {
            return p;
        }
    }
    #[cfg(windows)]
    {
        if let Ok(user) = env::var("USERNAME") {
            let drive = env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
            let cand = PathBuf::from(format!(r"{}\Users\{}", drive, user));
            if cand.is_dir() {
                return cand;
            }
        }
    }
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

pub fn get_real_local_appdata() -> PathBuf {
    let real_home = get_real_user_home();
    #[cfg(windows)]
    {
        let cand = real_home.join("AppData").join("Local");
        if cand.is_dir() {
            return cand;
        }
        dirs::data_local_dir().unwrap_or(cand)
    }
    #[cfg(not(windows))]
    {
        real_home.join(".local").join("share")
    }
}

pub fn get_real_roaming_config_dir() -> PathBuf {
    let real_home = get_real_user_home();
    #[cfg(windows)]
    {
        real_home.join("AppData").join("Roaming")
    }
    #[cfg(not(windows))]
    {
        real_home.join(".config")
    }
}

pub fn get_desktop_dir() -> PathBuf {
    let real_home = get_real_user_home();
    let d = real_home.join("Desktop");
    if d.is_dir() {
        return d;
    }
    dirs::desktop_dir().unwrap_or(d)
}

pub fn get_profiles_root() -> PathBuf {
    #[cfg(windows)]
    {
        PathBuf::from(r"C:\")
    }
    #[cfg(not(windows))]
    {
        get_real_user_home().join("Antigravity-Profiles")
    }
}

/// Returns `true` if `p` is a symlink or Windows NTFS reparse point / junction without following it.
pub fn is_reparse_point(p: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        std::fs::symlink_metadata(p)
            .map(|m| (m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0)
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        std::fs::symlink_metadata(p)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
    }
}

/// Hard safety guard against deleting user data directories (`Downloads`, `Desktop`, `Documents`, etc.),
/// system roots, the current executable's folder, or protected host profile `C:\Gravity-3`.
pub fn is_safe_to_delete_dir(dir: &Path) -> bool {
    let abs = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let norm = normalize_path_str(&abs);
    let norm_raw = normalize_path_str(dir);

    for cand in [&norm, &norm_raw] {
        if cand.is_empty() || cand == "/" {
            return false;
        }
        #[cfg(windows)]
        {
            let low = cand.to_ascii_lowercase();
            if low.len() <= 3 && low.as_bytes().get(1) == Some(&b':') {
                return false;
            }
            if matches!(
                low.as_str(),
                r"c:\users"
                    | r"c:\windows"
                    | r"c:\program files"
                    | r"c:\program files (x86)"
                    | r"c:\programdata"
                    | r"c:\gravity-3"
            ) {
                return false;
            }
        }
        #[cfg(not(windows))]
        {
            if matches!(
                cand.as_str(),
                "/" | "/home" | "/users" | "/root" | "/opt" | "/usr" | "/bin" | "/etc" | "/var" | "/tmp"
            ) {
                return false;
            }
        }
    }

    if is_protected_host_profile(dir) || is_protected_host_profile(&abs) {
        return false;
    }

    // Never allow deleting the directory containing the running uninstaller binary (e.g. Downloads)
    if let Ok(exe) = env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            if same_path(dir, exe_dir) || same_path(&abs, exe_dir) {
                return false;
            }
        }
    }

    let real_home = get_real_user_home();
    let local_app = get_real_local_appdata();
    let roaming_app = get_real_roaming_config_dir();
    let mut protected_dirs = vec![
        real_home.clone(),
        local_app,
        roaming_app,
        get_desktop_dir(),
        real_home.join("Downloads"),
        real_home.join("Documents"),
        real_home.join("Pictures"),
        real_home.join("Music"),
        real_home.join("Videos"),
        real_home.join("AppData"),
    ];
    if let Some(dl) = dirs::download_dir() {
        protected_dirs.push(dl);
    }
    if let Some(doc) = dirs::document_dir() {
        protected_dirs.push(doc);
    }
    if let Some(desk) = dirs::desktop_dir() {
        protected_dirs.push(desk);
    }

    for p in protected_dirs {
        if same_path(dir, &p) || same_path(&abs, &p) {
            return false;
        }
    }
    true
}

/// Safely removes a directory tree without ever traversing or deleting targets of NTFS junctions or symlinks.
pub fn remove_dir_safe_no_follow(dir: &Path) -> bool {
    if !dir.exists() || is_reparse_point(dir) || !is_safe_to_delete_dir(dir) {
        return false;
    }
    if let Ok(rd) = std::fs::read_dir(dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if is_reparse_point(&p) {
                // Only unlink the junction/symlink itself; never touch target contents
                let _ = std::fs::remove_dir(&p).or_else(|_| std::fs::remove_file(&p));
                continue;
            }
            if let Ok(meta) = std::fs::symlink_metadata(&p) {
                if meta.is_dir() {
                    remove_dir_safe_no_follow(&p);
                } else {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
    }
    std::fs::remove_dir(dir).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_deletes_user_downloads_desktop_exe_dir_or_gravity_3() {
        let home = get_real_user_home();
        assert!(!is_safe_to_delete_dir(&home));
        assert!(!is_safe_to_delete_dir(&home.join("Downloads")));
        assert!(!is_safe_to_delete_dir(&home.join("Desktop")));
        assert!(!is_safe_to_delete_dir(&home.join("Documents")));
        if let Ok(exe) = env::current_exe() {
            if let Some(ed) = exe.parent() {
                assert!(!is_safe_to_delete_dir(ed));
            }
        }
        #[cfg(windows)]
        {
            assert!(!is_safe_to_delete_dir(Path::new(r"C:\")));
            assert!(!is_safe_to_delete_dir(Path::new(r"C:\Users")));
            assert!(!is_safe_to_delete_dir(Path::new(r"C:\Gravity-3")));
        }
    }

    #[test]
    fn junction_safe_delete_preserves_target_downloads_files() {
        let base = env::temp_dir().join(format!("ag_uninst_os_safe_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let prof = base.join("profile");
        let prof_home = prof.join("home");
        let fake_downloads = base.join("Downloads");
        std::fs::create_dir_all(&prof_home).unwrap();
        std::fs::create_dir_all(&fake_downloads).unwrap();
        let kept = fake_downloads.join("user_archive.zip");
        std::fs::write(&kept, b"important user data").unwrap();

        let link_path = prof_home.join("Downloads");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let status = std::process::Command::new("cmd")
                .args([
                    "/c",
                    "mklink",
                    "/J",
                    &normalize_path_str(&link_path),
                    &normalize_path_str(&fake_downloads),
                ])
                .creation_flags(0x0800_0000)
                .status()
                .unwrap();
            assert!(status.success());
        }
        #[cfg(not(windows))]
        {
            std::os::unix::fs::symlink(&fake_downloads, &link_path).unwrap();
        }

        assert!(is_reparse_point(&link_path));
        assert!(remove_dir_safe_no_follow(&prof));
        assert!(!prof.exists());
        assert!(kept.is_file(), "junction target file MUST remain untouched");

        let _ = std::fs::remove_dir_all(&base);
    }
}
