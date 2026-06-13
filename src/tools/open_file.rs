use std::fs::{File, OpenOptions};

pub(crate) enum OpenFileOperation {
    Read,
    Write,
}

pub fn open_file(path: String, operation: OpenFileOperation) -> Result<File, String> {
    let mut open_options = OpenOptions::new();

    if let OpenFileOperation::Read = operation {
        open_options.read(true);
    }

    if let OpenFileOperation::Write = operation {
        open_options.create(true);
        open_options.write(true);
    }

    open_options.open(path).map_err(|err| err.to_string())
}
