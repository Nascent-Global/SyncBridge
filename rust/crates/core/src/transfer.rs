use std::path::PathBuf;
use std::time::SystemTime;

/// One file, or one folder with everything in it, moving between this computer and the phone.
#[derive(Clone, Debug, PartialEq)]
pub struct Transfer {
    pub id: u64,
    pub name: String,
    /// In bytes. For a folder, all its files together.
    pub size: u64,
    /// How many files, when it's a folder.
    pub files: Option<u32>,
    pub direction: Direction,
    pub status: Status,
    /// Where it is on this computer. `None` until a received file is saved.
    pub path: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    ToPhone,
    FromPhone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// Other files go first.
    Waiting,
    /// Someone has to say yes: on the phone when sending, and here when receiving.
    Asking,
    Active {
        bytes_done: u64,
        /// `None` until there's enough to go on.
        seconds_left: Option<u64>,
    },
    Finished {
        at: SystemTime,
    },
    Failed {
        reason: String,
    },
}

impl Transfer {
    pub fn is_finished(&self) -> bool {
        matches!(self.status, Status::Finished { .. })
    }

    /// Nothing more will happen to it by itself.
    pub fn is_over(&self) -> bool {
        matches!(self.status, Status::Finished { .. } | Status::Failed { .. })
    }

    /// From 0 to 1.
    pub fn progress(&self) -> f32 {
        match self.status {
            Status::Waiting | Status::Asking | Status::Failed { .. } => 0.,
            Status::Active { bytes_done, .. } if self.size > 0 => {
                (bytes_done as f32 / self.size as f32).min(1.)
            }
            Status::Active { .. } | Status::Finished { .. } => 1.,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transfer(size: u64, status: Status) -> Transfer {
        Transfer {
            id: 0,
            name: "a.txt".into(),
            size,
            files: None,
            direction: Direction::ToPhone,
            status,
            path: None,
        }
    }

    #[test]
    fn progress_stays_between_zero_and_one() {
        let active = |bytes_done| Status::Active {
            bytes_done,
            seconds_left: None,
        };
        assert_eq!(transfer(200, Status::Waiting).progress(), 0.);
        assert_eq!(transfer(200, active(50)).progress(), 0.25);
        assert_eq!(transfer(200, active(900)).progress(), 1.);
        assert_eq!(transfer(0, active(0)).progress(), 1.);
    }
}
