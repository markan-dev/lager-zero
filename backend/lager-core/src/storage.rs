pub trait Storage {
    #[must_use]
    fn read(&mut self, key: &str, buf: &mut [u8]) -> usize;

    fn write(&mut self, key: &str, data: &[u8]);

    fn delete(&mut self, key: &str);
}
