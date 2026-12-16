//! The syslog priorities a tracing level maps to.

use tracing::Level;

/// The syslog priority journald files a line under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Priority {
    /// `LOG_ERR`, for [`Level::ERROR`].
    Error = 3,
    /// `LOG_WARNING`, for [`Level::WARN`].
    Warning = 4,
    /// `LOG_INFO`, for [`Level::INFO`].
    Info = 6,
    /// `LOG_DEBUG`, for [`Level::DEBUG`] and [`Level::TRACE`].
    Debug = 7,
}

impl Priority {
    /// The priority of a line logged at `level`.
    #[must_use]
    pub fn of(level: Level) -> Self {
        if level == Level::ERROR {
            Priority::Error
        } else if level == Level::WARN {
            Priority::Warning
        } else if level == Level::INFO {
            Priority::Info
        } else {
            Priority::Debug
        }
    }

    /// The number journald reads in the `<N>` prefix.
    #[must_use]
    pub fn number(self) -> u8 {
        self as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_has_the_syslog_number() {
        assert_eq!(Priority::of(Level::ERROR).number(), 3);
        assert_eq!(Priority::of(Level::WARN).number(), 4);
        assert_eq!(Priority::of(Level::INFO).number(), 6);
        assert_eq!(Priority::of(Level::DEBUG).number(), 7);
        assert_eq!(Priority::of(Level::TRACE).number(), 7);
    }
}
