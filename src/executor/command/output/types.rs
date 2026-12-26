pub(crate) enum Output {
    Bytes(&'static str, Vec<u8>),
    Done,
}
