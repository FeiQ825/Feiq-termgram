//! Explicit Telegram deletion scope, reviewed against a fresh server snapshot.
use crate::model::Message;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scope {
    OnlyMe,
    Everyone,
}

impl Scope {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::OnlyMe => "仅删除我这一侧",
            Self::Everyone => "为所有人删除",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    pub message: Message,
    pub revision: [u8; 32],
    pub scopes: Vec<Scope>,
}
