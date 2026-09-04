use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Entry {
    pub name: String,
    pub size_display: String,
    pub modified: String,
    pub is_dir: bool,
}

fn seven_zip_bin() -> Result<&'static str, String> {
    for candidate in ["7z", "7za", "7zr"] {
        if Command::new(candidate).arg("--help").output().is_ok() {
            return Ok(candidate);
        }
    }
    Err("7z binary not found. Install p7zip-full (Debian/Ubuntu) or p7zip (Fedora/Arch).".into())
}

pub fn list_entries(path: &Path) -> Result<Vec<Entry>, String> {
    let bin = seven_zip_bin()?;
    let output = Command::new(bin)
        .arg("l")
        .arg("-slt")
        .arg(path)
        .output()
        .map_err(|e| e.to_string())?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut entries = Vec::new();

    let mut name = String::new();
    let mut size = String::new();
    let mut modified = String::new();
    let mut is_dir = false;
    let mut in_entry = false;

    for line in stdout.lines() {
        if line.starts_with("Path = ") && in_entry {
            push_entry(&mut entries, &name, &size, &modified, is_dir);
        }
        if let Some(v) = line.strip_prefix("Path = ") {
            name = v.to_string();
            in_entry = true;
        } else if let Some(v) = line.strip_prefix("Size = ") {
            size = v.to_string();
        } else if let Some(v) = line.strip_prefix("Modified = ") {
            modified = v.to_string();
        } else if let Some(v) = line.strip_prefix("Attributes = ") {
            is_dir = v.contains('D');
        }
    }
    if in_entry {
        push_entry(&mut entries, &name, &size, &modified, is_dir);
    }

    entries.retain(|e| !e.name.is_empty());
    Ok(entries)
}

fn push_entry(entries: &mut Vec<Entry>, name: &str, size: &str, modified: &str, is_dir: bool) {
    let size_display = if is_dir || size.is_empty() {
        String::new()
    } else {
        human_size(size.parse::<u64>().unwrap_or(0))
    };
    entries.push(Entry {
        name: name.to_string(),
        size_display,
        modified: modified.to_string(),
        is_dir,
    });
}

pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

pub fn extract(archive: &Path, dest: &Path) -> Result<(), String> {
    let bin = seven_zip_bin()?;
    let output = Command::new(bin)
        .arg("x")
        .arg(archive)
        .arg(format!("-o{}", dest.display()))
        .arg("-y")
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub fn level_to_mx(level_index: i32) -> u8 {
    match level_index {
        0 => 1,
        2 => 9,
        _ => 5,
    }
}

pub fn format_extension(format: &str) -> &'static str {
    match format {
        "zip" => "zip",
        "tar" => "tar",
        "gzip" => "gz",
        _ => "7z",
    }
}

pub fn create(
    archive: &Path,
    sources: &[PathBuf],
    format: &str,
    mx_level: u8,
    password: Option<&str>,
) -> Result<(), String> {
    if format == "gzip" && sources.len() > 1 {
        return Err("gzip-single-file".into());
    }

    let bin = seven_zip_bin()?;
    let mut cmd = Command::new(bin);
    cmd.arg("a")
        .arg(format!("-t{format}"))
        .arg(format!("-mx{mx_level}"))
        .arg(archive);

    if let Some(pw) = password {
        if !pw.is_empty() {
            cmd.arg(format!("-p{pw}"));
            if format == "7z" {
                cmd.arg("-mhe=on");
            }
        }
    }

    for src in sources {
        cmd.arg(src);
    }
    let output = cmd.output().map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}