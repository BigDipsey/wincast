use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::apps::is_installed;
use super::system::output_of;
use crate::platform::update::Installer;

const PROGRAM: &str = "/usr/bin/wincast";
const DEB: Installer = Installer { file: "wincast-linux-x64.deb", needs_password: true, install: install_deb };
const RPM: Installer = Installer { file: "wincast-linux-x64.rpm", needs_password: true, install: install_rpm };
const ARCHIVE: Installer =
    Installer { file: "wincast-linux-x64.tar.gz", needs_password: false, install: install_archive };
const RESTART: &str = r#"
count=0
while [ $count -lt 100 ] && kill -0 "$1" 2>/dev/null; do sleep 0.1; count=$((count + 1)); done
[ -z "$3" ] || sh "$3"
exec "$2" --hidden
"#;

pub fn installer() -> Option<Installer> {
    let program = std::env::current_exe().ok()?;
    if own_program().is_some_and(|own| own == program) {
        return Some(ARCHIVE);
    }
    let owns = |tool: &str, option: &str| output_of(tool, &[option, PROGRAM]).is_ok();
    if program != Path::new(PROGRAM) {
        None
    } else if is_installed("apt-get") && owns("dpkg-query", "-S") {
        Some(DEB)
    } else if is_installed("dnf") && owns("rpm", "-qf") {
        Some(RPM)
    } else {
        None
    }
}

pub fn update_folder() -> PathBuf {
    let chosen = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).filter(|folder| folder.is_absolute());
    let cache = chosen.or_else(|| Some(std::env::home_dir()?.join(".cache")));
    cache.unwrap_or_else(std::env::temp_dir).join("wincast/update")
}

fn own_program() -> Option<PathBuf> {
    std::env::home_dir()?.join(".local/bin/wincast").canonicalize().ok()
}

fn install_deb(package: &Path) -> Result<(), String> {
    install_package("apt-get", package)
}

fn install_rpm(package: &Path) -> Result<(), String> {
    install_package("dnf", package)
}

fn install_package(tool: &str, package: &Path) -> Result<(), String> {
    output_of("pkexec", &[tool, "install", "-y", &package.to_string_lossy()])?;
    restart(Path::new(PROGRAM), None)
}

fn install_archive(archive: &Path) -> Result<(), String> {
    let folder = archive.parent().ok_or("The download is gone")?;
    let program = own_program().ok_or("WinCast is not in ~/.local/bin anymore")?;
    output_of("tar", &["-xzf", &archive.to_string_lossy(), "-C", &folder.to_string_lossy()])?;
    restart(&program, Some(&folder.join("wincast/install.sh")))
}

fn restart(program: &Path, script: Option<&Path>) -> Result<(), String> {
    let mut shell = Command::new("sh");
    shell.args(["-c", RESTART, "sh", &std::process::id().to_string()]).arg(program).args(script);
    shell.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
    shell.spawn().map(|_| ()).map_err(|error| format!("Could not start WinCast again: {error}"))
}
