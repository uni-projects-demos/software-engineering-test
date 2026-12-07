use crate::{
    dashboard, junit_report,
    model::{Metrics, Project, ProjectResult, Scenario},
    parsers,
};
use anyhow::Result;
use std::{fs, path::Path};
use walkdir::WalkDir;

pub(crate) fn read_cases(
    path: &Path,
    parse: fn(&Path) -> Result<Vec<Scenario>>,
) -> Option<Vec<Scenario>> {
    match parse(path) {
        Ok(cases) if !cases.is_empty() => Some(cases),
        Ok(_) => None,
        Err(error) => {
            eprintln!("{}: {error:#}", path.display());
            None
        }
    }
}

fn successful(path: &Path, metrics: Option<&Metrics>) -> bool {
    fs::read_to_string(path).is_ok_and(|value| value.trim() == "0")
        && metrics.is_some_and(|metrics| metrics.total > 0 && metrics.passed == metrics.total)
}

fn copy_report(source: &Path, destination: &Path, entry: &str, home: &Path) -> Result<bool> {
    if !source.join(entry).is_file() {
        return Ok(false);
    }
    for entry in WalkDir::new(source).follow_links(false) {
        let entry = entry?;
        let target = destination.join(entry.path().strip_prefix(source)?);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else if entry.file_type().is_file() {
            fs::copy(entry.path(), &target)?;
            if target
                .extension()
                .is_some_and(|extension| extension == "html")
            {
                dashboard::add_home(&target, home)?;
            }
        }
    }
    Ok(true)
}

pub fn collect(
    project: &Project,
    artifact: &Path,
    out: &Path,
    junit_style: &str,
) -> Result<ProjectResult> {
    let destination = out.join(&project.id);
    let units = read_cases(&artifact.join("unit"), parsers::junit_cases);
    let acceptance = project
        .acceptance
        .then(|| read_cases(&artifact.join("cucumber.json"), parsers::scenarios))
        .flatten();
    let mut result = ProjectResult {
        unit: units.as_deref().map(Metrics::new),
        acceptance: acceptance.as_deref().map(Metrics::new),
        ..Default::default()
    };
    if let Some(cases) = units.as_deref() {
        let folder = destination.join("junit");
        junit_report::publish(
            project,
            cases,
            &artifact.join("unit"),
            &folder,
            out,
            junit_style,
        )?;
        result.unit_html = true;
    }
    if project.acceptance {
        result.acceptance_html = copy_report(
            &artifact.join("cucumber"),
            &destination.join("cucumber"),
            "index.html",
            out,
        )?;
        result.pretty_html = copy_report(
            &artifact.join("pretty"),
            &destination.join("pretty"),
            "overview-features.html",
            out,
        )?;
    }
    result.passed = successful(&artifact.join("unit.exit"), result.unit.as_ref())
        && (!project.acceptance
            || successful(
                &artifact.join("acceptance.exit"),
                result.acceptance.as_ref(),
            ));
    Ok(result)
}
