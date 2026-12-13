use clap::Parser;
use thiserror::Error;
use std::str::Utf8Error;
use std::fs;
use squeny::{compress, decompress, CodecError};
use std::process;

#[derive(Parser, Debug)]
#[command(
    version, 
    about = "This is a command line tool for compressing and decompressing a plain text file", 
    long_about = None
)]
pub struct Config {
    #[arg(
        short,
        long,
        help = "Specify decode mode to decompress a previously compressed file",
    )]
    decode: bool,

    #[arg(
        short = 'f',
        long, 
        help = "Enter the path to the file which should be compressed/decompressed",
    )]
    input_file_path: String,

    #[arg(
        short,
        long, 
        help = "Enter the path to the compressed/decompressed output file",
    )]
    output_file_path: String,
}

#[derive(Debug, Error)]
pub enum SquenyError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Utf8(#[from] Utf8Error),
    #[error(transparent)]
    Codec(#[from] CodecError),
}

fn run(config: Config) -> Result<(), SquenyError> {
    if !config.decode {
        // Read the file content to a String.
        let text: String = fs::read_to_string(config.input_file_path)?;

        /*
        The compress function returns a Vec containing the bytes representing the encoded text.
        These bytes are then written to a file at output_file_path.
        */
        let text_as_bytes: &[u8] = text.as_bytes();
        let compressed_data: Vec<u8> = compress(text_as_bytes)?;
        fs::write(&config.output_file_path, compressed_data)?;
    } else {
        let compressed_data: Vec<u8> = fs::read(config.input_file_path)?;
        let decompressed_data: Vec<u8> = decompress(&compressed_data)?;
        let text: &str = str::from_utf8(&decompressed_data[..])?;
        fs::write(&config.output_file_path, text)?;
    }

    Ok(())
}

fn main() {
    let config: Config = Config::parse();

    if let Err(e) = run(config) {
        eprintln!("{e}");
        process::exit(1);
    };
}
