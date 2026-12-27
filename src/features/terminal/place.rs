use std::path::{Component, Path, PathBuf};

pub fn target_folder(command: &str, current: &Path, home: &Path) -> Option<PathBuf> {
    let rest = command.strip_prefix("cd").filter(|rest| rest.is_empty() || rest.starts_with(' '))?;
    if rest.contains(['&', ';', '|']) {
        return None;
    }
    let rest = rest.trim();
    let rest = rest.strip_prefix("/d ").unwrap_or(rest).trim().trim_matches(['"', '\'']);
    let path = match rest.strip_prefix('~') {
        Some(rest) => home.join(rest.trim_start_matches(['/', '\\'])),
        None if rest.is_empty() => home.to_path_buf(),
        None if rest.ends_with(':') => PathBuf::from(format!("{rest}\\")),
        None => current.join(rest),
    };
    let mut target = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => drop(target.pop()),
            Component::CurDir => {}
            part => target.push(part),
        }
    }
    Some(target)
}

pub fn short(folder: &Path, home: &Path) -> String {
    match folder.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => Path::new("~").join(rest).display().to_string(),
        Err(_) => folder.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{short, target_folder};

    #[test]
    fn follows_cd() {
        let target = |command| target_folder(command, Path::new("/home/me/code"), Path::new("/home/me"));
        let at = |path: &str| Some(PathBuf::from(path));
        assert_eq!((target("cd"), target("cd ~/docs")), (at("/home/me"), at("/home/me/docs")));
        assert_eq!(
            (target("cd ../a/./b"), target("cd \"my shop\"")),
            (at("/home/me/a/b"), at("/home/me/code/my shop"))
        );
        assert_eq!((target("cd /etc"), target("cd /d /etc")), (at("/etc"), at("/etc")));
        assert_eq!((target("cdk deploy"), target("cd shop && npm start")), (None, None));
    }

    #[test]
    fn shortens_the_home_folder() {
        let short = |folder| PathBuf::from(short(Path::new(folder), Path::new("/home/me")));
        assert_eq!([short("/home/me"), short("/home/me/a"), short("/etc")], ["~", "~/a", "/etc"].map(PathBuf::from));
    }
}
