pub fn user_variable(name: &str) -> Option<String> {
    let value = std::env::var(name).ok().or_else(|| saved_variable(name))?;
    Some(value.trim().to_string()).filter(|value| !value.is_empty())
}

#[cfg(not(windows))]
fn saved_variable(_: &str) -> Option<String> {
    None
}

#[cfg(windows)]
fn saved_variable(name: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};

    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, name) = (wide("Environment"), wide(name));
    let mut value = vec![0u16; 1024];
    let mut size = (value.len() * size_of::<u16>()) as u32;
    let kind = std::ptr::null_mut();
    let target = value.as_mut_ptr().cast();
    let result =
        unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, kind, target, &mut size) };
    let length = value.iter().position(|letter| *letter == 0)?;
    (result == 0).then(|| String::from_utf16_lossy(&value[..length]))
}
