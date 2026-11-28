use lager::core::Storage;

pub struct SdioStorage;

impl Storage for SdioStorage {
    fn read(&mut self, _key: &str, _buf: &mut [u8]) -> usize {
        0
    }

    fn write(&mut self, _key: &str, _data: &[u8]) {}

    fn delete(&mut self, _key: &str) {}
}
