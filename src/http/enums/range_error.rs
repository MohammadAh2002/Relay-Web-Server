#[derive(Debug, PartialEq, Eq)]
pub enum RangeParseError {
    InvalidSyntax,
    UnsupportedUnit,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RangeExtractionError {
    Unsatisfiable,
}
