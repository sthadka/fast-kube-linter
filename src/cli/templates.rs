//! Templates CLI subcommand

use crate::templates;
use anyhow::Result;
use clap::Args;

#[derive(Debug, Args)]
pub struct TemplatesArgs {
    #[command(subcommand)]
    pub command: TemplatesCommand,
}

#[derive(Debug, clap::Subcommand)]
pub enum TemplatesCommand {
    /// List all available templates
    List,
}

pub fn run_templates(args: &TemplatesArgs) -> Result<i32> {
    match &args.command {
        TemplatesCommand::List => list_templates(),
    }
}

fn list_templates() -> Result<i32> {
    let template_keys = templates::list_templates();

    println!("Available Templates:\n");
    println!("{:<30} {:<40} {}", "KEY", "NAME", "SUPPORTED KINDS");
    println!("{}", "-".repeat(100));

    for key in &template_keys {
        if let Some(template) = templates::get_template(key) {
            let kinds = template.supported_object_kinds.join(", ");
            println!(
                "{:<30} {:<40} {}",
                template.key, template.human_name, kinds
            );
        }
    }

    println!("\nTotal: {} templates", template_keys.len());

    Ok(0)
}
