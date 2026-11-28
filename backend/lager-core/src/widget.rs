use embedded_graphics::geometry::Point;

pub enum Widget<'a> {
    Title(&'static str),
    List {
        pos: Point,
        items: &'a [&'static str],
        selected: usize,
    },
}
