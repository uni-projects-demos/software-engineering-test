use anyhow::Result;
use serde::Serialize;
use std::env;
use url::Url;

pub const TITLE: &str = "Software Engineering JUnit/Cucumber Test Reports";
pub const SUBTITLE: &str = concat!(
    "University of Canterbury SENG201 and SENG301 Software Engineering: ",
    "BDD Vehicle Registration and Airport Parking JavaFX GUI and CLI apps",
);
const SEO_TITLE: &str = "SENG Test | JUnit & Cucumber";
const SEO_DESCRIPTION: &str = concat!(
    "Multilingual acceptance-test reporting dashboard for University of Canterbury undergraduate Software Engineering SENG301 and SENG201 ",
    "BDD Vehicle Registration and Airport Parking JavaFX GUI and CLI app projects, featuring JUnit and Cucumber/Gherkin reports."
);
const SEO_IMAGE: &str = "https://github.com/r055a.png";
const SEO_IMAGE_ALT: &str = "Adam Ross’s GitHub avatar";
pub const LANGUAGE: &str = "en-NZ";
pub const SITE_NAME: &str = "University Projects Demos";
pub const SITE_URL: &str = "https://uni-projects-demos.github.io/";
const AUTHOR: &str = "Adam Ross";
const AUTHOR_URL: &str = "https://github.com/r055a";
const KEYWORDS: &str = concat!(
    "Software Engineering, University of Canterbury, SENG201, SENG301, ",
    "Behaviour-Driven Development, Behavior-Driven Development, BDD, ",
    "JUnit, Cucumber, Gherkin, Mockito, Java, JavaFX, GUI, CLI, Maven, SQLite, ",
    "unit testing, acceptance testing, software testing, automated testing, test automation, ",
    "test reports, test results, software quality, GitHub Actions, workflow automation, ",
    "Christchurch Airport Parking, airport parking, parking management, ",
    "vehicle registration, warrant of fitness, WoF, New Zealand, ",
    "Rust, TypeScript, SCSS, web demo, university projects, test, tests, testing, gradle, ",
    "requirements elicitation, test-driven development, tdd, web app, web application, ",
    "website, site, web UI, UI, web user interface, website user interface, user interface, ",
    "Canterbury, Christchurch, SENG, NZ, code quality, code, graphical user interface, command line interface, ",
    "user story, Christchurch International Airport, Christchurch International Airport parking, ",
    "airport, parking, vehicle, registration, register, vehicle register, nzta, new zealand transport authority, ",
    "vehicle management, university, university project, project, projects, education, undergraduate, database, ",
    "local database, SQL, SQLite, MySQ, multilingual, i18n"
);

pub fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

pub fn https_url(value: &str) -> String {
    let value = value.trim();
    if Url::parse(value).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
    }) && !value.chars().any(char::is_whitespace)
    {
        value.into()
    } else {
        String::new()
    }
}

fn canonical_url(value: &str) -> Option<String> {
    let mut url = Url::parse(&https_url(value)).ok()?;
    if url.query().is_some() || url.fragment().is_some() {
        return None;
    }
    if !url.path().ends_with('/') {
        url.path_segments_mut().ok()?.push("");
    }
    Some(url.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Person {
    #[serde(rename = "@type")]
    kind: &'static str,
    name: &'static str,
    same_as: &'static str,
}

#[derive(Serialize)]
struct WebSite {
    #[serde(rename = "@type")]
    kind: &'static str,
    name: &'static str,
    url: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SoftwareSourceCode<'a> {
    #[serde(rename = "@type")]
    kind: &'static str,
    name: &'static str,
    programming_language: &'static [&'static str],
    #[serde(skip_serializing_if = "Option::is_none")]
    code_repository: Option<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WebApplication<'a> {
    #[serde(rename = "@context")]
    context: &'static str,
    #[serde(rename = "@type")]
    kind: &'static str,
    name: &'static str,
    description: &'static str,
    image: &'static str,
    keywords: &'static str,
    application_category: &'static str,
    operating_system: &'static str,
    browser_requirements: &'static str,
    in_language: &'static str,
    author: Person,
    about: [SoftwareSourceCode<'a>; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    has_part: Option<SoftwareSourceCode<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_part_of: Option<WebSite>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<&'a str>,
}

fn parent_site(canonical: Option<&str>) -> Option<WebSite> {
    let page = Url::parse(canonical?).ok()?;
    let parent = Url::parse(SITE_URL).ok()?;
    (page.origin() == parent.origin()).then_some(WebSite {
        kind: "WebSite",
        name: SITE_NAME,
        url: SITE_URL,
    })
}

fn meta_tag(attribute: &str, name: &str, content: &str) -> String {
    format!(
        r#"<meta {attribute}="{}" content="{}">"#,
        escape(name),
        escape(content),
    )
}

fn analytics() -> String {
    let id = env::var("GOOGLE_ANALYTICS_ID").unwrap_or_default();
    if !regex::Regex::new(r"^G-[A-Z0-9]+$").is_ok_and(|pattern| pattern.is_match(&id)) {
        return String::new();
    }
    format!(
        r#"<script async src="https://www.googletagmanager.com/gtag/js?id={id}"></script>
<script>
window.dataLayer = window.dataLayer || [];
function gtag() {{ dataLayer.push(arguments); }}
gtag('js', new Date());
gtag('config', '{id}');
</script>"#,
    )
}

pub fn generate(source: &str) -> Result<String> {
    let canonical = canonical_url(&env::var("PAGES_BASE_URL").unwrap_or_default());
    let schema = WebApplication {
        context: "https://schema.org",
        kind: "WebApplication",
        name: SEO_TITLE,
        description: SEO_DESCRIPTION,
        image: SEO_IMAGE,
        keywords: KEYWORDS,
        application_category: "EducationalApplication",
        operating_system: "Any",
        browser_requirements: "Requires JavaScript",
        in_language: LANGUAGE,
        author: Person {
            kind: "Person",
            name: AUTHOR,
            same_as: AUTHOR_URL,
        },
        about: [
            SoftwareSourceCode {
                kind: "SoftwareSourceCode",
                name: "SENG201 Airport Parking",
                programming_language: &["Java"],
                code_repository: None,
            },
            SoftwareSourceCode {
                kind: "SoftwareSourceCode",
                name: "SENG301 Vehicle Registration",
                programming_language: &["Java"],
                code_repository: None,
            },
        ],
        has_part: (!source.is_empty()).then_some(SoftwareSourceCode {
            kind: "SoftwareSourceCode",
            name: "Software Engineering Test Reporting Workflow",
            programming_language: &["Rust", "TypeScript", "SCSS"],
            code_repository: Some(source),
        }),
        is_part_of: parent_site(canonical.as_deref()),
        url: canonical.as_deref(),
    };

    let mut tags = vec![
        format!("<title>{}</title>", escape(SEO_TITLE)),
        format!(r#"<link rel="icon" href="{}">"#, escape(SEO_IMAGE)),
    ];
    let named = [
        ("theme-color", "#142c3e"),
        ("description", SEO_DESCRIPTION),
        ("keywords", KEYWORDS),
        ("author", AUTHOR),
        ("robots", "index, follow, max-image-preview:large"),
        ("twitter:card", "summary_large_image"),
        ("twitter:title", SEO_TITLE),
        ("twitter:description", SEO_DESCRIPTION),
        ("twitter:image", SEO_IMAGE),
        ("twitter:image:alt", SEO_IMAGE_ALT),
    ];
    tags.extend(
        named
            .iter()
            .map(|&(name, content)| meta_tag("name", name, content)),
    );

    let properties = [
        ("og:type", "website"),
        ("og:title", SEO_TITLE),
        ("og:description", SEO_DESCRIPTION),
        ("og:image", SEO_IMAGE),
        ("og:image:secure_url", SEO_IMAGE),
        ("og:image:alt", SEO_IMAGE_ALT),
        ("og:locale", "en_NZ"),
    ];
    tags.extend(
        properties
            .iter()
            .map(|&(name, content)| meta_tag("property", name, content)),
    );
    if schema.is_part_of.is_some() {
        tags.push(meta_tag("property", "og:site_name", SITE_NAME));
    }
    if let Some(url) = canonical.as_deref() {
        tags.push(format!(r#"<link rel="canonical" href="{}">"#, escape(url)));
        tags.push(meta_tag("property", "og:url", url));
    }

    let json = serde_json::to_string_pretty(&schema)?.replace('<', "\\u003c");
    tags.push(format!(
        r#"<script type="application/ld+json">{json}</script>"#
    ));
    let tracking = analytics();
    if !tracking.is_empty() {
        tags.push(tracking);
    }
    Ok(tags.join("\n"))
}
