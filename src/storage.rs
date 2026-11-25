use crate::api::Storage;

pub struct StorageMock;

impl Storage for StorageMock {
    fn read(&mut self, _key: &str, _buf: &mut [u8]) -> usize {
        0
    }

    fn write(&mut self, _key: &str, _data: &[u8]) {}

    fn delete(&mut self, _key: &str) {}
}
