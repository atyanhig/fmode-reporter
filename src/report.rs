//! Text and JSON rendering for permission reports.

use crate::mode;

/// A single permission report, ready to render.
pub struct Report<'a> {
    pub spec: &'a str,
    pub base: u32,
    pub mode: u32,
}

impl<'a> Report<'a> {
    /// Renders the human readable report used by the default output mode.
    pub fn text(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("spec:  {}\n", self.spec));
        out.push_str(&format!("base:  {}\n", mode::to_octal(self.base)));
        out.push_str(&format!("octal: {}\n", mode::to_octal(self.mode)));
        out.push_str(&format!("rwx:   {}\n", mode::to_rwx(self.mode)));
        let warnings = mode::warnings(self.mode);
        if warnings.is_empty() {
            out.push_str("flags: none\n");
        } else {
            out.push_str(&format!("flags: {}\n", warnings.join(", ")));
        }
        out
    }

    /// Renders a single line JSON object for scripts.
    pub fn json(&self) -> String {
        let warnings: Vec<String> = mode::warnings(self.mode)
            .iter()
            .map(|item| format!("\"{}\"", item))
            .collect();
        let mut out = String::new();
        out.push_str("{\"spec\":\"");
        out.push_str(self.spec);
        out.push_str("\",\"octal\":\"");
        out.push_str(&mode::to_octal(self.mode));
        out.push_str("\",\"rwx\":\"");
        out.push_str(&mode::to_rwx(self.mode));
        out.push_str("\",\"warnings\":[");
        out.push_str(&warnings.join(","));
        out.push_str("]}");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_report_lists_octal_and_rwx() {
        let report = Report {
            spec: "0755",
            base: 0,
            mode: 0o755,
        };
        let text = report.text();
        assert!(text.contains("octal: 0755"));
        assert!(text.contains("rwx:   rwxr-xr-x"));
        assert!(text.contains("flags: none"));
    }

    #[test]
    fn json_report_is_single_line() {
        let report = Report {
            spec: "0666",
            base: 0,
            mode: 0o666,
        };
        let json = report.json();
        assert_eq!(json.lines().count(), 1);
        assert!(json.contains("\"octal\":\"0666\""));
        assert!(json.contains("\"warnings\":[\"world writable\"]"));
    }
}
