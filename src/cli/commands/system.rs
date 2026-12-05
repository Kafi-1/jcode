use anyhow::{Context, Result};
use std::path::PathBuf;

use super::super::args::SystemCommand;

/// Manage the built-in/project/global system prompt file.
pub(crate) fn run_system_command(action: SystemCommand) -> Result<()> {
    match action {
        SystemCommand::Show => {
            let cwd = std::env::current_dir().context("cannot determine current directory")?;
            println!("{}", crate::prompt::load_base_system_prompt(Some(&cwd)));
        }
        SystemCommand::Path { project } => {
            let path = system_prompt_path(project)?;
            println!("{}", path.display());
        }
        SystemCommand::Init { project, force } => {
            let path = system_prompt_path(project)?;
            if path.exists() && !force {
                anyhow::bail!(
                    "System prompt already exists at {}. Use --force to replace it.",
                    path.display()
                );
            }
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("cannot create {}", parent.display()))?;
            }
            std::fs::write(&path, crate::prompt::DEFAULT_SYSTEM_PROMPT)
                .with_context(|| format!("cannot write {}", path.display()))?;
            println!("Created system prompt: {}", path.display());
        }
    }
    Ok(())
}

fn system_prompt_path(project: bool) -> Result<PathBuf> {
    if project {
        let cwd = std::env::current_dir().context("cannot determine current directory")?;
        Ok(cwd.join(".jcode").join("system-prompt.md"))
    } else {
        Ok(crate::storage::jcode_dir()?.join("system-prompt.md"))
    }
}
