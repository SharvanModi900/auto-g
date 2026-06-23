//! Logger module
//! Provides structured logging functionality

use chrono::Local;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Mutex;

/// Log levels
#[derive(Debug, Clone, PartialEq)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
}

/// Logger struct
pub struct Logger {
    log_file: Option<String>,
    console_output: bool,
}

impl Logger {
    /// Create a new logger
    pub fn new() -> Self {
        Self {
            log_file: None,
            console_output: true,
        }
    }

    /// Set log file path
    pub fn set_log_file(&mut self, file_path: String) {
        self.log_file = Some(file_path);
    }

    /// Enable or disable console output
    pub fn set_console_output(&mut self, enable: bool) {
        self.console_output = enable;
    }

    /// Log a message
    pub fn log(&self, level: LogLevel, message: &str) {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
        let level_str = match level {
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warning => "WARN",
            LogLevel::Error => "ERROR",
        };

        let log_entry = format!("[{}] {} - {}", timestamp, level_str, message);

        // Output to console if enabled
        if self.console_output {
            match level {
                LogLevel::Error => eprintln!("{}", log_entry),
                _ => println!("{}", log_entry),
            }
        }

        // Write to file if specified
        if let Some(ref log_file) = self.log_file {
            if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_file) {
                let _ = writeln!(file, "{}", log_entry);
            }
        }
    }

    /// Log debug message
    pub fn debug(&self, message: &str) {
        self.log(LogLevel::Debug, message);
    }

    /// Log info message
    pub fn info(&self, message: &str) {
        self.log(LogLevel::Info, message);
    }

    /// Log warning message
    pub fn warn(&self, message: &str) {
        self.log(LogLevel::Warning, message);
    }

    /// Log error message
    pub fn error(&self, message: &str) {
        self.log(LogLevel::Error, message);
    }
}

// Global logger instance
lazy_static::lazy_static! {
    static ref LOGGER: Mutex<Logger> = Mutex::new(Logger::new());
}

/// Initialize the global logger
pub fn init_logger(log_file: Option<String>, console_output: bool) {
    let mut logger = LOGGER.lock().unwrap();
    if let Some(file) = log_file {
        logger.set_log_file(file);
    }
    logger.set_console_output(console_output);
}

/// Log a message using the global logger
pub fn log(level: LogLevel, message: &str) {
    let logger = LOGGER.lock().unwrap();
    logger.log(level, message);
}

/// Log debug message using the global logger
pub fn debug(message: &str) {
    log(LogLevel::Debug, message);
}

/// Log info message using the global logger
pub fn info(message: &str) {
    log(LogLevel::Info, message);
}

/// Log warning message using the global logger
pub fn warn(message: &str) {
    log(LogLevel::Warning, message);
}

/// Log error message using the global logger
pub fn error(message: &str) {
    log(LogLevel::Error, message);
}
