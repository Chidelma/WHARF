use std::time::Instant;

#[derive(Debug, Clone, Copy)]
pub struct SpaceUse {
    pub used: u64,
    pub held: u64,
    pub counted_at: Option<Instant>,
}
