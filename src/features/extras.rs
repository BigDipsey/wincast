use crate::core::Services;
use crate::storage::{Settings, load_version};

const FIRST_WITH_EXTRAS: [u32; 2] = [0, 5];

pub fn keep_for_older_versions(services: &Services) {
    let old = load_version();
    if Settings::is_first_start() || !is_older(old.as_deref()) {
        return;
    }
    let extras = services.setting_list.borrow().extras();
    let mut settings = services.settings.borrow_mut();
    for extra in extras {
        if settings.get(extra.name, "").is_empty() {
            settings.set(extra.name, "On");
        }
    }
}

fn is_older(version: Option<&str>) -> bool {
    let Some(version) = version else { return true };
    let numbers: Vec<u32> = version.split('.').take(2).filter_map(|part| part.parse().ok()).collect();
    numbers.as_slice() < FIRST_WITH_EXTRAS.as_slice()
}

#[cfg(test)]
mod tests {
    use super::is_older;

    #[test]
    fn knows_versions_without_extras() {
        assert!([None, Some("0.2.0"), Some("0.4.0"), Some("")].into_iter().all(is_older));
        assert!(![Some("0.5.0"), Some("0.10.1"), Some("1.0.0")].into_iter().any(is_older));
    }
}
