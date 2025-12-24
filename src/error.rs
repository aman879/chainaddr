use std::{borrow::Cow, fmt};

pub type AddrResult<'a, T> = Result<T, AddrError<'a>>;

/// All errors occured by ChainAddr
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddrError<'a> {
    /// address is empty or only whitespace
    EmptyInput,

    /// Address format doesnt match with any known chain
    UnknownFormat(Cow<'a, str>),

    /// For Invalid address length
    InvalidLength(Cow<'a, str>),

    /// Address invalid message
    InvalidAddress(Cow<'a, str>),

    /// Invaliad checksum
    InvalidChecksum(Cow<'a, str>),

    /// chain-specific module is not complied
    FeatureNotEnabled {
        required_feature: Cow<'a, str>,
    },
}

impl<'a> fmt::Display for AddrError<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddrError::EmptyInput => write!(f, "input address is empty"),
            AddrError::UnknownFormat(addr) => write!(f, "unknown address format: '{addr}'"),
            AddrError::InvalidLength(chain) => write!(f, "Invalid address length for {chain} chain"),
            AddrError::InvalidAddress(msg) => write!(f, "{msg}"),
            AddrError::InvalidChecksum(msg) => write!(f, "Invalid checksum: {}", msg),
            AddrError::FeatureNotEnabled { required_feature } => {
                write!(f, "feature '{required_feature}' is not enabled")
            }
        }
    }
}

impl<'a> AddrError<'a> {
    pub fn unknown_format<S>(msg: S) -> Self
    where
        S: Into<Cow<'a, str>>,
    {
        AddrError::UnknownFormat(msg.into())
    }

    pub fn invalid_length<S>(msg: S) -> Self
    where
        S: Into<Cow<'a, str>>,
    {
        AddrError::InvalidLength(msg.into())
    }

    pub fn invalid_address<S>(msg: S) -> Self
    where
        S: Into<Cow<'a, str>>,
    {
        AddrError::InvalidAddress(msg.into())
    }

    pub fn invalid_checksum<S>(msg: S) -> Self
    where
        S: Into<Cow<'a, str>>,
    {
        AddrError::InvalidChecksum(msg.into())
    }

    pub fn feature_not_enabled<S>(feature: S) -> Self
    where
        S: Into<Cow<'a, str>>,
    {
        AddrError::FeatureNotEnabled {
            required_feature: feature.into(),
        }
    }
}


impl<'a> std::error::Error for AddrError<'a> {} 