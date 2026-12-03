use lager_core::Storage;

pub struct SpiStorage;

impl Storage for SpiStorage {
    fn read(&mut self, _key: &str, _buf: &mut [u8]) -> usize {
        0
    }

    fn write(&mut self, _key: &str, _data: &[u8]) {}

    fn delete(&mut self, _key: &str) {}
}
