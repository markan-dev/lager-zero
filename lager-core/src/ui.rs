pub trait Ui {
    type Widget<'a>;

    fn render(&mut self, widgets: &[Self::Widget<'_>]);
}
