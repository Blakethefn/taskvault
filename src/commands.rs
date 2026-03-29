use anyhow::{Context, Result};
use chrono::Local;
use std::fs;
use std::path::Path;

use crate::config::Config;
use crate::formatter;
use crate::vault;

pub fn list_tasks(config: &Config, all: bool) -> Result<()> {
    let dir = config.vault_path().join(config.tasks_dir());
    let notes = vault::list_notes(&dir)?;

    let filtered: Vec<_> = if all {
        notes
    } else {
        notes
            .into_iter()
            .filter(|n| {
                let status = n.frontmatter.status.as_deref().unwrap_or("");
                status != "done" && status != "completed"
            })
            .collect()
    };

    formatter::print_task_list(&filtered);
    Ok(())
}

pub fn list_outputs(config: &Config, limit: usize) -> Result<()> {
    let dir = config.vault_path().join(config.outputs_dir());
    let notes = vault::list_notes(&dir)?;

    let limited: Vec<_> = notes.into_iter().take(limit).collect();
    formatter::print_output_list(&limited);
    Ok(())
}

pub fn list_projects(config: &Config) -> Result<()> {
    let dir = config.vault_path().join(config.projects_dir());
    let notes = vault::list_project_notes(&dir)?;
    formatter::print_project_list(&notes);
    Ok(())
}

pub fn show_note(config: &Config, category: &str, name: &str) -> Result<()> {
    let subdir = match category {
        "task" | "tasks" => config.tasks_dir(),
        "output" | "outputs" => config.outputs_dir(),
        "project" | "projects" => config.projects_dir(),
        _ => anyhow::bail!("Unknown category: {}. Use task, output, or project.", category),
    };

    let dir = config.vault_path().join(&subdir);
    let path = vault::find_note(&dir, name)?
        .with_context(|| format!("No note matching '{}' found in {}", name, subdir))?;

    let note = vault::parse_note(&path)?;
    formatter::print_note_detail(&note);
    Ok(())
}

pub fn new_task(config: &Config, name: &str, project: Option<&str>) -> Result<()> {
    let dir = config.vault_path().join(config.tasks_dir());
    let date = Local::now().format("%Y-%m-%d");
    let slug = slugify(name);
    let filename = format!("{}-{}.md", date, slug);
    let path = dir.join(&filename);

    if path.exists() {
        anyhow::bail!("Task already exists: {}", path.display());
    }

    let project_field = project
        .map(|p| format!("\"[[01-projects/{}]]\"", p))
        .unwrap_or_default();

    let content = format!(
        r#"---
type: task
status: active
priority: medium
assigned_to:
project: {project}
created: {date}
updated: {date}
tags:
  - task
---

# Task: {title}

## Goal

## Done When

## Current Status

- **Status summary:**
- **Last completed step:**
- **Next step:**
- **Blockers:**

## Plan
- [ ]

## Notes
"#,
        project = project_field,
        date = date,
        title = name,
    );

    fs::write(&path, content)?;
    println!("Created task: {}", path.display());
    Ok(())
}

pub fn new_output(config: &Config, name: &str, project: Option<&str>) -> Result<()> {
    let dir = config.vault_path().join(config.outputs_dir());
    let date = Local::now().format("%Y-%m-%d");
    let slug = slugify(name);
    let filename = format!("{}-{}.md", date, slug);
    let path = dir.join(&filename);

    if path.exists() {
        anyhow::bail!("Output already exists: {}", path.display());
    }

    let project_field = project
        .map(|p| format!("\"[[01-projects/{}]]\"", p))
        .unwrap_or_default();

    let content = format!(
        r#"---
type: output
kind: handoff
status: draft
project: {project}
created: {date}
updated: {date}
tags:
  - output
  - handoff
---

# Output: {title}

## Summary

## Scope Completed

## Verification

## Next Suggested Step

## Related Notes
"#,
        project = project_field,
        date = date,
        title = name,
    );

    fs::write(&path, content)?;
    println!("Created output: {}", path.display());
    Ok(())
}

pub fn mark_done(config: &Config, name: &str) -> Result<()> {
    let dir = config.vault_path().join(config.tasks_dir());
    let path = vault::find_note(&dir, name)?
        .with_context(|| format!("No task matching '{}' found", name))?;

    let content = fs::read_to_string(&path)?;

    // Replace status in frontmatter
    let updated = content.replace("status: active", "status: done");
    let updated = updated.replace("status: blocked", "status: done");
    let updated = updated.replace("status: paused", "status: done");

    // Update the updated date
    let date = Local::now().format("%Y-%m-%d");
    let updated = update_date_field(&updated, &date.to_string());

    fs::write(&path, updated)?;

    let note = vault::parse_note(&path)?;
    println!("Marked done: {}", note.title());
    Ok(())
}

pub fn set_status(config: &Config, name: &str, new_status: &str) -> Result<()> {
    let dir = config.vault_path().join(config.tasks_dir());
    let path = vault::find_note(&dir, name)?
        .with_context(|| format!("No task matching '{}' found", name))?;

    let content = fs::read_to_string(&path)?;

    // Find and replace status line in frontmatter
    let mut result = String::new();
    let mut in_frontmatter = false;
    let mut frontmatter_count = 0;

    for line in content.lines() {
        if line.trim() == "---" {
            frontmatter_count += 1;
            in_frontmatter = frontmatter_count == 1;
            result.push_str(line);
            result.push('\n');
            continue;
        }

        if in_frontmatter && line.starts_with("status:") {
            result.push_str(&format!("status: {}", new_status));
            result.push('\n');
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }

    // Remove trailing newline that the loop adds extra
    if result.ends_with('\n') && !content.ends_with('\n') {
        result.pop();
    }

    let date = Local::now().format("%Y-%m-%d");
    let result = update_date_field(&result, &date.to_string());

    fs::write(&path, result)?;

    let note = vault::parse_note(&path)?;
    println!("Updated {} → status: {}", note.title(), new_status);
    Ok(())
}

fn slugify(name: &str) -> String {
    name.to_lowercase()
        .replace(' ', "-")
        .replace(|c: char| !c.is_alphanumeric() && c != '-', "")
}

fn update_date_field(content: &str, date: &str) -> String {
    let mut result = String::new();
    let mut in_frontmatter = false;
    let mut frontmatter_count = 0;

    for line in content.lines() {
        if line.trim() == "---" {
            frontmatter_count += 1;
            in_frontmatter = frontmatter_count == 1;
            result.push_str(line);
            result.push('\n');
            continue;
        }

        if in_frontmatter && line.starts_with("updated:") {
            result.push_str(&format!("updated: {}", date));
            result.push('\n');
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }

    result
}

pub fn search_notes(config: &Config, query: &str) -> Result<()> {
    let query_lower = query.to_lowercase();

    let search_dirs = [
        (config.tasks_dir(), "task"),
        (config.outputs_dir(), "output"),
        (config.projects_dir(), "project"),
    ];

    let mut found = false;

    for (subdir, label) in &search_dirs {
        let dir = config.vault_path().join(subdir);
        if !dir.exists() {
            continue;
        }

        let notes = if *label == "project" {
            vault::list_project_notes(&dir)?
        } else {
            vault::list_notes(&dir)?
        };

        for note in &notes {
            let title_match = note.title().to_lowercase().contains(&query_lower);
            let body_match = note.body.to_lowercase().contains(&query_lower);
            let tag_match = note
                .frontmatter
                .tags
                .as_ref()
                .is_some_and(|tags| {
                    tags.iter()
                        .any(|t| t.to_lowercase().contains(&query_lower))
                });

            if title_match || body_match || tag_match {
                if !found {
                    use colored::Colorize;
                    println!("{}", "Search Results".bold().underline());
                    println!();
                    found = true;
                }
                use colored::Colorize;
                println!(
                    "  {} {} {}",
                    format!("[{}]", label).dimmed(),
                    note.title().white().bold(),
                    note.frontmatter
                        .status
                        .as_deref()
                        .unwrap_or("")
                        .dimmed(),
                );
            }
        }
    }

    if !found {
        use colored::Colorize;
        println!("{}", format!("No results for '{}'", query).dimmed());
    }
    println!();

    Ok(())
}

pub fn summary(config: &Config) -> Result<()> {
    use colored::Colorize;

    let tasks_dir = config.vault_path().join(config.tasks_dir());
    let outputs_dir = config.vault_path().join(config.outputs_dir());
    let projects_dir = config.vault_path().join(config.projects_dir());

    let tasks = vault::list_notes(&tasks_dir)?;
    let outputs = vault::list_notes(&outputs_dir)?;
    let projects = vault::list_project_notes(&projects_dir)?;

    let active_tasks = tasks
        .iter()
        .filter(|n| n.frontmatter.status.as_deref() == Some("active"))
        .count();
    let blocked_tasks = tasks
        .iter()
        .filter(|n| n.frontmatter.status.as_deref() == Some("blocked"))
        .count();
    let active_projects = projects
        .iter()
        .filter(|n| n.frontmatter.status.as_deref() == Some("active"))
        .count();

    println!("{}", "Vault Summary".bold().underline());
    println!();
    println!(
        "  {} {} active, {} blocked, {} total",
        "Tasks:".cyan().bold(),
        active_tasks.to_string().green(),
        if blocked_tasks > 0 {
            blocked_tasks.to_string().red().to_string()
        } else {
            "0".to_string()
        },
        tasks.len(),
    );
    println!(
        "  {} {} total",
        "Outputs:".cyan().bold(),
        outputs.len(),
    );
    println!(
        "  {} {} active, {} total",
        "Projects:".cyan().bold(),
        active_projects.to_string().green(),
        projects.len(),
    );

    // Show recent tasks
    let recent: Vec<_> = tasks
        .iter()
        .filter(|n| n.frontmatter.status.as_deref() == Some("active"))
        .take(5)
        .collect();

    if !recent.is_empty() {
        println!();
        println!("  {}", "Recent active tasks:".dimmed());
        for note in recent {
            let project = note
                .frontmatter
                .project
                .as_deref()
                .unwrap_or("");
            let clean = project
                .trim_matches('"')
                .replace("[[", "")
                .replace("]]", "");
            let short = clean.rsplit('/').next().unwrap_or(&clean);
            if short.is_empty() {
                println!("    {} {}", "-".dimmed(), note.title());
            } else {
                println!("    {} {} {}", "-".dimmed(), note.title(), short.cyan());
            }
        }
    }

    println!();
    Ok(())
}

pub fn open_note(config: &Config, category: &str, name: &str) -> Result<()> {
    let subdir = match category {
        "task" | "tasks" => config.tasks_dir(),
        "output" | "outputs" => config.outputs_dir(),
        "project" | "projects" => config.projects_dir(),
        _ => anyhow::bail!("Unknown category: {}. Use task, output, or project.", category),
    };

    let dir = config.vault_path().join(&subdir);
    let path = vault::find_note(&dir, name)?
        .with_context(|| format!("No note matching '{}' found in {}", name, subdir))?;

    // Try xdg-open (Linux) or open (macOS)
    let result = std::process::Command::new("xdg-open")
        .arg(&path)
        .spawn();

    match result {
        Ok(_) => println!("Opened: {}", path.display()),
        Err(_) => {
            // Fallback: just print the path
            println!("Path: {}", path.display());
        }
    }

    Ok(())
}

pub fn edit_note(config: &Config, category: &str, name: &str) -> Result<()> {
    let subdir = match category {
        "task" | "tasks" => config.tasks_dir(),
        "output" | "outputs" => config.outputs_dir(),
        "project" | "projects" => config.projects_dir(),
        _ => anyhow::bail!("Unknown category: {}. Use task, output, or project.", category),
    };

    let dir = config.vault_path().join(&subdir);
    let path = vault::find_note(&dir, name)?
        .with_context(|| format!("No note matching '{}' found in {}", name, subdir))?;

    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".to_string());
    let status = std::process::Command::new(&editor)
        .arg(&path)
        .status()?;

    if !status.success() {
        anyhow::bail!("Editor exited with non-zero status");
    }

    Ok(())
}

pub fn path_note(config: &Config, category: &str, name: &str) -> Result<()> {
    let subdir = match category {
        "task" | "tasks" => config.tasks_dir(),
        "output" | "outputs" => config.outputs_dir(),
        "project" | "projects" => config.projects_dir(),
        _ => anyhow::bail!("Unknown category: {}. Use task, output, or project.", category),
    };

    let dir = config.vault_path().join(subdir);
    let path = vault::find_note(Path::new(&dir), name)?
        .with_context(|| format!("No note matching '{}' found", name))?;

    println!("{}", path.display());
    Ok(())
}
