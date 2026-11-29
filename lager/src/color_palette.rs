use embedded_graphics::pixelcolor::PixelColor;

pub struct ColorPalette<C>
where
    C: PixelColor,
{
    pub background: C,
    pub foreground: C,
    pub primary: C,
    pub muted: C,
    pub accent: C,
    pub border: C,
    pub secondary: C,
}
