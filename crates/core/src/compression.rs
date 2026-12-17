//! Stream compressors (decision D-004): gzip, xz, zstd, bzip2, or none.

use std::fmt;
use std::io::{self, BufRead, Read};
use std::str::FromStr;

use crate::stream::FinishWrite;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Compression {
    None,
    Gzip,
    Xz,
    Zstd,
    Bzip2,
}

impl Compression {
    pub const ALL: [Compression; 5] =
        [Compression::Gzip, Compression::Xz, Compression::Zstd, Compression::Bzip2, Compression::None];

    /// Short identifier used by the CLI, the app and the C ABI.
    pub fn name(self) -> &'static str {
        match self {
            Compression::None => "none",
            Compression::Gzip => "gzip",
            Compression::Xz => "xz",
            Compression::Zstd => "zstd",
            Compression::Bzip2 => "bzip2",
        }
    }

    /// File-name extension after `.tar`, if any.
    pub fn extension(self) -> Option<&'static str> {
        match self {
            Compression::None => None,
            Compression::Gzip => Some("gz"),
            Compression::Xz => Some("xz"),
            Compression::Zstd => Some("zst"),
            Compression::Bzip2 => Some("bz2"),
        }
    }

    /// The level used when the caller does not pick one.
    pub fn default_level(self) -> u32 {
        match self {
            Compression::None => 0,
            Compression::Gzip => 6,
            Compression::Xz => 6,
            Compression::Zstd => 3,
            Compression::Bzip2 => 9,
        }
    }

    /// Valid levels, inclusive.
    pub fn level_range(self) -> (u32, u32) {
        match self {
            Compression::None => (0, 0),
            Compression::Gzip => (1, 9),
            Compression::Xz => (0, 9),
            Compression::Zstd => (1, 19),
            Compression::Bzip2 => (1, 9),
        }
    }

    /// Detects the compression of a stream from its first bytes. Anything unrecognised is
    /// treated as uncompressed (plain tar).
    pub fn sniff(header: &[u8]) -> Compression {
        if header.starts_with(&[0x1f, 0x8b]) {
            Compression::Gzip
        } else if header.starts_with(&[0xfd, b'7', b'z', b'X', b'Z', 0x00]) {
            Compression::Xz
        } else if header.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
            Compression::Zstd
        } else if header.starts_with(b"BZh") {
            Compression::Bzip2
        } else {
            Compression::None
        }
    }

    /// Wraps `out` in a compressor. `level` is clamped to [`Compression::level_range`].
    pub fn compressor<'a>(
        self,
        level: Option<u32>,
        out: Box<dyn FinishWrite + 'a>,
    ) -> io::Result<Box<dyn FinishWrite + 'a>> {
        let (lo, hi) = self.level_range();
        let level = level.unwrap_or(self.default_level()).clamp(lo, hi);
        Ok(match self {
            Compression::None => out,
            Compression::Gzip => {
                Box::new(flate2::write::GzEncoder::new(out, flate2::Compression::new(level)))
            }
            Compression::Xz => Box::new(liblzma::write::XzEncoder::new(out, level)),
            Compression::Zstd => Box::new(zstd::stream::write::Encoder::new(out, level as i32)?),
            Compression::Bzip2 => {
                Box::new(bzip2::write::BzEncoder::new(out, bzip2::Compression::new(level)))
            }
        })
    }

    /// Wraps `input` in the matching decompressor.
    pub fn decompressor<'a>(self, input: Box<dyn BufRead + 'a>) -> io::Result<Box<dyn Read + 'a>> {
        Ok(match self {
            Compression::None => input,
            Compression::Gzip => Box::new(flate2::bufread::MultiGzDecoder::new(input)),
            Compression::Xz => Box::new(liblzma::bufread::XzDecoder::new_multi_decoder(input)),
            Compression::Zstd => Box::new(zstd::stream::read::Decoder::with_buffer(input)?),
            Compression::Bzip2 => Box::new(bzip2::bufread::MultiBzDecoder::new(input)),
        })
    }
}

impl fmt::Display for Compression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Compression {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Compression::ALL
            .into_iter()
            .find(|c| c.name() == s || c.extension() == Some(s))
            .ok_or_else(|| format!("unknown compression '{s}' (use gzip, xz, zstd, bzip2 or none)"))
    }
}

// Each compressor finishes its own trailer, then the layer below.
macro_rules! finish_layer {
    ($($ty:ty),*) => {$(
        impl<'a> FinishWrite for $ty {
            fn finish(self: Box<Self>) -> io::Result<()> {
                (*self).finish()?.finish()
            }
        }
    )*};
}

finish_layer!(
    flate2::write::GzEncoder<Box<dyn FinishWrite + 'a>>,
    liblzma::write::XzEncoder<Box<dyn FinishWrite + 'a>>,
    zstd::stream::write::Encoder<'static, Box<dyn FinishWrite + 'a>>,
    bzip2::write::BzEncoder<Box<dyn FinishWrite + 'a>>
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::SharedBuf;
    use std::io::Write;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn roundtrip(c: Compression, data: &[u8]) -> Vec<u8> {
        let buf = Rc::new(RefCell::new(Vec::new()));
        let mut w = c.compressor(None, Box::new(SharedBuf(buf.clone()))).unwrap();
        w.write_all(data).unwrap();
        w.finish().unwrap();
        let compressed = buf.borrow().clone();
        assert_eq!(Compression::sniff(&compressed), c, "sniff {c}");
        let mut out = Vec::new();
        c.decompressor(Box::new(&compressed[..])).unwrap().read_to_end(&mut out).unwrap();
        out
    }

    #[test]
    fn every_codec_roundtrips() {
        let data: Vec<u8> = (0..200_000u32).flat_map(|i| (i % 251).to_le_bytes()).collect();
        for c in Compression::ALL {
            if c == Compression::None {
                continue; // raw data has no magic to sniff
            }
            assert_eq!(roundtrip(c, &data), data, "{c}");
        }
    }

    #[test]
    fn names_parse() {
        for c in Compression::ALL {
            assert_eq!(c.name().parse::<Compression>().unwrap(), c);
        }
        assert_eq!("zst".parse::<Compression>().unwrap(), Compression::Zstd);
        assert!("zip".parse::<Compression>().is_err());
    }

    #[test]
    fn levels_are_clamped() {
        let buf = Rc::new(RefCell::new(Vec::new()));
        let mut w = Compression::Gzip.compressor(Some(99), Box::new(SharedBuf(buf.clone()))).unwrap();
        w.write_all(b"x").unwrap();
        w.finish().unwrap();
        assert_eq!(Compression::sniff(&buf.borrow()), Compression::Gzip);
    }
}
