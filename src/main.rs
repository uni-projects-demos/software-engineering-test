mod dashboard;
mod junit_report;
mod metadata;
mod model;
mod parsers;
mod readme;
mod reports;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use model::Project;
use serde::Serialize;
use std::{collections::HashSet, env, fs, path::PathBuf};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[arg(long, global = true, default_value = "config/projects.json")]
    config: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Plan,
    Readme {
        reports: PathBuf,
        out: PathBuf,
    },
    Build {
        reports: PathBuf,
        out: PathBuf,
        #[arg(long, default_value = ".github/site")]
        assets: PathBuf,
    },
}

#[derive(Serialize)]
struct MatrixProject<'a> {
    id: &'a str,
    course: &'a str,
    acceptance: bool,
    repository_secret: &'a str,
    ref_variable: &'a str,
}

impl<'a> From<&'a Project> for MatrixProject<'a> {
    fn from(project: &'a Project) -> Self {
        Self {
            id: &project.id,
            course: &project.course,
            acceptance: project.acceptance,
            repository_secret: &project.repository_secret,
            ref_variable: &project.ref_variable,
        }
    }
}

#[derive(Serialize)]
struct Matrix<'a> {
    include: Vec<MatrixProject<'a>>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let projects: Vec<Project> = serde_json::from_str(&fs::read_to_string(cli.config)?)?;
    let id = regex::Regex::new(r"^[a-z][a-z0-9-]{0,39}$")?;
    let variable = regex::Regex::new(r"^[A-Z_][A-Z0-9_]*$")?;
    let mut ids = HashSet::new();
    if projects.is_empty() || projects.len() > 256 {
        bail!("Expected 1–256 project definitions");
    }
    for project in &projects {
        if !id.is_match(&project.id)
            || !ids.insert(&project.id)
            || [
                &project.repository_secret,
                &project.ref_variable,
                &project.demo_variable,
            ]
            .iter()
            .any(|name| !variable.is_match(name))
        {
            bail!("Invalid or duplicate project definition: {}", project.id);
        }
    }
    match cli.command {
        Command::Plan => println!(
            "{}",
            serde_json::to_string(&Matrix {
                include: projects.iter().map(MatrixProject::from).collect()
            })?
        ),
        Command::Readme { reports, out } => readme::generate(&projects, &reports, &out)?,
        Command::Build {
            reports,
            out,
            assets,
        } => {
            let junit_style = fs::read_to_string(assets.join("dist/junit-report.css"))?;
            fs::create_dir_all(&out)?;
            let results = projects
                .iter()
                .map(|project| {
                    reports::collect(
                        project,
                        &reports.join(format!("report-{}", project.id)),
                        &out,
                        &junit_style,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            dashboard::publish_previews(&projects, &out)?;
            fs::write(
                out.join("index.html"),
                dashboard::render(&projects, &results, &assets)?,
            )?;
            fs::write(out.join(".nojekyll"), "")?;
            let passed = results.iter().all(|result| result.passed);
            if let Some(path) = env::var_os("GITHUB_OUTPUT") {
                use std::io::Write;
                writeln!(
                    fs::OpenOptions::new().append(true).open(path)?,
                    "all_passed={passed}"
                )?;
            }
            println!("All test suites passed: {passed}");
        }
    }
    Ok(())
}
