use crate::Diagnostic;

/// A diagnostic for byte `offset` of `source`.
pub(crate) fn at(
    file: &str,
    source: &str,
    offset: usize,
    message: impl Into<String>,
) -> Diagnostic {
    let before = &source[..source.floor_char_boundary(offset.min(source.len()))];
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
    Diagnostic {
        file: file.to_string(),
        message: message.into(),
        line: Some(line as u32),
        column: Some(column as u32),
    }
}

pub(crate) fn whole_file(file: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        file: file.to_string(),
        message: message.into(),
        line: None,
        column: None,
    }
}
