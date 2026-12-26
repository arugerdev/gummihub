use crate::InstallState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameSession {
    Idle,
    /// The platform says the game is running but its process has not been seen.
    Starting,
    Running,
    Unknown,
}

/// Why files of an installation must not be touched right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Blocker {
    #[error("the game is running or starting")]
    GameActive,
    #[error("it is not possible to tell whether the game is running")]
    SessionUnknown,
    #[error("the platform is changing the game's files")]
    FilesChanging,
}

impl Blocker {
    pub fn check(session: GameSession, state: &InstallState) -> Result<(), Self> {
        match session {
            GameSession::Starting | GameSession::Running => return Err(Self::GameActive),
            GameSession::Unknown => return Err(Self::SessionUnknown),
            GameSession::Idle => {}
        }
        match state {
            InstallState::Downloading(_)
            | InstallState::UpdatePending {
                in_progress: true, ..
            } => Err(Self::FilesChanging),
            _ => Ok(()),
        }
    }
}
