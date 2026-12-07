use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub id: String,
    pub course: String,
    pub name: String,
    pub frameworks: Vec<String>,
    pub acceptance: bool,
    pub repository_secret: String,
    pub ref_variable: String,
    pub demo_variable: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestStatus {
    Passed,
    Failed,
    Skipped,
    Unknown,
}

impl TestStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Passed => "Passed",
            Self::Failed => "Failed",
            Self::Skipped => "Skipped",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Debug)]
pub struct Scenario {
    pub feature: String,
    pub name: String,
    pub status: TestStatus,
    pub steps: Vec<[String; 2]>,
}

#[derive(Default)]
pub struct Metrics {
    pub total: usize,
    pub groups: usize,
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub unknown: usize,
}

impl Metrics {
    pub fn new(cases: &[Scenario]) -> Self {
        let mut result = Self::default();
        let mut groups = HashSet::new();
        for case in cases {
            groups.insert(&case.feature);
            result.total += 1;
            match case.status {
                TestStatus::Passed => result.passed += 1,
                TestStatus::Failed => result.failed += 1,
                TestStatus::Skipped => result.skipped += 1,
                TestStatus::Unknown => result.unknown += 1,
            }
        }
        result.groups = groups.len();
        result
    }
}

#[derive(Default)]
pub struct ProjectResult {
    pub unit: Option<Metrics>,
    pub acceptance: Option<Metrics>,
    pub unit_html: bool,
    pub acceptance_html: bool,
    pub pretty_html: bool,
    pub passed: bool,
}

impl ProjectResult {
    pub fn totals(&self, project: &Project) -> Option<Metrics> {
        let unit = self.unit.as_ref()?;
        let mut result = Metrics {
            total: unit.total,
            groups: unit.groups,
            passed: unit.passed,
            failed: unit.failed,
            skipped: unit.skipped,
            unknown: unit.unknown,
        };
        if project.acceptance {
            let acceptance = self.acceptance.as_ref()?;
            result.total += acceptance.total;
            result.groups += acceptance.groups;
            result.passed += acceptance.passed;
            result.failed += acceptance.failed;
            result.skipped += acceptance.skipped;
            result.unknown += acceptance.unknown;
        }
        Some(result)
    }
}
