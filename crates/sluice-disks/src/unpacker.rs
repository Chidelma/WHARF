use std::io::{self, Read};

use bzip2::read::BzDecoder;
use flate2::read::{DeflateDecoder, ZlibDecoder};
use lzma_rust2::XzReader;
use ruzstd::decoding::StreamingDecoder;

use crate::Packing;

pub struct Unpacker;

impl Unpacker {
    pub fn unpack(packing: Packing, packed: &[u8], length: u64) -> io::Result<Vec<u8>> {
        match packing {
            Packing::Deflate => Self::read(DeflateDecoder::new(packed), length),
            Packing::Zlib => Self::read(ZlibDecoder::new(packed), length),
            Packing::Bzip2 => Self::read(BzDecoder::new(packed), length),
            Packing::Xz => Self::read(XzReader::new(packed, false), length),
            Packing::Zstd => Self::zstd(packed, length),
            Packing::Lzfse => Self::lzfse(packed, length),
        }
    }

    fn read(reader: impl Read, length: u64) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        reader.take(length).read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn zstd(packed: &[u8], length: u64) -> io::Result<Vec<u8>> {
        let reader = StreamingDecoder::new(packed).map_err(io::Error::other)?;
        Self::read(reader, length)
    }

    fn lzfse(packed: &[u8], length: u64) -> io::Result<Vec<u8>> {
        let mut decoder = lzfse_rust::LzfseRingDecoder::default();
        Self::read(decoder.reader(packed), length)
    }
}
