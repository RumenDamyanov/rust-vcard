/// Errors returned while building or rendering a vCard.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// A required text field was empty.
    #[error("{0} is required")]
    Required(&'static str),

    /// The value is not an absolute `http` or `https` URL.
    #[error("{context} is not an absolute http(s) URL: {value}")]
    InvalidUrl {
        /// Which field failed.
        context: &'static str,
        /// The rejected value.
        value: String,
    },

    /// An email address is missing `@` or contains spaces.
    #[error("email address is invalid: {0}")]
    InvalidEmail(String),

    /// A custom property name does not start with `X-`.
    #[error("custom property name must start with X-: {0}")]
    InvalidProperty(String),

    /// A photo payload is not a URL or base64 JPEG data.
    #[error("photo data is invalid")]
    InvalidPhoto,
}
