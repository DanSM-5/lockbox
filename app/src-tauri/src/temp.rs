//! Rules for the Android temporary folder (see `android.rs`), kept platform-neutral so they are
//! tested on every build.

use std::path::{Component, Path, PathBuf};

/// The job folder (`in/<n>`) or waiting file (`out/<name>`) that `path` belongs to, or None if
/// `path` isn't inside `root` in one of those places.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn job_of(root: &Path, path: &Path) -> Option<PathBuf> {
    let rel = path.strip_prefix(root).ok()?;
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    let mut parts = rel.components();
    let (Some(Component::Normal(area)), Some(Component::Normal(item))) = (parts.next(), parts.next()) else {
        return None;
    };
    if area != "in" && area != "out" {
        return None;
    }
    Some(root.join(area).join(item))
}

#[cfg(test)]
mod tests {
    use super::job_of;
    use std::path::Path;

    #[test]
    fn job_folders_are_found_only_inside_the_temp_folder() {
        let root = Path::new("/c/lockbox-tmp");
        assert_eq!(job_of(root, Path::new("/c/lockbox-tmp/in/3/photos/a.jpg")).unwrap(), root.join("in/3"));
        assert_eq!(job_of(root, Path::new("/c/lockbox-tmp/out/x.tar.gz.age")).unwrap(), root.join("out/x.tar.gz.age"));
        assert!(job_of(root, Path::new("/c/lockbox-tmp/in")).is_none());
        assert!(job_of(root, Path::new("/c/lockbox-tmp/other/1")).is_none());
        assert!(job_of(root, Path::new("/c/lockbox-tmp/in/../../etc")).is_none());
        assert!(job_of(root, Path::new("/home/me/file")).is_none());
    }
}
