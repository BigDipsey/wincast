use std::path::PathBuf;

use ashpd::desktop::ResponseError;
use ashpd::desktop::screenshot::Screenshot;

use super::apps::is_installed;
use super::system::{is_desktop, output_of};
use crate::platform::user_folder;

const TOOLS: [(&str, &[&str], &[&str]); 4] = [
    ("maim", &[], &["-s"]),
    ("scrot", &[], &["-s"]),
    ("gnome-screenshot", &["-f"], &["-a", "-f"]),
    ("import", &["-window", "root"], &[]),
];
const CANCELLED: [&str; 2] = ["cancel", "abort"];

pub fn capture(only_area: bool) -> Result<(), String> {
    let is_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|display| !display.is_empty());
    let result = if is_desktop("KDE") && is_installed("spectacle") {
        output_of("spectacle", &["--background", if only_area { "--region" } else { "--fullscreen" }]).map(|_| ())
    } else if !is_wayland {
        with_x11_tool(only_area)
    } else if is_installed("grim") && !is_desktop("GNOME") {
        with_grim(only_area)
    } else {
        ask_desktop(only_area)
    };
    result.or_else(|error| match CANCELLED.iter().any(|word| error.to_lowercase().contains(word)) {
        true => Ok(()),
        false => Err(error),
    })
}

fn with_x11_tool(only_area: bool) -> Result<(), String> {
    let Some((tool, all, area)) = TOOLS.iter().find(|tool| is_installed(tool.0)) else {
        return ask_desktop(only_area);
    };
    let picture = new_picture()?;
    output_of(tool, &[if only_area { *area } else { *all }, &[&picture]].concat())?;
    announce(&picture);
    Ok(())
}

fn with_grim(only_area: bool) -> Result<(), String> {
    let picture = new_picture()?;
    if only_area {
        let area = output_of("slurp", &[])?;
        output_of("grim", &["-g", area.trim(), &picture])?;
    } else {
        output_of("grim", &[&picture])?;
    }
    announce(&picture);
    Ok(())
}

fn ask_desktop(only_area: bool) -> Result<(), String> {
    let result = ashpd::zbus::block_on(async {
        let request = Screenshot::request().interactive(only_area).modal(false).send().await?;
        request.response()
    });
    match result {
        Ok(_) | Err(ashpd::Error::Response(ResponseError::Cancelled)) => Ok(()),
        Err(error) => Err(format!("Your desktop did not take a screenshot: {error}")),
    }
}

fn new_picture() -> Result<String, String> {
    let folder = user_folder("Pictures").unwrap_or_else(|| PathBuf::from("/tmp")).join("Screenshots");
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let name = chrono::Local::now().format("Screenshot %Y-%m-%d %H-%M-%S.png").to_string();
    Ok(folder.join(name).display().to_string())
}

fn announce(picture: &str) {
    if is_installed("notify-send") {
        let _ = output_of("notify-send", &["--app-name=WinCast", "Screenshot saved", picture]);
    }
}
