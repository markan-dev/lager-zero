pub trait Display {
    type FrameBuffer;

    #[must_use]
    fn buf(&mut self) -> &mut Self::FrameBuffer;

    fn flush(&mut self);
}
