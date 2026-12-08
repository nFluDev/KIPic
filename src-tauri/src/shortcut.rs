/// En az bir Ctrl, Shift veya Cmd/Win gerekir. Yalnız Shift, yazı tuşlarıyla
/// kabul edilmez; yoksa büyük harf yazılamaz.
pub fn is_allowed(shortcut: &str) -> bool {
    let mut parts: Vec<String> = shortcut.split('+').map(|p| p.trim().to_lowercase()).collect();
    let Some(key) = parts.pop() else { return false };
    let strong = parts
        .iter()
        .any(|m| matches!(m.as_str(), "ctrl" | "control" | "super" | "cmd" | "command"));
    let shift = parts.iter().any(|m| m == "shift");
    let function_key = key
        .strip_prefix('f')
        .is_some_and(|n| n.parse::<u8>().is_ok());
    !key.is_empty() && (strong || (shift && function_key))
}

#[cfg(test)]
mod tests {
    use super::is_allowed;

    #[test]
    fn rules() {
        assert!(is_allowed("Super+Shift+P"));
        assert!(is_allowed("Ctrl+K"));
        assert!(is_allowed("Shift+F8"));
        assert!(!is_allowed("Shift+P"));
        assert!(!is_allowed("Alt+P"));
        assert!(!is_allowed("P"));
        assert!(!is_allowed(""));
    }
}
