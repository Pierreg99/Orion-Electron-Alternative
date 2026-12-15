//! Platform-neutral configuration only, not a native window.
#[derive(Debug, PartialEq, Eq)]
pub enum WindowError { Title, Dimensions }
pub struct WindowSpec { pub title: String, pub width: u32, pub height: u32 }
impl WindowSpec {
    pub fn validate(&self) -> Result<(), WindowError> {
        if self.title.trim().is_empty() || self.title.len() > 256 || self.title.chars().any(char::is_control) { return Err(WindowError::Title); }
        if !(64..=8192).contains(&self.width) || !(64..=8192).contains(&self.height) { return Err(WindowError::Dimensions); }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn valid() { assert_eq!(WindowSpec {title: "Orion".into(), width: 800, height: 600}.validate(), Ok(())); }
    #[test] fn invalid() {
        assert_eq!(WindowSpec {title: "\n".into(), width: 800, height: 600}.validate(), Err(WindowError::Title));
        assert_eq!(WindowSpec {title: "Orion".into(), width: 0, height: 600}.validate(), Err(WindowError::Dimensions));
    }
}
