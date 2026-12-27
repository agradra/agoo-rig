use std::fs;
use std::path::{Path, PathBuf};

use crate::config::FolderSpec;

include!(concat!(env!("OUT_DIR"), "/embedded_icons.rs"));

/// Returns the short content hash of all embedded icon assets.
pub fn icons_hash() -> &'static str {
    ICONS_HASH
}

/// Extracts all embedded `.ico` files into `<icons_dir>/<ICONS_HASH>/`.
/// Using a content-hashed subdirectory lets Explorer pick up updated icons immediately
/// without restarting `explorer.exe`.
pub fn extract_icons(icons_dir: &Path, dry_run: bool) -> Result<usize, String> {
    let versioned_dir = icons_dir.join(ICONS_HASH);
    let mut count = 0usize;

    for (rel_str, data) in EMBEDDED_ICONS {
        let mut dest = versioned_dir.clone();
        for part in rel_str.split('/') {
            dest.push(part);
        }

        if dry_run {
            println!("  [dry-run] extract icon -> {}", dest.display());
            count += 1;
            continue;
        }

        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create icon dir {}: {e}", parent.display()))?;
        }

        fs::write(&dest, data)
            .map_err(|e| format!("Failed to write icon {}: {e}", dest.display()))?;

        count += 1;
    }

    Ok(count)
}

/// Ensures the target folder exists without modifying or deleting any existing user files,
/// then writes UTF-16 LE `desktop.ini`, sets Windows folder/file attributes, and notifies Explorer.
pub fn apply_folder(
    base_dir: &Path,
    app_dir_name: &str,
    spec: &FolderSpec,
    dry_run: bool,
) -> Result<PathBuf, String> {
    let mut target_dir = base_dir.to_path_buf();
    for part in spec.path.split('/') {
        if !part.is_empty() {
            target_dir.push(part);
        }
    }

    let existed = target_dir.exists();
    if existed && !target_dir.is_dir() {
        return Err(format!(
            "Target path exists and is not a directory: {}",
            target_dir.display()
        ));
    }

    let icon_rel_win = spec.icon.replace('/', "\\");
    let icon_resource = format!("%LOCALAPPDATA%\\{app_dir_name}\\icons\\{ICONS_HASH}\\{icon_rel_win},0");
    let ini_content = build_desktop_ini(&icon_resource, spec.display_name.as_deref());

    let status_tag = if existed { "existing" } else { "create" };
    let display_label = spec
        .display_name
        .as_deref()
        .map(|n| format!(" (표시명: {n})"))
        .unwrap_or_default();

    if dry_run {
        println!(
            "  [dry-run] [{status_tag}] {}{} -> {}",
            target_dir.display(),
            display_label,
            icon_resource
        );
        return Ok(target_dir);
    }

    if !existed {
        fs::create_dir_all(&target_dir)
            .map_err(|e| format!("Failed to create directory {}: {e}", target_dir.display()))?;
    }

    let ini_path = target_dir.join("desktop.ini");
    write_desktop_ini(&ini_path, &ini_content)?;
    set_folder_readonly(&target_dir)?;
    notify_explorer_dir(&target_dir);

    println!(
        "  [ok:{status_tag}] {}{}",
        target_dir.display(),
        display_label
    );

    Ok(target_dir)
}

/// Removes stale icon files/directories under `icons_dir` that do not match the current `ICONS_HASH`.
/// Errors are ignored on a best-effort basis in case Explorer still holds a brief lock on old icons.
pub fn cleanup_stale_icons(icons_dir: &Path, dry_run: bool) -> usize {
    if !icons_dir.exists() {
        return 0;
    }

    let entries = match fs::read_dir(icons_dir) {
        Ok(e) => e,
        Err(_) => return 0,
    };

    let mut removed = 0usize;
    for entry in entries.flatten() {
        if entry.file_name() == ICONS_HASH {
            continue;
        }
        let path = entry.path();
        if dry_run {
            println!("  [dry-run] remove stale icon entry -> {}", path.display());
            removed += 1;
            continue;
        }

        let res = if path.is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        if res.is_ok() {
            removed += 1;
        }
    }

    removed
}

/// Notifies Windows Explorer of directory/icon changes and refreshes the icon cache non-disruptively.
pub fn refresh_explorer_icon_cache(base_dir: &Path) {
    notify_explorer_dir(base_dir);

    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::{
            SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_FLUSH, SHCNF_IDLIST,
        };

        unsafe {
            SHChangeNotify(
                SHCNE_ASSOCCHANGED as i32,
                SHCNF_IDLIST | SHCNF_FLUSH,
                std::ptr::null(),
                std::ptr::null(),
            );
        }

        let _ = std::process::Command::new("ie4uinit.exe")
            .arg("-show")
            .status();
    }
}

pub fn notify_explorer_dir(dir: &Path) {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::{
            SHChangeNotify, SHCNE_UPDATEDIR, SHCNF_FLUSH, SHCNF_PATHW,
        };

        let wide: Vec<u16> = OsStr::new(dir)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        unsafe {
            SHChangeNotify(
                SHCNE_UPDATEDIR as i32,
                SHCNF_PATHW | SHCNF_FLUSH,
                wide.as_ptr() as *const _,
                std::ptr::null(),
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = dir;
    }
}

fn build_desktop_ini(icon_resource: &str, display_name: Option<&str>) -> String {
    let mut lines = Vec::with_capacity(6);
    lines.push("[.ShellClassInfo]".to_string());
    lines.push(format!("IconResource={icon_resource}"));
    if let Some(name) = display_name {
        lines.push(format!("LocalizedResourceName={name}"));
    }
    lines.push("[ViewState]".to_string());
    lines.push("Mode=".to_string());
    lines.push("Vid=".to_string());
    lines.push("FolderType=Generic".to_string());

    let mut out = lines.join("\r\n");
    out.push_str("\r\n");
    out
}

fn encode_utf16_le_with_bom(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(2 + text.len() * 2);
    bytes.push(0xFF);
    bytes.push(0xFE);
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

fn write_desktop_ini(ini_path: &Path, content: &str) -> Result<(), String> {
    // Clear existing Hidden/System/ReadOnly attributes before overwriting
    if ini_path.exists() {
        set_file_attributes(ini_path, FileAttrMode::Normal)?;
    }

    let bytes = encode_utf16_le_with_bom(content);
    fs::write(ini_path, bytes)
        .map_err(|e| format!("Failed to write {}: {e}", ini_path.display()))?;

    set_file_attributes(ini_path, FileAttrMode::HiddenSystem)?;
    Ok(())
}

enum FileAttrMode {
    Normal,
    HiddenSystem,
}

#[cfg(windows)]
fn to_wide_null(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn set_file_attributes(path: &Path, mode: FileAttrMode) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Storage::FileSystem::{
            SetFileAttributesW, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL,
            FILE_ATTRIBUTE_SYSTEM,
        };

        let wide = to_wide_null(path);
        let attrs = match mode {
            FileAttrMode::Normal => FILE_ATTRIBUTE_NORMAL,
            FileAttrMode::HiddenSystem => FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM,
        };

        let ok = unsafe { SetFileAttributesW(wide.as_ptr(), attrs) };
        if ok == 0 {
            return Err(format!(
                "SetFileAttributesW failed for {}: {}",
                path.display(),
                std::io::Error::last_os_error()
            ));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (path, mode);
        Ok(())
    }
}

fn set_folder_readonly(dir: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileAttributesW, SetFileAttributesW, FILE_ATTRIBUTE_READONLY,
            INVALID_FILE_ATTRIBUTES,
        };

        let wide = to_wide_null(dir);
        let current = unsafe { GetFileAttributesW(wide.as_ptr()) };
        if current == INVALID_FILE_ATTRIBUTES {
            return Err(format!(
                "GetFileAttributesW failed for {}: {}",
                dir.display(),
                std::io::Error::last_os_error()
            ));
        }

        let updated = current | FILE_ATTRIBUTE_READONLY;
        let ok = unsafe { SetFileAttributesW(wide.as_ptr(), updated) };
        if ok == 0 {
            return Err(format!(
                "SetFileAttributesW (+R) failed for {}: {}",
                dir.display(),
                std::io::Error::last_os_error()
            ));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = dir;
        Ok(())
    }
}
