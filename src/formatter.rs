use crate::vault::Note;
use colored::Colorize;

pub fn print_task_list(notes: &[Note]) {
    if notes.is_empty() {
        println!("{}", "No tasks found.".dimmed());
        return;
    }

    println!("{}", "Tasks".bold().underline());
    println!();

    for note in notes {
        let status = note
            .frontmatter
            .status
            .as_deref()
            .unwrap_or("unknown");
        let priority = note
            .frontmatter
            .priority
            .as_deref()
            .unwrap_or("");
        let project = note
            .frontmatter
            .project
            .as_deref()
            .unwrap_or("");

        let status_colored = match status {
            "active" => format!(" {} ", status).on_green().black().to_string(),
            "blocked" => format!(" {} ", status).on_red().white().to_string(),
            "done" | "completed" => format!(" {} ", status).on_blue().white().to_string(),
            "paused" => format!(" {} ", status).on_yellow().black().to_string(),
            _ => format!(" {} ", status).dimmed().to_string(),
        };

        let priority_str = match priority {
            "high" => " HIGH".red().bold().to_string(),
            "medium" => " MED".yellow().to_string(),
            "low" => " LOW".dimmed().to_string(),
            _ => String::new(),
        };

        let project_str = if project.is_empty() {
            String::new()
        } else {
            // Clean up wikilink syntax
            let clean = project
                .trim_matches('"')
                .replace("[[", "")
                .replace("]]", "");
            let short = clean.rsplit('/').next().unwrap_or(&clean);
            format!(" {}", short.cyan())
        };

        println!(
            "  {} {}{}{} ",
            status_colored,
            note.title().white().bold(),
            project_str,
            priority_str,
        );
    }
    println!();
}

pub fn print_output_list(notes: &[Note]) {
    if notes.is_empty() {
        println!("{}", "No outputs found.".dimmed());
        return;
    }

    println!("{}", "Outputs".bold().underline());
    println!();

    for note in notes {
        let status = note
            .frontmatter
            .status
            .as_deref()
            .unwrap_or("unknown");
        let kind = note.frontmatter.kind.as_deref().unwrap_or("");
        let project = note
            .frontmatter
            .project
            .as_deref()
            .unwrap_or("");

        let status_colored = match status {
            "complete" | "final" => format!(" {} ", status).on_green().black().to_string(),
            "draft" => format!(" {} ", status).on_yellow().black().to_string(),
            _ => format!(" {} ", status).dimmed().to_string(),
        };

        let kind_str = if kind.is_empty() {
            String::new()
        } else {
            format!(" [{}]", kind).dimmed().to_string()
        };

        let project_str = if project.is_empty() {
            String::new()
        } else {
            let clean = project
                .trim_matches('"')
                .replace("[[", "")
                .replace("]]", "");
            let short = clean.rsplit('/').next().unwrap_or(&clean);
            format!(" {}", short.cyan())
        };

        println!(
            "  {} {}{}{}",
            status_colored,
            note.title().white().bold(),
            project_str,
            kind_str,
        );
    }
    println!();
}

pub fn print_project_list(notes: &[Note]) {
    if notes.is_empty() {
        println!("{}", "No projects found.".dimmed());
        return;
    }

    println!("{}", "Projects".bold().underline());
    println!();

    for note in notes {
        let status = note
            .frontmatter
            .status
            .as_deref()
            .unwrap_or("unknown");
        let focus = note
            .frontmatter
            .current_focus
            .as_deref()
            .unwrap_or("");

        let status_colored = match status {
            "active" => format!(" {} ", status).on_green().black().to_string(),
            "paused" => format!(" {} ", status).on_yellow().black().to_string(),
            "archived" => format!(" {} ", status).dimmed().to_string(),
            _ => format!(" {} ", status).dimmed().to_string(),
        };

        let focus_str = if focus.is_empty() {
            String::new()
        } else {
            format!(" — {}", focus).dimmed().to_string()
        };

        println!(
            "  {} {}{}",
            status_colored,
            note.title().white().bold(),
            focus_str,
        );
    }
    println!();
}

pub fn print_note_detail(note: &Note) {
    println!("{}", note.title().bold().underline());
    println!();

    // Print frontmatter summary
    if let Some(ref t) = note.frontmatter.note_type {
        println!("  {} {}", "Type:".dimmed(), t);
    }
    if let Some(ref s) = note.frontmatter.status {
        println!("  {} {}", "Status:".dimmed(), s);
    }
    if let Some(ref p) = note.frontmatter.project {
        let clean = p.trim_matches('"').replace("[[", "").replace("]]", "");
        println!("  {} {}", "Project:".dimmed(), clean);
    }
    if let Some(ref p) = note.frontmatter.priority {
        println!("  {} {}", "Priority:".dimmed(), p);
    }
    if let Some(ref c) = note.frontmatter.created {
        println!("  {} {}", "Created:".dimmed(), c);
    }
    if let Some(ref tags) = note.frontmatter.tags {
        if !tags.is_empty() {
            println!("  {} {}", "Tags:".dimmed(), tags.join(", "));
        }
    }

    println!();
    println!("{}", note.body);
}
