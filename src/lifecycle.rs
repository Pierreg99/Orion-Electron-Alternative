//! Platform-neutral window lifecycle. Native events must be mapped by adapters.
use crate::window::{WindowSpec, WindowError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Created, Visible, Hidden, Closing, Closed }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event { Show, Hide, RequestClose, CancelClose, ConfirmClose }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidTransition;
pub struct Lifecycle { state: State, before_close: State }
impl Lifecycle {
    pub fn new(spec: &WindowSpec) -> Result<Self, WindowError> {
        spec.validate()?;
        Ok(Self { state: State::Created, before_close: State::Created })
    }
    pub fn state(&self) -> State { self.state }
    pub fn apply(&mut self, event: Event) -> Result<State, InvalidTransition> {
        use Event::*;
        use State::*;
        self.state = match (self.state, event) {
            (Created | Hidden, Show) => Visible,
            (Visible, Hide) => Hidden,
            (s @ (Created | Visible | Hidden), RequestClose) => {
                self.before_close = s;
                Closing
            }
            (Closing, CancelClose) => self.before_close,
            (Closing, ConfirmClose) => Closed,
            _ => return Err(InvalidTransition),
        };
        Ok(self.state)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn lifecycle() -> Lifecycle {
        Lifecycle::new(&WindowSpec {title: "Orion".into(), width: 800, height: 600}).unwrap()
    }
    #[test] fn close_and_cancel() {
        let mut w = lifecycle();
        assert_eq!(w.apply(Event::Show), Ok(State::Visible));
        assert_eq!(w.apply(Event::Hide), Ok(State::Hidden));
        assert_eq!(w.apply(Event::RequestClose), Ok(State::Closing));
        assert_eq!(w.apply(Event::CancelClose), Ok(State::Hidden));
        assert_eq!(w.apply(Event::RequestClose), Ok(State::Closing));
        assert_eq!(w.apply(Event::ConfirmClose), Ok(State::Closed));
        assert_eq!(w.apply(Event::Show), Err(InvalidTransition));
    }
    #[test] fn invalid_does_not_mutate() {
        let mut w = lifecycle();
        assert_eq!(w.apply(Event::ConfirmClose), Err(InvalidTransition));
        assert_eq!(w.state(), State::Created);
    }
}
