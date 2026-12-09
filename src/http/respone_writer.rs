use crate::http::models::http_error::HttpError;
use crate::http::models::http_response::HttpResponse;
use crate::http::response_builder::build_respone;
use anyhow::{Context, Result};
use std::{io::Write, net::TcpStream};

pub fn write_respone(mut stream: &TcpStream, response: HttpResponse) -> Result<()> {
    let response: Result<Vec<u8>, HttpError> = build_respone(response);

    match response {
        Ok(result) => {
            stream
                .write_all(&result)
                .context("Failed to write HTTP response to TCP stream")?;
        }
        Err(error) => {
            return Err(anyhow::anyhow!("{}", error));
        }
    }

    Ok(())
}
