use std::path::{Component, Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub enum Error { InvalidPath, Denied, UnknownMethod }

/// Lexical confinement only. A future host must additionally canonicalize and
/// prevent symlink races before opening assets.
pub fn asset_path(root: &Path, relative: &str) -> Result<PathBuf, Error> {
    if relative.is_empty() || relative.chars().any(|c| matches!(c, '\\' | ':' | '\0' | '%')) {
        return Err(Error::InvalidPath);
    }
    let p = Path::new(relative);
    if p.components().any(|c| !matches!(c, Component::Normal(_))) ||
        relative.split('/').any(|s| s.is_empty() || s == "." || s == "..") {
        return Err(Error::InvalidPath);
    }
    Ok(root.join(p))
}

pub fn dispatch(method: &str, granted: &[&str]) -> Result<&'static str, Error> {
    if method != "app.version" { return Err(Error::UnknownMethod); }
    if !granted.contains(&"app.version") { return Err(Error::Denied); }
    Ok(env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn valid_asset() {
        assert_eq!(asset_path(Path::new("assets"), "ui/index.html").unwrap(), Path::new("assets").join("ui/index.html"));
    }
    #[test] fn traversal() {
        for p in ["../secret", "/etc/passwd", "C:/secret", "a/../b", "a\\b", "%2e%2e/x"] {
            assert_eq!(asset_path(Path::new("assets"), p), Err(Error::InvalidPath));
        }
    }
    #[test] fn capability_required() {
        assert_eq!(dispatch("app.version", &[]), Err(Error::Denied));
        assert_eq!(dispatch("app.version", &["app.version"]), Ok("0.1.0"));
        assert_eq!(dispatch("shell.exec", &["shell.exec"]), Err(Error::UnknownMethod));
    }
}

pub mod wire;
pub mod window;
