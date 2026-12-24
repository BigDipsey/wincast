pub fn hex_color(text: &str) -> Option<u32> {
    let digits = text.trim().strip_prefix('#').filter(|digits| digits.len() == 6)?;
    Some(u32::from_str_radix(digits, 16).ok()? << 8 | 0xff)
}

#[cfg(test)]
mod tests {
    use super::hex_color;

    #[test]
    fn reads_hex_colors() {
        assert_eq!(hex_color(" #ff8800 "), Some(0xff8800ff));
        assert_eq!(hex_color("#fff"), None);
        assert_eq!(hex_color("orange"), None);
    }
}
