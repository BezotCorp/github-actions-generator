use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) enum Runner {
    Linux,
    Windows,
    MacOs,
}

impl Runner {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Linux => "ubuntu-latest",
            Self::Windows => "windows-latest",
            Self::MacOs => "macos-latest",
        }
    }

    pub(crate) fn display_name(self) -> &'static str {
        match self {
            Self::Linux => "Linux",
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
        }
    }
}
