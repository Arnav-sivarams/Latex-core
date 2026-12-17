//! Hidden, layout-neutral PDF trace stamp.
//!
//! Every compiled PDF carries the snapshot id of the exact source that produced it, both as
//! invisible white text in the top-left page corner of every page and as a custom
//! `/LatexCoreTrace` entry in the PDF information dictionary. The snapshot id is the SHA-256 of
//! the immutable workspace manifest, so administrators can resolve it to the papers, accounts
//! and exact TeX files that produced the PDF. Because the token is derived from the snapshot,
//! which is already part of the compile key, cached artifacts stay correct.
//!
//! The stamp is prepended to the first line of the materialized main file without adding a
//! newline, so line numbers in logs and synctex data stay unchanged. The stored snapshot is never
//! modified. All TeX is guarded so documents without the LaTeX hook system compile unchanged.

use core_types::SnapshotId;

/// Visible prefix of the token inside the PDF text layer.
pub const PDF_TRACE_TEXT_PREFIX: &str = "LatexCoreTrace-";
/// Custom PDF information dictionary key that carries the token.
pub const PDF_TRACE_INFO_KEY: &str = "LatexCoreTrace";

/// Token embedded in PDFs for a snapshot: upper-case hex, which avoids font ligatures.
#[must_use]
pub fn pdf_trace_token(snapshot: SnapshotId) -> String {
    snapshot.to_hex().to_ascii_uppercase()
}

/// Accepts a token as pasted from a PDF (`LatexCoreTrace-ABC…`, `(abc…)`, any case, spaces).
#[must_use]
pub fn parse_pdf_trace_token(value: &str) -> Option<SnapshotId> {
    let compact: String = value.chars().filter(|c| !c.is_whitespace()).collect();
    let trimmed = compact
        .strip_prefix(PDF_TRACE_TEXT_PREFIX)
        .or_else(|| compact.strip_prefix(PDF_TRACE_INFO_KEY))
        .unwrap_or(&compact)
        .trim_matches(|c: char| matches!(c, '(' | ')' | ':' | '-' | '/'));
    trimmed.to_ascii_lowercase().parse().ok()
}

/// TeX code placed on the first line of the main file. Contains no newline.
#[must_use]
pub fn pdf_trace_tex(snapshot: SnapshotId) -> String {
    const ON: &str = "q 1 g 1 G 3 Tr";
    let token = pdf_trace_token(snapshot);
    let info = [PDF_TRACE_INFO_KEY, " (", token.as_str(), ")"].concat();
    [
        r"\ifdefined\AddToHook",
        r"\def\LatexCoreTraceOn{\special{color push gray 1}}",
        r"\def\LatexCoreTraceOff{\special{color pop}}",
        r"\def\LatexCoreTraceInfo{}",
        r"\ifdefined\pdfextension",
        r"\def\LatexCoreTraceOn{\pdfextension literal{",
        ON,
        r"}}\def\LatexCoreTraceOff{\pdfextension literal{Q}}",
        r"\def\LatexCoreTraceInfo{\pdfextension info{/",
        info.as_str(),
        r"}}",
        r"\else\ifdefined\pdfliteral\ifnum\pdfoutput>0 ",
        r"\def\LatexCoreTraceOn{\pdfliteral{",
        ON,
        r"}}\def\LatexCoreTraceOff{\pdfliteral{Q}}",
        r"\def\LatexCoreTraceInfo{\pdfinfo{/",
        info.as_str(),
        r"}}\fi",
        r"\else\ifdefined\XeTeXversion",
        r"\def\LatexCoreTraceInfo{\special{pdf:docinfo<</",
        PDF_TRACE_INFO_KEY,
        "(",
        token.as_str(),
        r")>>}}",
        r"\fi\fi\fi",
        r"\AddToHook{shipout/foreground}{\put(0,0){\makebox(0,0)[lt]{",
        r"\LatexCoreTraceOn\normalfont\fontsize{2}{2}\selectfont ",
        PDF_TRACE_TEXT_PREFIX,
        token.as_str(),
        r"\LatexCoreTraceOff}}}",
        r"\AddToHook{begindocument/end}{\LatexCoreTraceInfo}",
        r"\fi",
    ]
    .concat()
}

/// Returns the main-file bytes with the stamp prepended to the first source line.
///
/// A UTF-8 byte-order mark stays first, and a `%&` format line keeps its position by stamping
/// the next line instead. Files that are not UTF-8 text are left unchanged.
#[must_use]
pub fn stamp_main_source(bytes: &[u8], snapshot: SnapshotId) -> Option<Vec<u8>> {
    std::str::from_utf8(bytes).ok()?;
    let bom = if bytes.starts_with(b"\xEF\xBB\xBF") {
        3
    } else {
        0
    };
    let mut insert_at = bom;
    if bytes[bom..].starts_with(b"%&") {
        let newline = bytes[bom..].iter().position(|byte| *byte == b'\n')?;
        insert_at = bom + newline + 1;
    }
    let stamp = pdf_trace_tex(snapshot);
    let mut output = Vec::with_capacity(bytes.len() + stamp.len());
    output.extend_from_slice(&bytes[..insert_at]);
    output.extend_from_slice(stamp.as_bytes());
    output.extend_from_slice(&bytes[insert_at..]);
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> SnapshotId {
        "3fa9c1d2e4b5a6978877665544332211aabbccddeeff00112233445566778899"
            .parse()
            .expect("snapshot")
    }

    #[test]
    fn stamp_keeps_line_count_and_source_text() {
        let source = b"\\documentclass{article}\n\\begin{document}\nHi\n\\end{document}\n";
        let stamped = stamp_main_source(source, snapshot()).expect("stamped");
        assert_eq!(
            String::from_utf8_lossy(&stamped).lines().count(),
            String::from_utf8_lossy(source).lines().count()
        );
        assert!(stamped.ends_with(source));
        let text = String::from_utf8(stamped).expect("utf8");
        assert!(text.starts_with("\\ifdefined\\AddToHook"));
        assert!(text.contains(
            "LatexCoreTrace-3FA9C1D2E4B5A6978877665544332211AABBCCDDEEFF00112233445566778899"
        ));
        let braces = text.chars().fold(0_i32, |depth, c| match c {
            '{' => depth + 1,
            '}' => depth - 1,
            _ => depth,
        });
        assert_eq!(braces, 0);
    }

    #[test]
    fn stamp_respects_bom_and_format_line() {
        let bom = b"\xEF\xBB\xBF\\documentclass{article}\n";
        let stamped = stamp_main_source(bom, snapshot()).expect("stamped");
        assert!(stamped.starts_with(b"\xEF\xBB\xBF\\ifdefined"));
        let format = b"%&pdflatex\n\\documentclass{article}\n";
        let stamped = stamp_main_source(format, snapshot()).expect("stamped");
        assert!(stamped.starts_with(b"%&pdflatex\n\\ifdefined"));
        assert!(stamp_main_source(b"%&only-format-line", snapshot()).is_none());
        assert!(stamp_main_source(&[0xff, 0xfe], snapshot()).is_none());
    }

    #[test]
    fn tokens_round_trip_from_pdf_text_and_info() {
        let id = snapshot();
        let token = pdf_trace_token(id);
        assert_eq!(parse_pdf_trace_token(&token), Some(id));
        assert_eq!(
            parse_pdf_trace_token(&format!(" LatexCoreTrace-{token} ")),
            Some(id)
        );
        assert_eq!(
            parse_pdf_trace_token(&format!("LatexCoreTrace ({token})")),
            Some(id)
        );
        assert_eq!(parse_pdf_trace_token(&id.to_hex()), Some(id));
        assert_eq!(parse_pdf_trace_token("LatexCoreTrace-XYZ"), None);
        assert_eq!(parse_pdf_trace_token(""), None);
    }
}
