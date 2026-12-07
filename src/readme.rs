use crate::{
    model::{Metrics, Project, Scenario, TestStatus},
    parsers,
    reports::read_cases,
};
use anyhow::Result;
use std::{fmt::Write as _, fs, path::Path};

const HEADER: &str = concat!(
    "# Software Engineering BDD JavaFX Demo\n\n",
    "BDD acceptance-test scenario results for vehicle registration and airport parking ",
    "JavaFX and CLI apps.\n\n",
    "Test results are generated from a workflow run on multiple University of Canterbury ",
    "SENG Java projects.\n\n",
    "> Note: courses/projects are completed before ChatGPT and other Gen-AI models have ",
    "been publicly available.\n\n",
    "## Test Results\n",
);

fn report_text(cases: &[Scenario], acceptance: bool) -> String {
    let mut report = String::new();
    let mut feature = None;
    for case in cases {
        if acceptance {
            if feature != Some(case.feature.as_str()) {
                if !report.is_empty() {
                    report.push('\n');
                }
                feature = Some(case.feature.as_str());
                let _ = writeln!(report, "Feature: {}\n", case.feature);
            }
            let status = match case.status {
                TestStatus::Passed => "PASS",
                TestStatus::Failed => "FAIL",
                TestStatus::Skipped => "SKIP",
                TestStatus::Unknown => "UNKNOWN",
            };
            let _ = writeln!(report, "  Scenario: [{status}] {}", case.name);
            for [keyword, name] in &case.steps {
                let _ = writeln!(report, "    {keyword} {name}");
            }
            report.push('\n');
        } else {
            let status = case.status.label().to_ascii_uppercase();
            let _ = writeln!(report, "[{status}] {}.{}", case.feature, case.name);
        }
    }
    report
}

fn section(project: &Project, cases: Option<&[Scenario]>) -> String {
    let status = if project.acceptance {
        "Scenario Status"
    } else {
        "Test Status"
    };
    let mut text = format!(
        "\n#### {}\n\n| {status} | Count |\n|---|---:|\n",
        project.name
    );
    let metrics = cases.filter(|cases| !cases.is_empty()).map(Metrics::new);
    for (label, count) in [
        ("Passed", metrics.as_ref().map(|m| m.passed)),
        ("Failed", metrics.as_ref().map(|m| m.failed)),
        ("Skipped", metrics.as_ref().map(|m| m.skipped)),
    ] {
        let cell = count.map_or_else(|| "—".to_owned(), |n| n.to_string());
        let _ = writeln!(text, "| {label} | {cell} |");
    }
    if let Some(metrics) = &metrics {
        if metrics.unknown > 0 {
            let _ = writeln!(text, "\nUnknown status: {} test(s).", metrics.unknown);
        }
    }
    let (summary, language) = if project.acceptance {
        ("Cucumber/Gherkin scenario report", "gherkin")
    } else {
        ("JUnit test report", "java")
    };
    let _ = writeln!(text, "\n<details>\n<summary>{summary}</summary>\n");
    let report = report_text(cases.unwrap_or_default(), project.acceptance);
    if report.is_empty() {
        text.push_str("No test results available.\n");
    } else {
        let fence = "`".repeat(
            report
                .split(|ch| ch != '`')
                .map(str::len)
                .max()
                .unwrap_or(0)
                .saturating_add(1)
                .max(3),
        );
        let _ = writeln!(text, "{fence}{language}\n{}\n{fence}", report.trim_end());
    }
    text.push_str("\n</details>\n");
    text
}

pub fn generate(projects: &[Project], root: &Path, path: &Path) -> Result<()> {
    let mut text = String::from(HEADER);
    for project in projects {
        let artifact = root.join(format!("report-{}", project.id));
        let cases = if project.acceptance {
            read_cases(&artifact.join("cucumber.json"), parsers::scenarios)
        } else {
            read_cases(&artifact.join("unit"), parsers::junit_cases)
        };
        text.push_str(&section(project, cases.as_deref()));
    }
    fs::write(path, text)?;
    Ok(())
}
