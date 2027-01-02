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

/// A type of a contract. Its values can be checked in Rust, without JSON.
///
/// Reading JSON does this by itself. So it is only for a value that goes from one part of a program to
/// another and never becomes JSON.
///
/// A list, an [`Option`], a [`Box`] and a reference are checked when what they hold can be.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no rules of a contract to check",
    note = "the rules belong to objects: a type of a contract that is only a text or a number is a `String` or an `i64` in Rust"
)]
pub trait Checked {
    /// Looks at every rule of the contract.
    ///
    /// # Errors
    ///
    /// A line for each mistake, as when JSON is refused: `/name: TOO_SHORT: needs at least 3 characters`.
    fn check(&self) -> Result<(), String>;
}

impl<T: Checked> Checked for Vec<T> {
    fn check(&self) -> Result<(), String> {
        let mut lines = Vec::new();
        for (place, entry) in self.iter().enumerate() {
            if let Err(found) = entry.check() {
                lines.extend(found.lines().map(|line| format!("/{place}{line}")));
            }
        }
        if lines.is_empty() {
            return Ok(());
        }
        Err(lines.join("\n"))
    }
}

impl<T: Checked> Checked for Option<T> {
    fn check(&self) -> Result<(), String> {
        self.as_ref().map_or(Ok(()), Checked::check)
    }
}

impl<T: Checked + ?Sized> Checked for Box<T> {
    fn check(&self) -> Result<(), String> {
        (**self).check()
    }
}

impl<T: Checked + ?Sized> Checked for &T {
    fn check(&self) -> Result<(), String> {
        (**self).check()
    }
}
