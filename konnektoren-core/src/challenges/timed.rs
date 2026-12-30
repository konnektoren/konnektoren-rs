use jiff::{SignedDuration, Timestamp};

pub trait Timed {
    fn start(&mut self);
    fn update_end_time(&mut self);
    fn elapsed_time(&self) -> Option<SignedDuration>;
    fn start_time(&self) -> Option<Timestamp>;
    fn end_time(&self) -> Option<Timestamp>;
}
