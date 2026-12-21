use crate::FilePart;

pub struct PartPlan;

impl PartPlan {
    pub const MAXIMUM_PARTS: u64 = 10_000;

    pub fn for_file(size: u64, smallest_part: u64) -> Vec<FilePart> {
        let part_size = Self::part_size(size, smallest_part);
        Self::parts(size, part_size)
    }

    fn part_size(size: u64, smallest_part: u64) -> u64 {
        smallest_part.max(size.div_ceil(Self::MAXIMUM_PARTS)).max(1)
    }

    fn parts(size: u64, part_size: u64) -> Vec<FilePart> {
        let mut parts = Vec::new();
        let mut offset = 0;
        while offset < size {
            let length = part_size.min(size - offset);
            let number = i32::try_from(parts.len() + 1).unwrap_or(i32::MAX);
            parts.push(FilePart {
                number,
                offset,
                length,
            });
            offset += length;
        }
        parts
    }
}
