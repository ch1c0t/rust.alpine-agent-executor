pub(super) enum Output {
    Bytes(&'static str, Vec<u8>),
    Done,
}
