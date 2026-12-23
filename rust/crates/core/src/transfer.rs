use std::time::SystemTime;

/// One file, or a group of files, moving between this computer and the phone.
#[derive(Clone, Debug, PartialEq)]
pub struct Transfer {
    pub id: u64,
    pub name: String,
    /// In bytes.
    pub size: u64,
    pub direction: Direction,
    pub status: Status,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    ToPhone,
    FromPhone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Waiting,
    Active { bytes_done: u64, seconds_left: u64 },
    Finished { at: SystemTime },
}

impl Transfer {
    pub fn is_finished(&self) -> bool {
        matches!(self.status, Status::Finished { .. })
    }

    /// From 0 to 1.
    pub fn progress(&self) -> f32 {
        match self.status {
            Status::Waiting => 0.,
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
            direction: Direction::ToPhone,
            status,
        }
    }

    #[test]
    fn progress_stays_between_zero_and_one() {
        let active = |bytes_done| Status::Active {
            bytes_done,
            seconds_left: 1,
        };
        assert_eq!(transfer(200, Status::Waiting).progress(), 0.);
        assert_eq!(transfer(200, active(50)).progress(), 0.25);
        assert_eq!(transfer(200, active(900)).progress(), 1.);
        assert_eq!(transfer(0, active(0)).progress(), 1.);
    }
}
