#![doc = include_str!("../README.md")]

/// A code that says what went wrong, and the HTTP status that it is sent with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ErrorCode {
    pub code: &'static str,
    /// The HTTP status of the answer.
    pub status: u16,
}

/// One call of an HTTP API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Operation {
    pub method: &'static str,
    /// It starts at the base URL of the service.
    pub path: &'static str,
}
