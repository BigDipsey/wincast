pub fn announce(title: &str, text: &str) {
    if let Err(error) = show(title, text, false) {
        eprintln!("Could not show a notification: {error}");
    }
}

pub fn notify(title: &str, text: &str) {
    if let Err(error) = show(title, text, true) {
        eprintln!("Could not show a notification: {error}");
        let message = format!("{title}\n\n{text}");
        std::thread::spawn(move || crate::platform::show_error(&message));
    }
}

#[cfg(not(windows))]
use crate::platform::linux::notification::show;

#[cfg(windows)]
fn show(title: &str, text: &str, is_alarm: bool) -> Result<(), String> {
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
    use windows::core::HSTRING;

    const ID: &str = "WinCast";

    let show = || {
        let content = XmlDocument::new()?;
        content.LoadXml(&HSTRING::from(toast(title, text, is_alarm)))?;
        let toast = ToastNotification::CreateToastNotification(&content)?;
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(ID))?.Show(&toast)
    };
    register(ID)?;
    show().map_err(|error| error.message())
}

#[cfg(windows)]
fn register(id: &str) -> Result<(), String> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegSetKeyValueW};

    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, value) = (wide(&format!(r"Software\Classes\AppUserModelId\{id}")), wide("DisplayName"));
    let name = wide(id);
    let (data, size) = (name.as_ptr().cast(), size_of_val(name.as_slice()) as u32);
    match unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr(), REG_SZ, data, size) } {
        ERROR_SUCCESS => Ok(()),
        error => Err(format!("error {error}")),
    }
}

#[cfg(any(windows, test))]
const ALARM: (&str, &str) = (
    "<toast scenario=\"alarm\">",
    "<actions><action content=\"OK\" arguments=\"dismiss\" activationType=\"system\"/></actions>\
     <audio src=\"ms-winsoundevent:Notification.Looping.Alarm\"/></toast>",
);

#[cfg(any(windows, test))]
fn toast(title: &str, text: &str, is_alarm: bool) -> String {
    let safe = |text: &str| {
        let text: String = text.chars().filter(|letter| !letter.is_control()).collect();
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    };
    let (start, end) = if is_alarm { ALARM } else { ("<toast>", "</toast>") };
    let (title, text) = (safe(title), safe(text));
    let content = format!("<text>{title}</text><text>{text}</text>");
    format!("{start}<visual><binding template=\"ToastGeneric\">{content}</binding></visual>{end}")
}

#[cfg(test)]
mod tests {
    use super::toast;

    #[test]
    fn keeps_names_out_of_the_markup() {
        let toast = toast("Fish & <chips>", "Time is up", true);
        assert!(toast.contains("<text>Fish &amp; &lt;chips&gt;</text><text>Time is up</text>"));
    }
}
