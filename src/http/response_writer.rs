use crate::http::models::{HttpError, HttpResponse};
use crate::http::response_builder::build_response;
use anyhow::{Context, Result};
use std::{io::Write, net::TcpStream};

pub fn write_response(mut stream: &TcpStream, response: HttpResponse) -> Result<()> {
    // Writes HTTP response to TCP stream; only this function may write responses
    let response: Result<Vec<u8>, HttpError> = build_response(response);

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
