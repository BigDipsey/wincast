const START: [u8; 4] = [0x43, 0x42, 0x01, 0x00];
const LENGTH: usize = 18;
const SWITCH: usize = 23;
const IS_ON: [u8; 2] = [0x10, 0x00];
const TIME: std::ops::Range<usize> = 10..15;

pub fn toggled(state: &[u8]) -> Option<Vec<u8>> {
    let is_known = state.get(..START.len()) == Some(&START) && state.get(SWITCH - START.len()..SWITCH) == Some(&START);
    if !is_known {
        return None;
    }
    let mut new = state.to_vec();
    match state.get(LENGTH)? {
        0x15 if state.get(SWITCH..SWITCH + IS_ON.len()) == Some(&IS_ON) => {
            new.drain(SWITCH..SWITCH + IS_ON.len());
            new[LENGTH] = 0x13;
        }
        0x13 => {
            new.splice(SWITCH..SWITCH, IS_ON);
            new[LENGTH] = 0x15;
        }
        _ => return None,
    }
    let digit = TIME.into_iter().find(|at| new[*at] != 0xff)?;
    new[digit] += 1;
    Some(new)
}

#[cfg(windows)]
pub fn toggle_night_light() -> Result<(), String> {
    use windows_sys::Win32::System::Registry::*;

    const KEY: &str = concat!(
        r"Software\Microsoft\Windows\CurrentVersion\CloudStore\Store\DefaultAccount\Current\",
        r"default$windows.data.bluelightreduction.bluelightreductionstate\",
        r"windows.data.bluelightreduction.bluelightreductionstate"
    );
    const UNKNOWN: &str = "Switch Night Light on once in the Windows settings first";

    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, value) = (wide(KEY), wide("Data"));
    let mut state = vec![0u8; 1024];
    let mut size = state.len() as u32;
    let kind = std::ptr::null_mut();
    let target = state.as_mut_ptr().cast();
    let result = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr(), RRF_RT_REG_BINARY, kind, target, &mut size)
    };
    if result != 0 {
        return Err(UNKNOWN.to_string());
    }
    let new = toggled(&state[..size as usize]).ok_or(UNKNOWN)?;
    let (data, size) = (new.as_ptr().cast(), new.len() as u32);
    match unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr(), REG_BINARY, data, size) } {
        0 => Ok(()),
        _ => Err("Windows did not accept the change".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::toggled;

    const OFF: [u8; 41] = [
        0x43, 0x42, 0x01, 0x00, 0x0A, 0x02, 0x01, 0x00, 0x2A, 0x06, 0xB1, 0xC2, 0xD3, 0xE4, 0x05, 0x2A, 0x2B, 0x0E,
        0x13, 0x43, 0x42, 0x01, 0x00, 0xD0, 0x0A, 0x02, 0xC6, 0x14, 0xAB, 0xCD, 0xEF, 0x81, 0x92, 0xA3, 0xB4, 0xED,
        0x01, 0x00, 0x00, 0x00, 0x00,
    ];

    #[test]
    fn switches_on_and_off_again() {
        let on = toggled(&OFF).unwrap();
        assert_eq!((on.len(), on[18], &on[23..26]), (43, 0x15, &[0x10, 0x00, 0xD0][..]));
        let off = toggled(&on).unwrap();
        assert_eq!((off.len(), off[18], off[10]), (41, 0x13, OFF[10] + 2));
        assert_eq!(off[11..], OFF[11..]);
    }

    #[test]
    fn leaves_unknown_data_alone() {
        assert_eq!(toggled(&[]), None);
        assert_eq!(toggled(&OFF[..20]), None);
        assert_eq!(toggled(&[0; 43]), None);
    }
}
