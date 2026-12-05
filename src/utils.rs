use similar::{ChangeTag, TextDiff};

const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

pub fn print_yaml_diff(old_str: &str, new_str: &str) {
    let diff = TextDiff::from_lines(old_str, new_str);

    for change in diff.iter_all_changes() {
        let sign = match change.tag() {
            ChangeTag::Delete => format!("{RED}-"),
            ChangeTag::Insert => format!("{GREEN}+"),
            ChangeTag::Equal => " ".to_string(),
        };
        print!("{sign} {change}{RESET}");
    }
}

pub fn read_yaml_file(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Failed to read '{path}': {e}"))?;

    // UTF-16 Little Endian BOM: FF FE
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16(&u16s).map_err(|e| format!("Invalid UTF-16LE in '{path}': {e}"));
    }

    // UTF-16 Big Endian BOM: FE FF
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16(&u16s).map_err(|e| format!("Invalid UTF-16BE in '{path}': {e}"));
    }

    // UTF-8 BOM: EF BB BF (strip if present)
    let utf8_bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    String::from_utf8(utf8_bytes.to_vec()).map_err(|e| format!("Invalid UTF-8 in '{path}': {e}"))
}
