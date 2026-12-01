#[derive(Debug)]
pub struct ParsedPath {
    pub raw: String,
    pub segments: Vec<String>,
    pub trailing_slash: bool,
}


impl ParsedPath {
    pub fn new(
        raw: String,
        segments: Vec<String>,
        trailing_slash: bool,
    ) -> Self {
        Self {
            raw: raw,
            segments: segments,
            trailing_slash: trailing_slash,
        }
    }
}