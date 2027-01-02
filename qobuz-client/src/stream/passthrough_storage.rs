use std::fs::File;
use std::io;

use stream_download::storage::StorageProvider;

pub struct PassthroughStorageProvider {
    pub reader: File,
    pub writer: File,
}

impl StorageProvider for PassthroughStorageProvider {
    type Reader = File;
    type Writer = File;

    fn into_reader_writer(self, _content_length: Option<u64>) -> io::Result<(File, File)> {
        Ok((self.reader, self.writer))
    }
}
