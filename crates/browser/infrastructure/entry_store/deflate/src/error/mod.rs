use base64::DecodeError;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum EntryStoreError<InnerStoreError> {
    InnerStore { error: InnerStoreError },
    Notation { error: DecodeError },
    Compression { error: io::Error },
}

impl<InnerStoreError> Layer for EntryStoreError<InnerStoreError> {
    type Layer = InfrastructureLayer;
}

impl<InnerStoreError> From<io::Error> for EntryStoreError<InnerStoreError> {
    fn from(error: io::Error) -> Self {
        Self::Compression { error }
    }
}

impl<InnerStoreError: fmt::Display> fmt::Display for EntryStoreError<InnerStoreError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InnerStore { error } => write!(formatter, "{error}"),
            Self::Notation { error } => {
                write!(formatter, "the text is not in base64: {error}")
            }
            Self::Compression { error } => {
                write!(
                    formatter,
                    "the bytes are not compressed by deflate: {error}"
                )
            }
        }
    }
}

impl<InnerStoreError: fmt::Debug + fmt::Display> core::error::Error
    for EntryStoreError<InnerStoreError>
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_of_the_compression_reads_as_that_error() {
        let compression_error = io::Error::from(io::ErrorKind::InvalidInput);
        let expectation = format!("the bytes are not compressed by deflate: {compression_error}");
        let error: EntryStoreError<String> = EntryStoreError::from(compression_error);

        let text = error.to_string();

        assert_eq!(text, expectation);
    }
}
