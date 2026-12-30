use std::fmt;
use time::{OffsetDateTime, UtcOffset};

pub(crate) trait TimestampProvider {
    fn timestamp(&self) -> String;
}

pub(crate) trait LogWriter {
    fn write_line(&self, line: &str);
}

#[derive(Clone, Copy)]
enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    fn label(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
            Self::Trace => "TRACE",
        }
    }

    fn color(self) -> &'static str {
        match self {
            Self::Error => "\x1b[1;31m",
            Self::Warn => "\x1b[1;33m",
            Self::Info => "\x1b[1;32m",
            Self::Debug => "\x1b[1;34m",
            Self::Trace => "\x1b[1;35m",
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct IstClock;

impl TimestampProvider for IstClock {
    fn timestamp(&self) -> String {
        let ist_offset = UtcOffset::from_hms(5, 30, 0).expect("valid IST offset");
        let now = OffsetDateTime::now_utc().to_offset(ist_offset);
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02} IST",
            now.year(),
            u8::from(now.month()),
            now.day(),
            now.hour(),
            now.minute(),
            now.second()
        )
    }
}

#[cfg(debug_assertions)]
#[derive(Clone, Copy)]
pub(crate) struct StderrLogWriter;

#[cfg(debug_assertions)]
impl LogWriter for StderrLogWriter {
    fn write_line(&self, line: &str) {
        eprintln!("{line}");
    }
}

#[cfg(not(debug_assertions))]
#[derive(Clone, Copy)]
pub(crate) struct NoopLogWriter;

#[cfg(not(debug_assertions))]
impl LogWriter for NoopLogWriter {
    fn write_line(&self, _line: &str) {}
}

#[derive(Clone, Copy)]
pub(crate) struct Logger<C: TimestampProvider, W: LogWriter> {
    timestamps: C,
    writer: W,
}

impl<C: TimestampProvider, W: LogWriter> Logger<C, W> {
    pub(crate) fn new(timestamps: C, writer: W) -> Self {
        Self { timestamps, writer }
    }

    pub(crate) fn error(&self, arguments: fmt::Arguments<'_>) {
        self.log(LogLevel::Error, arguments);
    }

    #[allow(dead_code)]
    pub(crate) fn warn(&self, arguments: fmt::Arguments<'_>) {
        self.log(LogLevel::Warn, arguments);
    }

    pub(crate) fn info(&self, arguments: fmt::Arguments<'_>) {
        self.log(LogLevel::Info, arguments);
    }

    #[allow(dead_code)]
    pub(crate) fn debug(&self, arguments: fmt::Arguments<'_>) {
        self.log(LogLevel::Debug, arguments);
    }

    #[allow(dead_code)]
    pub(crate) fn trace(&self, arguments: fmt::Arguments<'_>) {
        self.log(LogLevel::Trace, arguments);
    }

    fn log(&self, level: LogLevel, arguments: fmt::Arguments<'_>) {
        let timestamp = self.timestamps.timestamp();
        let label = format!("{}{}\x1b[0m", level.color(), level.label());
        let line = format!("[{timestamp}] {label}: {arguments}");
        self.writer.write_line(&line);
    }
}

#[cfg(debug_assertions)]
pub(crate) fn default_logger() -> Logger<IstClock, StderrLogWriter> {
    Logger::new(IstClock, StderrLogWriter)
}

#[cfg(not(debug_assertions))]
pub(crate) fn default_logger() -> Logger<IstClock, NoopLogWriter> {
    Logger::new(IstClock, NoopLogWriter)
}
