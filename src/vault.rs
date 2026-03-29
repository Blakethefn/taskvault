use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize, Default)]
pub struct Frontmatter {
    #[serde(rename = "type")]
    pub note_type: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
    pub project: Option<String>,
    pub kind: Option<String>,
    pub owner: Option<String>,
    pub created: Option<String>,
    pub updated: Option<String>,
    pub current_focus: Option<String>,
    pub next_action: Option<String>,
    pub tags: Option<Vec<String>>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_yaml::Value>,
}

#[derive(Debug)]
pub struct Note {
    pub path: PathBuf,
    pub filename: String,
    pub frontmatter: Frontmatter,
    pub body: String,
}

impl Note {
    pub fn title(&self) -> &str {
        self.filename
            .strip_suffix(".md")
            .unwrap_or(&self.filename)
    }
}

pub fn parse_note(path: &Path) -> Result<Note> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    let filename = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let (frontmatter, body) = parse_frontmatter(&content);

    Ok(Note {
        path: path.to_path_buf(),
        filename,
        frontmatter,
        body,
    })
}

fn parse_frontmatter(content: &str) -> (Frontmatter, String) {
    let trimmed = content.trim_start();
    if !trimmed.starts_with("---") {
        return (Frontmatter::default(), content.to_string());
    }

    // Find the closing ---
    let after_open = &trimmed[3..];
    if let Some(close_pos) = after_open.find("\n---") {
        let yaml_str = &after_open[..close_pos];
        let body_start = close_pos + 4; // skip \n---
        let body = after_open[body_start..].trim_start_matches('\n').to_string();

        match serde_yaml::from_str::<Frontmatter>(yaml_str) {
            Ok(fm) => (fm, body),
            Err(_) => (Frontmatter::default(), content.to_string()),
        }
    } else {
        (Frontmatter::default(), content.to_string())
    }
}

pub fn list_notes(dir: &Path) -> Result<Vec<Note>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let pattern = dir.join("*.md").to_string_lossy().to_string();
    let mut notes = Vec::new();

    for entry in glob::glob(&pattern)? {
        let path = entry?;
        let filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        // Skip index files
        if filename == "tasks.md" || filename == "outputs.md" || filename == "projects.md" {
            continue;
        }

        match parse_note(&path) {
            Ok(note) => notes.push(note),
            Err(_) => continue,
        }
    }

    // Sort by filename descending (newest dates first)
    notes.sort_by(|a, b| b.filename.cmp(&a.filename));

    Ok(notes)
}

pub fn list_project_notes(dir: &Path) -> Result<Vec<Note>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut notes = Vec::new();

    // Direct .md files in the projects dir
    let pattern = dir.join("*.md").to_string_lossy().to_string();
    for entry in glob::glob(&pattern)? {
        let path = entry?;
        let filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        if filename == "projects.md" {
            continue;
        }

        match parse_note(&path) {
            Ok(note) => notes.push(note),
            Err(_) => continue,
        }
    }

    // Also check subdirectories for project hubs (e.g., 01-projects/bobbywork/bobbywork.md)
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let entry_path = entry.path();
            if entry_path.is_dir() {
                let dir_name = entry_path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let hub_path = entry_path.join(format!("{}.md", dir_name));
                if hub_path.exists() {
                    if let Ok(note) = parse_note(&hub_path) {
                        notes.push(note);
                    }
                }
            }
        }
    }

    notes.sort_by(|a, b| a.filename.cmp(&b.filename));

    Ok(notes)
}

pub fn find_note(dir: &Path, name: &str) -> Result<Option<PathBuf>> {
    let exact = dir.join(format!("{}.md", name));
    if exact.exists() {
        return Ok(Some(exact));
    }

    // Fuzzy match: find files containing the name
    let pattern = dir.join("*.md").to_string_lossy().to_string();
    for entry in glob::glob(&pattern)? {
        let path = entry?;
        let filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if filename.contains(name) {
            return Ok(Some(path));
        }
    }

    Ok(None)
}
