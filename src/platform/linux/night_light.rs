use super::system::{is_desktop, output_of};

const GNOME: [&str; 2] = ["org.gnome.settings-daemon.plugins.color", "night-light-enabled"];
const KDE: [&str; 8] = [
    "call",
    "--session",
    "--dest=org.kde.kglobalaccel",
    "--object-path=/component/kwin",
    "--method=org.kde.kglobalaccel.Component.invokeShortcut",
    "--timeout=5",
    "--",
    "Toggle Night Color",
];

pub fn toggle_night_light() -> Result<(), String> {
    if is_desktop("KDE") {
        return output_of("gdbus", &KDE).map(|_| ());
    }
    let state = output_of("gsettings", &["get", GNOME[0], GNOME[1]]);
    let new = match state.map_err(|_| "Night Light needs GNOME or KDE")?.trim() {
        "true" => "false",
        _ => "true",
    };
    output_of("gsettings", &["set", GNOME[0], GNOME[1], new]).map(|_| ())
}
