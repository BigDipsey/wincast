use std::error::Error;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use sha2::{Digest, Sha256};

const NEWEST: &str = "https://api.github.com/repos/BigDipsey/wincast/releases/latest";
const DOWNLOADS: &str = "https://github.com/BigDipsey/wincast/releases/download/";
const LONGEST_LOOK: Duration = Duration::from_secs(30);
const LONGEST_DOWNLOAD: Duration = Duration::from_secs(20 * 60);

#[derive(Clone, PartialEq, Debug)]
pub struct Release {
    pub version: String,
    pub download: Option<Download>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Download {
    file: &'static str,
    address: String,
    checksum: String,
}

pub fn newer_release(current: &str, file: Option<&'static str>) -> Result<Option<Release>, String> {
    let load = || -> Result<Value, ureq::Error> {
        let request = ureq::get(NEWEST).header("Accept", "application/vnd.github+json");
        request.config().timeout_global(Some(LONGEST_LOOK)).build().call()?.body_mut().read_json()
    };
    let answer = load().map_err(|error| format!("Could not look for a new version: {error}"))?;
    Ok(read(&answer, current, file))
}

fn read(answer: &Value, current: &str, file: Option<&'static str>) -> Option<Release> {
    let version = answer["tag_name"].as_str()?.trim_start_matches('v').to_string();
    if numbers(&version)? <= numbers(current)? {
        return None;
    }
    let Some(file) = file else { return Some(Release { version, download: None }) };
    let asset = answer["assets"].as_array()?.iter().find(|asset| asset["name"] == file)?;
    let address = asset["browser_download_url"].as_str().filter(|address| address.starts_with(DOWNLOADS))?;
    let checksum = asset["digest"].as_str()?.strip_prefix("sha256:")?;
    let download = Download { file, address: address.to_string(), checksum: checksum.to_lowercase() };
    Some(Release { version, download: Some(download) })
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let parts: Option<Vec<u32>> = version.split('.').map(|part| part.parse().ok()).collect();
    parts?.try_into().ok()
}

impl Download {
    pub fn save(&self, folder: &Path) -> Result<PathBuf, String> {
        let _ = std::fs::remove_dir_all(folder);
        let path = folder.join(self.file);
        let checksum = self.load(&path).map_err(|error| format!("Could not download the update: {error}"))?;
        if checksum == self.checksum {
            return Ok(path);
        }
        let _ = std::fs::remove_file(&path);
        Err("The download was damaged, so nothing was installed".to_string())
    }

    fn load(&self, path: &Path) -> Result<String, Box<dyn Error>> {
        path.parent().map_or(Ok(()), std::fs::create_dir_all)?;
        let request = ureq::get(&self.address).config().timeout_global(Some(LONGEST_DOWNLOAD)).build();
        let answer = request.call()?;
        copy(answer.into_body().into_reader(), &mut File::create(path)?)
    }
}

fn copy(mut from: impl Read, to: &mut impl Write) -> Result<String, Box<dyn Error>> {
    let (mut hash, mut part) = (Sha256::new(), vec![0; 64 * 1024]);
    loop {
        let size = from.read(&mut part)?;
        if size == 0 {
            to.flush()?;
            return Ok(hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect());
        }
        hash.update(&part[..size]);
        to.write_all(&part[..size])?;
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{copy, read};

    const FILE: &str = "setup.exe";

    fn answer(version: &str, address: &str, digest: Value) -> Value {
        json!({ "tag_name": version, "assets": [{ "name": FILE, "browser_download_url": address, "digest": digest }] })
    }

    #[test]
    fn finds_only_newer_versions() {
        let address = "https://github.com/BigDipsey/wincast/releases/download/v0.10.0/setup.exe";
        let newest = answer("v0.10.0", address, json!("sha256:AB"));
        let found = |current| read(&newest, current, Some(FILE)).map(|release| release.version);
        assert_eq!(found("0.9.2"), Some("0.10.0".to_string()));
        assert_eq!((found("0.10.0"), found("1.0.0")), (None, None));
        assert_eq!(read(&newest, "0.9.2", None).unwrap().download, None);
        assert_eq!(read(&newest, "0.9.2", Some("other.deb")), None);
        assert_eq!(read(&json!({ "message": "Not Found" }), "0.9.2", None), None);
    }

    #[test]
    fn refuses_other_places_and_files_without_a_checksum() {
        let good = "https://github.com/BigDipsey/wincast/releases/download/v9.0.0/setup.exe";
        assert_eq!(read(&answer("v9.0.0", good, Value::Null), "0.1.0", Some(FILE)), None);
        let bad = answer("v9.0.0", "https://example.com/setup.exe", json!("sha256:ab"));
        assert_eq!(read(&bad, "0.1.0", Some(FILE)), None);
    }

    #[test]
    fn calculates_the_checksum_while_saving() {
        let mut file = Vec::new();
        let checksum = copy(&b"hallo"[..], &mut file).unwrap();
        assert_eq!(file, b"hallo");
        assert_eq!(checksum, "d3751d33f9cd5049c4af2b462735457e4d3baf130bcbb87f389e349fbaeb20b9");
    }
}
