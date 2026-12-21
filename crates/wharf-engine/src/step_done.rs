use crate::{RecordEffect, StepKind};

pub struct StepDone {
    pub kind: StepKind,
    pub effect: RecordEffect,
}

impl StepDone {
    pub fn new(kind: StepKind, effect: RecordEffect) -> Self {
        Self { kind, effect }
    }
}
