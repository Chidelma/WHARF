use crate::{ChunkCheck, ChunkSignature, ChunkState, S3Error};

pub struct AwsChunkedReader {
    state: ChunkState,
    line: Vec<u8>,
    check: Option<ChunkCheck>,
}

impl AwsChunkedReader {
    const NEW_LINE: u8 = b'\n';
    const RETURN: u8 = b'\r';
    const MOST_LINE_BYTES: usize = 4096;
    const HEX: u32 = 16;

    pub fn new(signature: Option<ChunkSignature>) -> Self {
        Self {
            state: ChunkState::Size,
            line: Vec::new(),
            check: signature.map(ChunkCheck::new),
        }
    }

    pub fn push(&mut self, input: &[u8], out: &mut Vec<u8>) -> Result<(), S3Error> {
        let mut rest = input;
        while !rest.is_empty() {
            rest = self.step(rest, out)?;
        }
        Ok(())
    }

    pub fn finish(&self) -> Result<(), S3Error> {
        match self.state {
            ChunkState::Done => Ok(()),
            _ => Err(S3Error::IncompleteBody),
        }
    }

    fn step<'a>(&mut self, input: &'a [u8], out: &mut Vec<u8>) -> Result<&'a [u8], S3Error> {
        match self.state {
            ChunkState::Size => self.read_line(input, Self::size_read),
            ChunkState::Data(left) => self.copy_data(input, left, out),
            ChunkState::DataEnd => self.read_line(input, Self::data_ended),
            ChunkState::Trailer => self.read_line(input, Self::trailer_read),
            ChunkState::Done => Ok(&[]),
        }
    }

    fn read_line<'a>(
        &mut self,
        input: &'a [u8],
        done: fn(&mut Self, String) -> Result<(), S3Error>,
    ) -> Result<&'a [u8], S3Error> {
        let Some(end) = input.iter().position(|byte| *byte == Self::NEW_LINE) else {
            self.keep(input)?;
            return Ok(&[]);
        };
        self.keep(&input[..end])?;
        let line = std::mem::take(&mut self.line);
        done(self, Self::text_of(line))?;
        Ok(&input[end + 1..])
    }

    fn keep(&mut self, bytes: &[u8]) -> Result<(), S3Error> {
        self.line.extend_from_slice(bytes);
        match self.line.len() > Self::MOST_LINE_BYTES {
            true => Err(S3Error::IncompleteBody),
            false => Ok(()),
        }
    }

    fn text_of(line: Vec<u8>) -> String {
        let text = String::from_utf8_lossy(&line).into_owned();
        text.trim_end_matches(char::from(Self::RETURN)).to_string()
    }

    fn size_read(&mut self, line: String) -> Result<(), S3Error> {
        let hex = line.split(';').next().unwrap_or_default().trim();
        let size = u64::from_str_radix(hex, Self::HEX).map_err(|_| S3Error::IncompleteBody)?;
        self.state = Self::state_for_size(size);
        self.check.iter_mut().for_each(|check| check.start(&line));
        self.check_when(size == 0)
    }

    fn check_when(&mut self, ended: bool) -> Result<(), S3Error> {
        self.check
            .as_mut()
            .filter(|_| ended)
            .map_or(Ok(()), ChunkCheck::finish)
    }

    fn state_for_size(size: u64) -> ChunkState {
        match size {
            0 => ChunkState::Trailer,
            left => ChunkState::Data(left),
        }
    }

    fn copy_data<'a>(
        &mut self,
        input: &'a [u8],
        left: u64,
        out: &mut Vec<u8>,
    ) -> Result<&'a [u8], S3Error> {
        let taken = usize::try_from(left).unwrap_or(usize::MAX).min(input.len());
        out.extend_from_slice(&input[..taken]);
        self.check
            .iter_mut()
            .for_each(|check| check.add(&input[..taken]));
        let remaining = left - taken as u64;
        self.state = Self::state_after_data(remaining);
        self.check_when(remaining == 0)?;
        Ok(&input[taken..])
    }

    fn state_after_data(remaining: u64) -> ChunkState {
        match remaining {
            0 => ChunkState::DataEnd,
            left => ChunkState::Data(left),
        }
    }

    fn data_ended(&mut self, line: String) -> Result<(), S3Error> {
        match line.is_empty() {
            true => {
                self.state = ChunkState::Size;
                Ok(())
            }
            false => Err(S3Error::IncompleteBody),
        }
    }

    fn trailer_read(&mut self, line: String) -> Result<(), S3Error> {
        if line.is_empty() {
            self.state = ChunkState::Done;
        }
        Ok(())
    }
}
