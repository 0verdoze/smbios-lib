
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid WinSMBiosData structure")]
    InvalidWinSMBiosData,
    #[error("The table has an invalid size: {0}")]
    InvalidSize(usize),

    #[error("Slice is smaller than the minimum required size")]
    SliceTooSmall,
    #[error("_SM_ anchor not found")]
    SmAnchorNotFound,
    #[error("Expected _SM3_ identifier not found")]
    Sm3AnchorNotFound,
    #[error("Entry Point Structure checksum verification failed")]
    EpsChecksumFailed,
    #[error("The Entry Point Length field specified a value which exceeded the bounds of the Entry Point Structure")]
    EntryPointLengthOutOfBounds,
    #[error("_DMI_ anchor not found")]
    DmiAnchorNotFound,
    #[error("Intermediate entry point structure checksum verification failed")]
    IntermediateChecksumFailed,

    #[error("The entry point has given a length which exceeds the range: {0}")]
    LengthExceedsRange(u64),
    #[error("The entry point has given an out of range start address for the table: {0}")]
    AddressOutOfRange(u64),

    #[cfg(feature = "std")]
    #[error(transparent)]
    IoError(#[from] std::io::Error),
}
