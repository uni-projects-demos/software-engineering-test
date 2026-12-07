use crate::{
    dashboard,
    metadata::escape,
    model::{Project, Scenario, TestStatus},
};
use anyhow::{Result, ensure};
use std::{collections::BTreeMap, fs, path::Path};

struct Test<'a> {
    case: &'a Scenario,
    seconds: Option<f64>,
}

type Tests<'a> = Vec<&'a Test<'a>>;

#[derive(Default)]
struct Summary {
    total: usize,
    failed: usize,
    skipped: usize,
    unknown: usize,
    passed: usize,
    seconds: Option<f64>,
}

impl Summary {
    fn new(tests: &[&Test<'_>]) -> Self {
        let mut summary = Self {
            total: tests.len(),
            seconds: Some(0.0),
            ..Self::default()
        };
        for test in tests {
            match test.case.status {
                TestStatus::Passed => summary.passed += 1,
                TestStatus::Failed => summary.failed += 1,
                TestStatus::Skipped => summary.skipped += 1,
                TestStatus::Unknown => summary.unknown += 1,
            }
            summary.seconds = summary
                .seconds
                .zip(test.seconds)
                .map(|(total, seconds)| total + seconds);
        }
        summary
    }

    fn rate(&self) -> String {
        if self.total == 0 {
            "—".into()
        } else {
            let percent = format!("{:.1}", 100.0 * self.passed as f64 / self.total as f64);
            format!("{}%", percent.strip_suffix(".0").unwrap_or(&percent))
        }
    }

    fn state(&self) -> &'static str {
        if self.failed > 0 {
            "failures"
        } else if self.total == 0 || self.skipped > 0 || self.unknown > 0 {
            "skipped"
        } else {
            "success"
        }
    }
}

fn duration(seconds: Option<f64>) -> String {
    seconds.map_or_else(|| "—".into(), |value| format!("{value:.3}s"))
}

fn read_timings(source: &Path, cases: &[Scenario]) -> Result<Vec<Option<f64>>> {
    let mut files = fs::read_dir(source)?.collect::<std::io::Result<Vec<_>>>()?;
    files.sort_by_key(|entry| entry.path());
    let mut timings = Vec::new();
    for entry in files {
        let filename = entry.file_name();
        let name = filename.to_string_lossy();
        if !entry.file_type()?.is_file() || !name.starts_with("TEST-") || !name.ends_with(".xml") {
            continue;
        }
        let text = fs::read_to_string(entry.path())?;
        let xml = roxmltree::Document::parse(&text)?;
        let root = xml.root_element();
        for node in root.children().filter(|node| node.has_tag_name("testcase")) {
            let class = node
                .attribute("classname")
                .or(root.attribute("name"))
                .unwrap_or("Unknown class");
            let name = node.attribute("name").unwrap_or("Unnamed test");
            ensure!(
                cases
                    .get(timings.len())
                    .is_some_and(|case| case.feature == class && case.name == name),
                "JUnit timing data does not match parsed tests"
            );
            timings.push(
                node.attribute("time")
                    .and_then(|value| value.parse::<f64>().ok())
                    .filter(|value| value.is_finite() && *value >= 0.0),
            );
        }
    }
    ensure!(timings.len() == cases.len(), "JUnit timing count mismatch");
    Ok(timings)
}

fn summary_html(summary: &Summary) -> String {
    let mut values = vec![
        (summary.total.to_string(), "tests"),
        (summary.failed.to_string(), "failures"),
        (summary.skipped.to_string(), "ignored"),
    ];
    if summary.unknown > 0 {
        values.push((summary.unknown.to_string(), "unknown"));
    }
    values.push((duration(summary.seconds), "duration"));
    let counters = values
        .iter()
        .map(|(value, label)| {
            format!(r#"<div class="counter"><strong>{value}</strong><span>{label}</span></div>"#)
        })
        .collect::<String>();
    format!(
        concat!(
            r#"<section class="summary" aria-label="Test summary"><div class="summary-group">{counters}</div>"#,
            r#"<div class="rate {}"><strong>{}</strong><span>successful</span></div></section>"#,
        ),
        summary.state(),
        summary.rate(),
        counters = counters,
    )
}

fn page(
    project: &Project,
    heading: &str,
    breadcrumbs: &str,
    summary: &Summary,
    content: &str,
    style: &str,
) -> String {
    let project = escape(&project.name);
    let heading = escape(heading);
    let summary = summary_html(summary);
    format!(
        concat!(
            r#"<!doctype html><html lang="en"><head><meta charset="utf-8">"#,
            r#"<meta name="viewport" content="width=device-width,initial-scale=1">"#,
            r#"<title>Test results - {heading}</title><style>{style}</style></head>"#,
            r#"<body><main><h1>{heading}</h1>{breadcrumbs}{summary}{content}"#,
            r#"<footer>{project} · JUnit test results (Maven Surefire)</footer></main></body></html>"#,
        ),
        project = project,
        heading = heading,
        breadcrumbs = breadcrumbs,
        summary = summary,
        content = content,
        style = style,
    )
}

fn write_page(path: &Path, root: &Path, text: &str) -> Result<()> {
    fs::write(path, text)?;
    dashboard::add_home(path, root)
}

fn group_row(name: &str, href: &str, tests: &[&Test<'_>], show_unknown: bool) -> String {
    let summary = Summary::new(tests);
    let unknown = if show_unknown {
        format!("<td>{}</td>", summary.unknown)
    } else {
        String::new()
    };
    format!(
        concat!(
            r#"<tr><td class="{state}"><a href="{href}">{name}</a></td>"#,
            r#"<td>{total}</td><td>{failed}</td><td>{skipped}</td>{unknown}<td>{seconds}</td>"#,
            r#"<td class="{state}">{rate}</td></tr>"#,
        ),
        name = escape(name),
        href = href,
        unknown = unknown,
        state = summary.state(),
        total = summary.total,
        failed = summary.failed,
        skipped = summary.skipped,
        seconds = duration(summary.seconds),
        rate = summary.rate(),
    )
}

fn group_table(label: &str, rows: &str, show_unknown: bool) -> String {
    let unknown = if show_unknown {
        "<th scope=\"col\">Unknown</th>"
    } else {
        ""
    };
    format!(
        concat!(
            r#"<div class="table-scroll"><table><thead><tr><th scope="col">{label}</th>"#,
            r#"<th scope="col">Tests</th><th scope="col">Failures</th><th scope="col">Ignored</th>"#,
            r#"{unknown}<th scope="col">Duration</th><th scope="col">Success rate</th>"#,
            r#"</tr></thead><tbody>{rows}</tbody></table></div>"#,
        ),
        label = label,
        unknown = unknown,
        rows = rows,
    )
}

fn package(class: &str) -> &str {
    class
        .rsplit_once('.')
        .map_or("default-package", |(name, _)| name)
}

fn class_name(class: &str) -> &str {
    class.rsplit_once('.').map_or(class, |(_, name)| name)
}

fn test_rows(tests: &[&Test<'_>]) -> String {
    tests
        .iter()
        .enumerate()
        .map(|(index, test)| {
            let state = match test.case.status {
                TestStatus::Passed => "success",
                TestStatus::Failed => "failures",
                TestStatus::Skipped | TestStatus::Unknown => "skipped",
            };
            format!(
                r#"<tr id="test-{index}" class="{state}"><td>{}</td><td>{}</td><td>{}</td></tr>"#,
                escape(&test.case.name),
                duration(test.seconds),
                test.case.status.label().to_ascii_lowercase(),
            )
        })
        .collect()
}

fn failures(tests: &[&Test<'_>], classes: &BTreeMap<&str, (usize, Tests<'_>)>) -> String {
    if !tests
        .iter()
        .any(|test| test.case.status == TestStatus::Failed)
    {
        return String::new();
    }
    let mut links = String::new();
    for (class, (index, cases)) in classes {
        for (row, test) in cases.iter().enumerate() {
            if test.case.status == TestStatus::Failed {
                links.push_str(&format!(
                    r#"<li><a href="classes/{index}.html#test-{row}">{}</a> · {}</li>"#,
                    escape(class),
                    escape(&test.case.name),
                ));
            }
        }
    }
    format!(r#"<h2>Failed tests</h2><ul class="failure-list failures">{links}</ul>"#)
}

pub fn publish(
    project: &Project,
    cases: &[Scenario],
    source: &Path,
    destination: &Path,
    root: &Path,
    style: &str,
) -> Result<()> {
    let timings = read_timings(source, cases)?;
    let tests = cases
        .iter()
        .zip(timings)
        .map(|(case, seconds)| Test { case, seconds })
        .collect::<Vec<_>>();
    let all = tests.iter().collect::<Vec<_>>();
    let summary = Summary::new(&all);
    let show_unknown = summary.unknown > 0;
    let mut by_class: BTreeMap<&str, Tests<'_>> = BTreeMap::new();
    let mut by_package: BTreeMap<&str, Tests<'_>> = BTreeMap::new();
    for test in &tests {
        by_class.entry(&test.case.feature).or_default().push(test);
        by_package
            .entry(package(&test.case.feature))
            .or_default()
            .push(test);
    }
    let classes = by_class
        .into_iter()
        .enumerate()
        .map(|(index, (name, tests))| (name, (index, tests)))
        .collect::<BTreeMap<_, _>>();
    let packages = by_package
        .into_iter()
        .enumerate()
        .map(|(index, (name, tests))| (name, (index, tests)))
        .collect::<BTreeMap<_, _>>();
    fs::create_dir_all(destination.join("classes"))?;
    fs::create_dir_all(destination.join("packages"))?;

    let package_rows = packages
        .iter()
        .map(|(name, (index, tests))| {
            group_row(name, &format!("packages/{index}.html"), tests, show_unknown)
        })
        .collect::<String>();
    let class_rows = classes
        .iter()
        .map(|(name, (index, tests))| {
            group_row(name, &format!("classes/{index}.html"), tests, show_unknown)
        })
        .collect::<String>();
    let failed = failures(&all, &classes);
    let package_table = group_table("Package", &package_rows, show_unknown);
    let class_table = group_table("Class", &class_rows, show_unknown);
    for (file, show_classes) in [("index.html", false), ("classes.html", true)] {
        let package_checked = if show_classes { "" } else { " checked" };
        let class_checked = if show_classes { " checked" } else { "" };
        let content = format!(
            concat!(
                r#"{failed}<div class="report-views" role="group" aria-label="Report views">"#,
                r#"<input type="radio" name="report-view" id="view-packages"{package_checked}>"#,
                r#"<input type="radio" name="report-view" id="view-classes"{class_checked}>"#,
                r#"<div class="tabs"><label for="view-packages">Packages</label>"#,
                r#"<label for="view-classes">Classes</label></div>"#,
                r#"<section class="packages-panel" aria-label="Packages">{package_table}</section>"#,
                r#"<section class="classes-panel" aria-label="Classes">{class_table}</section></div>"#,
            ),
            failed = failed,
            package_checked = package_checked,
            class_checked = class_checked,
            package_table = package_table,
            class_table = class_table,
        );
        write_page(
            &destination.join(file),
            root,
            &page(project, "Test Summary", "", &summary, &content, style),
        )?;
    }
    for (name, (index, tests)) in &packages {
        let rows = classes
            .iter()
            .filter(|(class, _)| package(class) == *name)
            .map(|(class, (id, tests))| {
                group_row(
                    class_name(class),
                    &format!("../classes/{id}.html"),
                    tests,
                    show_unknown,
                )
            })
            .collect::<String>();
        let breadcrumbs = format!(
            r#"<nav class="breadcrumbs"><a href="../index.html">all</a> &gt; {}</nav>"#,
            escape(name),
        );
        let content = format!(
            r#"<div class="tabs"><span class="selected">Classes</span></div>{}"#,
            group_table("Class", &rows, show_unknown),
        );
        write_page(
            &destination.join(format!("packages/{index}.html")),
            root,
            &page(
                project,
                &format!("Package {name}"),
                &breadcrumbs,
                &Summary::new(tests),
                &content,
                style,
            ),
        )?;
    }
    for (name, (index, tests)) in &classes {
        let package = package(name);
        let package_index = packages[package].0;
        let breadcrumbs = format!(
            concat!(
                r#"<nav class="breadcrumbs"><a href="../index.html">all</a> &gt; "#,
                r#"<a href="../packages/{package_index}.html">{}</a> &gt; {}</nav>"#,
            ),
            escape(package),
            escape(class_name(name)),
            package_index = package_index,
        );
        let rows = test_rows(tests);
        let content = format!(
            concat!(
                r#"<div class="tabs"><span class="selected">Tests</span></div>"#,
                r#"<div class="table-scroll"><table><thead><tr><th scope="col">Test</th>"#,
                r#"<th scope="col">Duration</th><th scope="col">Result</th></tr></thead>"#,
                r#"<tbody>{rows}</tbody></table></div>"#,
            ),
            rows = rows,
        );
        write_page(
            &destination.join(format!("classes/{index}.html")),
            root,
            &page(
                project,
                class_name(name),
                &breadcrumbs,
                &Summary::new(tests),
                &content,
                style,
            ),
        )?;
    }
    Ok(())
}
