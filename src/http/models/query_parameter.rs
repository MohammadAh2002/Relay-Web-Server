#[derive(Debug)]
pub struct QueryParameter {
    pub key: String,
    pub value: String,
}


impl QueryParameter {
    pub fn new(
        key: String,
        value: String,
    ) -> Self {
        Self {
            key: key,
            value: value,
        }
    }
}