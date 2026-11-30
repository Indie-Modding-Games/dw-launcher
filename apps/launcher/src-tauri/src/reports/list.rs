use std::fs;
use std::path::{Path, PathBuf};

use super::Report;
use crate::failure::{code, Failure, Result};

pub fn list(reports: &Path) -> Vec<Report> {
    let Ok(entries) = fs::read_dir(reports) else { return Vec::new() };
    let mut found: Vec<Report> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let (bytes, files) = measure(&entry.path());
            Some(Report { created: created(&name), name, bytes, files })
        })
        .collect();
    // The names start with the date, so the name order is the date order.
    found.sort_by(|a, b| b.name.cmp(&a.name));
    found
}

pub(super) fn created(name: &str) -> String {
    let (Some(day), Some(clock)) = (name.get(..8), name.get(9..15)) else { return String::new() };
    let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
    if !digits(day) || !digits(clock) || name.as_bytes()[8] != b'-' {
        return String::new();
    }
    format!("{}-{}-{} {}:{}:{}", &day[..4], &day[4..6], &day[6..], &clock[..2], &clock[2..4], &clock[4..])
}

fn measure(folder: &Path) -> (u64, u32) {
    let mut total = (0, 0);
    let Ok(entries) = fs::read_dir(folder) else { return total };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_file() {
            total.0 += entry.metadata().map_or(0, |m| m.len());
            total.1 += 1;
        } else if kind.is_dir() {
            let inner = measure(&entry.path());
            total = (total.0 + inner.0, total.1 + inner.1);
        }
    }
    total
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0', ':'])
}

pub(super) fn pick(reports: &Path, name: Option<&str>) -> Result<(String, PathBuf)> {
    let name = match name {
        Some(name) if !valid_name(name) => return Err(Failure::io(format!("not a report name: {name}"))),
        Some(name) => name.to_string(),
        None => list(reports).into_iter().next().ok_or_else(|| Failure::new(code::NO_REPORTS, ""))?.name,
    };
    let folder = reports.join(&name);
    // A link is never a report (it could lead out of the reports folder): the check does not follow it.
    if fs::symlink_metadata(&folder).is_ok_and(|meta| meta.is_dir()) {
        Ok((name, folder))
    } else {
        Err(Failure::new(code::NO_REPORTS, name))
    }
}
