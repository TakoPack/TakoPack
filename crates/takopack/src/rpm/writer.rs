//! Line-oriented spec writing.

use std::fmt::{Display, Write as _};

/// Buffered RPM spec writer.
#[derive(Debug, Default)]
pub(crate) struct SpecWriter {
    out: String,
}

impl SpecWriter {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Write one aligned `key: value` field.
    pub(crate) fn field(&mut self, key: &str, value: impl Display) {
        writeln!(self.out, "{key:<15} {value}").expect("writing to String cannot fail");
    }

    /// Write a raw line.
    pub(crate) fn line(&mut self, value: impl Display) {
        writeln!(self.out, "{value}").expect("writing to String cannot fail");
    }

    pub(crate) fn blank(&mut self) {
        self.out.push('\n');
    }

    pub(crate) fn finish(self) -> String {
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_fields_and_keeps_raw_lines() {
        let mut writer = SpecWriter::new();
        writer.field("Name:", "demo");
        writer.line("%description");
        writer.blank();
        writer.field("BuildRequires:", "crate(serde-1) >= 1");

        assert_eq!(
            writer.finish(),
            "Name:           demo\n%description\n\nBuildRequires:  crate(serde-1) >= 1\n"
        );
    }
}
