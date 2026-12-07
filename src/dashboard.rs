use crate::metadata::{self, LANGUAGE, SITE_NAME, SITE_URL, SUBTITLE, TITLE, escape, https_url};
use crate::model::{Project, ProjectResult};
use anyhow::{Context, Result};
use std::{collections::BTreeMap, env, fs, path::Path};

const RELATED_REPORT_URL: &str = "https://uni-projects-demos.github.io/advanced-requirements-eng/";
const RELATED_REPORT_TITLE: &str = concat!(
    "University of Auckland SOFTENG754 Advanced Requirements Engineering ",
    "JUnit/JaCoCo/Cucumber Test Reports: BDD Spring Boot E-commerce Art Gallery",
);

fn icon(name: &str) -> String {
    let path = match name {
        "university" => r##"<path d="m3 10 9-6 9 6H3Zm2 0v8m5-8v8m4-8v8m5-8v8M3 18h18M2 21h20"/>"##,
        "search" => r##"<circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 4 4"/>"##,
        "home" => r##"<path d="m3 10 9-7 9 7v10a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1z"/>"##,
        "moon" => r##"<path d="M20.9 13.4A9 9 0 0 1 10.6 3.1 9 9 0 1 0 20.9 13.4Z"/>"##,
        "sun" => {
            r##"<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5"/>"##
        }
        "globe" => {
            r##"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18 14 14 0 0 1 0-18Z"/>"##
        }
        "close" => r##"<path d="m6 6 12 12M18 6 6 18"/>"##,
        "github" => {
            r##"<path fill="currentColor" stroke="none" d="M12 .8a11.2 11.2 0 0 0-3.54 21.82c.56.1.76-.24.76-.54v-2.1c-3.12.68-3.78-1.33-3.78-1.33-.51-1.3-1.24-1.65-1.24-1.65-1.02-.7.08-.68.08-.68 1.12.08 1.71 1.15 1.71 1.15 1 1.7 2.62 1.21 3.26.93.1-.72.39-1.21.71-1.49-2.49-.28-5.11-1.24-5.11-5.54 0-1.22.44-2.22 1.15-3-.12-.28-.5-1.42.11-2.96 0 0 .94-.3 3.08 1.15a10.72 10.72 0 0 1 5.6 0c2.14-1.45 3.08-1.15 3.08-1.15.61 1.54.23 2.68.11 2.96.72.78 1.15 1.78 1.15 3 0 4.31-2.63 5.25-5.13 5.53.4.35.76 1.03.76 2.08v3.1c0 .3.2.65.77.54A11.2 11.2 0 0 0 12 .8Z"/>"##
        }
        "report" => {
            r##"<path d="M5 3h12a2 2 0 0 1 2 2v16H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm-2 14h16M7 7h8m-8 4h6"/>"##
        }
        "external" => r##"<path d="M13 5h6v6m0-6-9 9m7-1v6H5V7h6"/>"##,
        _ => "",
    };
    format!(
        r#"<svg class="{name}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{path}</svg>"#
    )
}
fn label(key: &str, text: &str) -> String {
    format!(r#"<span data-i18n="{key}">{}</span>"#, escape(text))
}
fn dialog_head(id: &str, title: &str) -> String {
    format!(
        r#"<header class="dialog-head"><h2 id="title-{id}">{title}</h2><form method="dialog"><button type="submit" class="icon-button" data-label="close" aria-label="Close" title="Close">{}</button></form></header>"#,
        icon("close")
    )
}
fn number(value: Option<usize>) -> String {
    value.map(|n| n.to_string()).unwrap_or_else(|| "—".into())
}

fn percent(value: Option<f64>) -> String {
    value
        .map(|n| format!("{n:.1}%"))
        .unwrap_or_else(|| "—".into())
}

fn metric(key: &str, title: &str, value: Option<usize>) -> String {
    format!(
        r#"<div class="metric"><dt data-i18n="{key}">{title}</dt><dd dir="ltr">{}</dd></div>"#,
        number(value)
    )
}

fn outcome(key: &str, title: &str, value: Option<usize>) -> String {
    format!(
        r#"<span><b dir="ltr">{}</b>{}</span>"#,
        number(value),
        label(key, title),
    )
}

fn report_link(project: &Project, report: &str, label: &str, available: bool) -> String {
    if available {
        format!(
            r#"<a class="action" href="./{}/{report}">{label}</a>"#,
            project.id
        )
    } else {
        format!(
            r#"<span class="action disabled" aria-disabled="true" data-label="unavailable" title="Report unavailable">{label}</span>"#
        )
    }
}

fn preview_image(project: &Project) -> Option<&'static [u8]> {
    match project.id.as_str() {
        "airport-parking" => Some(include_bytes!(
            "../.github/site/previews/airport-parking.webp"
        )),
        "vehicle-registration" => Some(include_bytes!(
            "../.github/site/previews/vehicle-registration.webp"
        )),
        _ => None,
    }
}

pub fn publish_previews(projects: &[Project], out: &Path) -> Result<()> {
    for project in projects {
        if let Some(image) = preview_image(project) {
            let directory = out.join("previews");
            fs::create_dir_all(&directory)?;
            fs::write(directory.join(format!("{}.webp", project.id)), image)?;
        }
    }
    Ok(())
}

fn project_name_key(project: &Project) -> Option<&'static str> {
    match project.id.as_str() {
        "airport-parking" => Some("airportParking"),
        "vehicle-registration" => Some("vehicleRegistration"),
        _ => None,
    }
}

fn project_name(project: &Project) -> String {
    project_name_key(project).map_or_else(|| escape(&project.name), |key| label(key, &project.name))
}

fn preview_dialog(project: &Project) -> String {
    if preview_image(project).is_none() {
        return String::new();
    }
    let id = format!("preview-{}", escape(&project.id));
    let name = escape(&project.name);
    let alt_key = project_name_key(project).unwrap_or_default();
    let head = dialog_head(
        &id,
        &format!(
            "{} — {}",
            project_name(project),
            label("javafxPreview", "JavaFX Preview")
        ),
    );
    format!(
        r#"<dialog id="{id}" class="preview-modal" aria-labelledby="title-{id}">{head}<img src="./previews/{}.webp" alt="{name} — JavaFX" data-alt="{alt_key}"></dialog>"#,
        escape(&project.id)
    )
}

fn card(project: &Project, result: &ProjectResult) -> String {
    let chips = project
        .frameworks
        .iter()
        .map(|name| format!(r#"<span class="framework-chip">{}</span>"#, escape(name)))
        .collect::<String>();
    let total = result.totals(project);
    let unit = result.unit.as_ref();
    let acceptance = result.acceptance.as_ref();
    let rate = total
        .as_ref()
        .filter(|m| m.total > 0)
        .map(|m| 100.0 * m.passed as f64 / m.total as f64);
    let mut metrics = metric("testCases", "Test cases", unit.map(|m| m.total));
    metrics.push_str(&metric(
        "testClasses",
        "Test classes",
        unit.map(|m| m.groups),
    ));
    if project.acceptance {
        metrics.push_str(&metric(
            "scenarios",
            "Scenarios",
            acceptance.map(|m| m.total),
        ));
        metrics.push_str(&metric(
            "features",
            "Features",
            acceptance.map(|m| m.groups),
        ));
    }
    let totals = total.as_ref();
    let mut outcomes = outcome("passed", "Passed", totals.map(|m| m.passed));
    outcomes.push_str(&outcome("failed", "Failed", totals.map(|m| m.failed)));
    if let Some(m) = totals {
        if m.skipped > 0 {
            outcomes.push_str(&outcome("skipped", "Skipped", Some(m.skipped)));
        }
        if m.unknown > 0 {
            outcomes.push_str(&outcome("unknown", "Unknown", Some(m.unknown)));
        }
    }
    let mut links = report_link(project, "junit/", "JUnit", result.unit_html);
    if project.acceptance {
        links.push_str(&report_link(
            project,
            "cucumber/",
            "HTML",
            result.acceptance_html,
        ));
        links.push_str(&report_link(
            project,
            "pretty/overview-features.html",
            "PrettyReports",
            result.pretty_html,
        ));
    }
    let preview = if preview_image(project).is_some() {
        format!(
            r#"<button type="button" class="action" data-dialog="preview-{}" aria-haspopup="dialog">{}</button>"#,
            escape(&project.id),
            label("javafxPreview", "JavaFX Preview")
        )
    } else {
        String::new()
    };
    let url = https_url(&env::var(&project.demo_variable).unwrap_or_default());
    let demo = if url.is_empty() {
        format!(
            r#"<span class="action demo-link disabled" aria-disabled="true" data-label="webDemo">{} {}</span>"#,
            label("webDemo", "Web Demo"),
            icon("external")
        )
    } else {
        format!(
            r#"<a class="action demo-link" href="{}">{} {}</a>"#,
            escape(&url),
            label("webDemo", "Web Demo"),
            icon("external")
        )
    };
    format!(
        concat!(
            r#"<article class="iteration"><header>"#,
            r#"<div class="iteration-head"><h2>{name}</h2><div class="sprint-framework">{chips}</div></div></header>"#,
            r#"<div class="inventory-hero"><div><div class="big-rate" dir="ltr">{total}</div>"#,
            r#"<div class="small-label" data-i18n="totalTests">Total tests</div></div>"#,
            r#"<div class="inventory-rate"><strong dir="ltr">{rate}</strong>"#,
            r#"<div class="small-label">{rate_label}</div></div></div>"#,
            r#"<div class="inventory-status">{outcomes}</div><dl class="metrics">{metrics}</dl>"#,
            r#"<div class="actions"><div class="report-links">{links}</div><div class="demo-actions">{preview}{demo}</div></div></article>"#,
        ),
        name = project_name(project),
        total = number(totals.map(|m| m.total)),
        rate = percent(rate),
        rate_label = label("rate", "Pass rate"),
        outcomes = outcomes,
        chips = chips,
        metrics = metrics,
        links = links,
        preview = preview,
        demo = demo,
    )
}

fn related_report() -> String {
    format!(
        concat!(
            r#"<footer class="related-card">"#,
            r#"<a href="{}" target="_blank" rel="noopener noreferrer">"#,
            r#"<span class="related-icon">{}</span>"#,
            r#"<span class="related-text">"#,
            r#"<strong>{}</strong></span><span class="related-arrow">{}</span>"#,
            r#"</a></footer>"#,
        ),
        RELATED_REPORT_URL,
        icon("report"),
        label("advancedReportTitle", RELATED_REPORT_TITLE),
        icon("external"),
    )
}

pub fn render(projects: &[Project], results: &[ProjectResult], assets: &Path) -> Result<String> {
    let source = https_url(&env::var("SOURCE_REPOSITORY").unwrap_or_default());
    let css = fs::read_to_string(assets.join("dist/style.css"))?;
    let script = fs::read_to_string(assets.join("dist/app.js"))?;
    let locales: BTreeMap<String, BTreeMap<String, String>> =
        serde_json::from_str(&fs::read_to_string(assets.join("locales.json"))?)?;
    let mut options = String::new();
    let codes = std::iter::once("en").chain(
        locales
            .keys()
            .map(String::as_str)
            .filter(|code| *code != "en"),
    );
    for code in codes {
        if let Some(data) = locales.get(code) {
            let name = escape(data.get("name").map(String::as_str).unwrap_or(code));
            let code = escape(code);
            options.push_str(&format!(r#"<button type="button" class="locale-option" data-locale="{code}" aria-pressed="false"><span class="locale-text"><span class="locale-name" lang="{code}" dir="auto">{name}</span><span class="locale-code" dir="ltr">{code}</span></span><span class="check" aria-hidden="true">✓</span></button>"#));
        }
    }
    let github = if source.is_empty() {
        format!(
            r#"<span class="icon-button repo-link" aria-disabled="true" data-label="github" title="GitHub repository">{}</span>"#,
            icon("github")
        )
    } else {
        format!(
            r#"<a class="icon-button repo-link" href="{}" data-label="github" aria-label="GitHub repository" title="GitHub repository">{}</a>"#,
            escape(&source),
            icon("github")
        )
    };
    let site_link = format!(
        r#"<a class="icon-button site-link" href="{}" lang="en" aria-label="{}" title="{}">{}</a>"#,
        escape(SITE_URL),
        escape(SITE_NAME),
        escape(SITE_NAME),
        icon("university")
    );
    let toolbar = format!(
        r#"<nav class="toolbar" data-label="controls" aria-label="Site controls">{site_link}<div class="toolbar-actions"><button type="button" class="icon-button" id="theme" data-label="theme" aria-label="Toggle theme" title="Toggle theme">{}{}</button><button type="button" class="icon-button" data-dialog="locale" data-label="language" aria-label="Language" title="Language">{}</button>{github}</div></nav>"#,
        icon("sun"),
        icon("moon"),
        icon("globe")
    );
    let locale = format!(
        r#"<dialog id="locale" class="locale-modal" aria-labelledby="title-locale"><div class="locale-header">{}<div class="locale-search">{}<input id="locale-search" type="search" data-label="searchLanguages" data-placeholder="searchLanguages" placeholder="Search languages" aria-label="Search languages" aria-controls="locale-options" autocomplete="off" spellcheck="false" autofocus></div></div><div id="locale-options" class="locale-options">{options}</div></dialog>"#,
        dialog_head("locale", &label("language", "Language")),
        icon("search")
    );
    let (title, description, language) = (escape(TITLE), escape(SUBTITLE), LANGUAGE);
    let data = serde_json::to_string(&locales)?.replace('<', "\\u003c");
    let cards = projects
        .iter()
        .zip(results)
        .map(|(project, result)| card(project, result))
        .collect::<String>();
    let previews = projects.iter().map(preview_dialog).collect::<String>();
    let metadata = metadata::generate(&source)?;
    let related = related_report();
    Ok(format!(
        r#"<!doctype html><html lang="{language}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light dark">{metadata}<style>{css}</style></head><body><main class="page">{toolbar}<header class="intro"><h1 data-i18n="title">{title}</h1><p data-i18n="subtitle">{description}</p></header><section class="cards" data-label="title" aria-label="{title}">{cards}</section>{related}</main>{locale}{previews}<script type="application/json" id="locales">{data}</script><script>{script}</script></body></html>"#
    ))
}

pub fn add_home(path: &Path, root: &Path) -> Result<()> {
    let mut text = fs::read_to_string(path)?;
    if text.contains("id=\"report-home\"") {
        return Ok(());
    }
    let depth = path
        .parent()
        .context("Missing report parent")?
        .strip_prefix(root)?
        .components()
        .count();
    let home = format!("{}index.html", "../".repeat(depth));
    let control = format!(
        r#"<a id="report-home" href="{home}" title="Home" aria-label="Home" style="position:fixed;top:8px;left:8px;z-index:2147483647;display:inline-flex;align-items:center;justify-content:center;width:34px;height:34px;box-sizing:border-box;background:#fff;color:#245c9d;border:1px solid #e0e5ec;border-radius:8px;box-shadow:0 2px 8px #0002;text-decoration:none">{}</a>"#,
        icon("home").replace("<svg ", "<svg width=\"18\" height=\"18\" ")
    );
    if let Some(body) = regex::Regex::new(r"(?i)<body\b[^>]*>")?.find(&text) {
        text.insert_str(body.end(), &control);
        fs::write(path, text)?;
    }
    Ok(())
}
