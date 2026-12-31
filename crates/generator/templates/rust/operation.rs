#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    pub method: &'static str,
    /// It starts at the base URL of the service.
    pub path: &'static str,
}
