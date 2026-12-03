pub trait Widget<FB, C> {
    fn render(&self, buf: &mut FB, palette: &C);
}
