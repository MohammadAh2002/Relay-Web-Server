#[derive(Debug, PartialEq)]
pub enum HttpStatus {
    Ok,
    Created,
    BadRequest,
    NotFound,
    InternalServerError,
    PartialContent,
    RangeNotSatisfiable,
    NotModified,
    Default,
}

impl HttpStatus {
    pub fn code(&self) -> u16 {
        match self {
            Self::Ok => 200,
            Self::Created => 201,
            Self::BadRequest => 400,
            Self::NotFound => 404,
            Self::InternalServerError => 500,
            Self::PartialContent => 206,
            Self::RangeNotSatisfiable => 416,
            Self::NotModified => 304,
            Self::Default => 0,
        }
    }

    pub fn text(&self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Created => "Created",
            Self::BadRequest => "Bad Request",
            Self::NotFound => "Not Found",
            Self::InternalServerError => "Internal Server Error",
            Self::PartialContent => "Partial Content",
            Self::RangeNotSatisfiable => "Range Not Satisfiable",
            Self::NotModified => "Not Modified",
            Self::Default => "Default",
        }
    }
}
