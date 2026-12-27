use std::collections::BTreeSet;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};

use serde_json::Value;

use super::console::target_folder;
use crate::storage::Completions;

const KNOWN: &str = include_str!("completions.json");
const MOST: usize = 30;
const MOST_FOLDERS: usize = 5000;
const JOINERS: [char; 3] = ['&', '|', ';'];
const SCRIPT_COMMANDS: [&str; 6] = ["npm run", "pnpm run", "pnpm", "yarn run", "yarn", "bun run"];
const BRANCH_COMMANDS: [&str; 6] = ["checkout", "switch", "merge", "rebase", "branch -d", "branch -D"];

pub fn with_known(own: Completions) -> Vec<(String, Vec<String>)> {
    let known: Completions = serde_json::from_str(KNOWN).unwrap_or_default();
    own.into_iter().chain(known).collect()
}

pub fn complete(text: &str, folder: &Path, home: &Path, lists: &[(String, Vec<String>)]) -> Vec<String> {
    let text = text.trim_start();
    if let Some(path) = text.strip_prefix("cd ") {
        return folders(path, folder, home).into_iter().map(|path| format!("cd {path}")).collect();
    }
    let start = text.rfind(JOINERS).map_or(0, |at| at + 1);
    let start = start + text[start..].len() - text[start..].trim_start().len();
    let (before, part) = text.split_at(start);
    let mut found: Vec<String> = Vec::new();
    let mut offer = |command: &str, rest: &str| {
        let line = format!("{before}{command}{rest}");
        if line != text.trim_end() && !found.contains(&line) {
            found.push(line);
        }
    };
    for (command, rests) in lists {
        let Some(rest) = rest_of(part, command) else { continue };
        let command = &part[..part.len() - rest.len()];
        rests.iter().filter(|known| starts_with(known, rest)).for_each(|known| offer(command, known));
    }
    if let Some(rest) = SCRIPT_COMMANDS.iter().find_map(|command| rest_of(part, command)) {
        let command = &part[..part.len() - rest.len()];
        scripts(folder).iter().filter(|name| starts_with(name, rest)).for_each(|name| offer(command, name));
    }
    if let Some(rest) = BRANCH_COMMANDS.iter().find_map(|command| rest_of(part, &format!("git {command}"))) {
        let command = &part[..part.len() - rest.len()];
        branches(folder).iter().filter(|name| starts_with(name, rest)).for_each(|name| offer(command, name));
    }
    if !part.is_empty() && !part.contains(' ') {
        lists.iter().filter(|(command, _)| starts_with(command, part)).for_each(|(command, _)| offer("", command));
    }
    found.truncate(MOST);
    found
}

fn rest_of<'a>(part: &'a str, command: &str) -> Option<&'a str> {
    let rest = part.strip_prefix(command)?;
    rest.starts_with(' ').then(|| rest.trim_start())
}

fn starts_with(text: &str, start: &str) -> bool {
    let mut letters = text.chars().flat_map(char::to_lowercase);
    start.chars().flat_map(char::to_lowercase).all(|letter| letters.next() == Some(letter))
}

fn folders(path: &str, folder: &Path, home: &Path) -> Vec<String> {
    let (parent, name) = path.split_at(path.rfind(['/', '\\']).map_or(0, |at| at + 1));
    let place = match parent {
        "" => Some(folder.to_path_buf()),
        parent => target_folder(&format!("cd {parent}"), folder, home),
    };
    let Some(Ok(files)) = place.map(std::fs::read_dir) else { return Vec::new() };
    let end = parent.chars().last().unwrap_or(MAIN_SEPARATOR);
    let names = files.take(MOST_FOLDERS).flatten().filter(|file| file.path().is_dir());
    let names = names.filter_map(|file| file.file_name().into_string().ok());
    let mut names: Vec<_> =
        names.filter(|found| starts_with(found, name) && (name.starts_with('.') || !found.starts_with('.'))).collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.truncate(MOST);
    names.into_iter().map(|name| format!("{parent}{name}{end}")).collect()
}

fn scripts(folder: &Path) -> Vec<String> {
    let file = folder.ancestors().map(|folder| folder.join("package.json")).find(|file| file.is_file());
    let package = file.and_then(|file| std::fs::read_to_string(file).ok());
    let package: Value = package.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
    package["scripts"].as_object().map(|scripts| scripts.keys().cloned().collect()).unwrap_or_default()
}

fn branches(folder: &Path) -> Vec<String> {
    let Some(git) = folder.ancestors().find_map(git_folder) else { return Vec::new() };
    let mut names = Vec::new();
    collect(&git.join("refs/heads"), "", &mut names);
    let mut remote = Vec::new();
    collect(&git.join("refs/remotes"), "", &mut remote);
    for line in std::fs::read_to_string(git.join("packed-refs")).unwrap_or_default().lines() {
        let Some((_, name)) = line.split_once(' ') else { continue };
        names.extend(name.strip_prefix("refs/heads/").map(str::to_string));
        remote.extend(name.strip_prefix("refs/remotes/").map(str::to_string));
    }
    let remote = remote.iter().filter_map(|name| Some(name.split_once('/')?.1.to_string()));
    let own: BTreeSet<String> = names.into_iter().collect();
    let remote: BTreeSet<String> = remote.filter(|name| name != "HEAD" && !own.contains(name)).collect();
    own.into_iter().chain(remote).collect()
}

fn git_folder(folder: &Path) -> Option<PathBuf> {
    let git = folder.join(".git");
    if git.is_dir() {
        return Some(git);
    }
    let link = std::fs::read_to_string(git).ok()?;
    let own = folder.join(link.strip_prefix("gitdir:")?.trim());
    let shared = std::fs::read_to_string(own.join("commondir")).map(|shared| own.join(shared.trim()));
    Some(shared.unwrap_or(own))
}

fn collect(folder: &Path, start: &str, names: &mut Vec<String>) {
    for file in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = format!("{start}{}", file.file_name().to_string_lossy());
        match file.path().is_dir() {
            true => collect(&file.path(), &format!("{name}/"), names),
            false if name.ends_with(".lock") => {}
            false => names.push(name),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{complete, with_known};
    use crate::storage::Completions;

    fn project() -> PathBuf {
        let folder = std::env::temp_dir().join(format!("wincast-completion-{:?}", std::thread::current().id()));
        for inner in ["src/ui", "Shop Files", ".git/refs/heads/feat", ".git/refs/remotes/origin"] {
            std::fs::create_dir_all(folder.join(inner)).unwrap();
        }
        let write = |file: &str, text: &str| std::fs::write(folder.join(file), text).unwrap();
        write(".git/refs/heads/feat/login", "");
        write(".git/refs/remotes/origin/HEAD", "");
        write(
            ".git/packed-refs",
            "# pack-refs\n1 refs/heads/main\n2 refs/remotes/origin/main\n3 refs/remotes/origin/fix\n",
        );
        write("package.json", "{\"scripts\": {\"dev\": \"vite\", \"build\": \"tsc\"}}");
        folder
    }

    #[test]
    fn completes_from_lists_and_the_folder() {
        let folder = project();
        let own = Completions::from([("deploy".to_string(), vec!["staging".to_string(), "production".to_string()])]);
        let lists = with_known(own);
        let find = |text: &str, place: &Path| complete(text, place, Path::new("/none"), &lists);
        assert_eq!(find("git ch", &folder), ["git checkout", "git cherry-pick"]);
        assert_eq!(find("deploy ", &folder), ["deploy staging", "deploy production"]);
        assert_eq!(find("cargo check && deploy s", &folder), ["cargo check && deploy staging"]);
        assert_eq!(find("docker compose up -", &folder), ["docker compose up -d", "docker compose up --build"]);
        assert_eq!(find("npm run ", &folder.join("src")), ["npm run dev", "npm run build"]);
        assert_eq!(find("npm run dev", &folder), Vec::<String>::new());
        assert_eq!(
            find("git checkout ", &folder),
            ["feat/login", "main", "fix"].map(|name| format!("git checkout {name}"))
        );
        assert_eq!(find("dep", &folder), ["deploy"]);
        assert_eq!(find("", &folder), Vec::<String>::new());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn completes_folders() {
        let folder = project();
        let end = std::path::MAIN_SEPARATOR;
        let find = |text: &str| complete(text, &folder, &folder, &[]);
        assert_eq!(find("cd s"), [format!("cd Shop Files{end}"), format!("cd src{end}")]);
        assert_eq!(find("cd src/"), ["cd src/ui/"]);
        assert_eq!(find("cd ~/sr"), ["cd ~/src/"]);
        assert_eq!(find("cd .g"), [format!("cd .git{end}")]);
        assert_eq!(find("cd nope/"), Vec::<String>::new());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
