use semver::Version;

use crate::error::{ClawError, ClawResult};

pub const MINIMUM_SAFE_VERSION: &str = "2026.1.30";

pub fn parse_version(
    s: &str
) -> ClawResult<Version> 
{
    let clean = s.trim().trim_start_matches('v');
    Version::parse(clean).map_err(|e| ClawError::VersionParse(format!("{}: {}", s, e)))
}

/// Returns every CVE that affects the given version.
pub fn cves_affecting(v: &Version) -> Vec<CveInfo> {
    let mut cves = Vec::new();

    let v2026_1_25 = Version::new(2026, 1, 25);
    let v2026_1_29 = Version::new(2026, 1, 29);
    let v2026_1_30 = Version::new(2026, 1, 30);

    if v < &v2026_1_25 {
        cves.push(CveInfo {
            id: "CVE-2026-25157",
            severity: "CRITICAL",
            description: "Authentication bypass — gateway operates with zero auth",
            fixed_in: "2026.1.25",
        });
    }
    if v < &v2026_1_29 {
        cves.push(CveInfo {
            id: "CVE-2026-25253",
            severity: "CRITICAL (CVSS 8.8)",
            description: "One-click RCE via gateway token exfiltration through URL params",
            fixed_in: "2026.1.29",
        });
    }
    if v < &v2026_1_30 {
        cves.push(CveInfo {
            id: "CVE-2026-24763",
            severity: "HIGH",
            description: "Docker sandbox bypass — incomplete fix for CVE-2026-25253",
            fixed_in: "2026.1.30",
        });
        cves.push(CveInfo {
            id: "CVE-2026-25593",
            severity: "HIGH",
            description: "Privilege escalation in tool permission model",
            fixed_in: "2026.1.30",
        });
        cves.push(CveInfo {
            id: "CVE-2026-25475",
            severity: "HIGH",
            description: "Privilege escalation in tool permission model",
            fixed_in: "2026.1.30",
        });
    }
    cves
}


#[derive(Debug, Clone)]
pub struct CveInfo {
    pub id: &'static str,
    pub severity: &'static str,
    pub description: &'static str,
    pub fixed_in: &'static str,
}

impl std::fmt::Display for CveInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({}): {} - Fixed in {}", self.id, self.severity, self.description, self.fixed_in)
    }
}


