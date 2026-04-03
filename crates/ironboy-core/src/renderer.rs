pub trait FrameSink: Send {
    fn on_frame(&mut self, screen: &[u8]);
}
