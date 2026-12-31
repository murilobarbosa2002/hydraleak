use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::Path;

use hydraleak::examination::LARGEST_PAGE_IN_MEBIBYTES;
use hydraleak::har::starts_as_a_har;

const LARGEST_PAGE: usize = LARGEST_PAGE_IN_MEBIBYTES * 1024 * 1024;
pub const STANDARD_INPUT: &str = "-";

pub enum UnreadFile {
    Folder,
    NotFound,
    PatternNotExpanded,
    WithoutPermission,
    TooLarge,
    IsAHar,
    Failed(io::Error),
}

impl From<io::Error> for UnreadFile {
    fn from(error: io::Error) -> Self {
        if error.kind() == ErrorKind::NotFound {
            Self::NotFound
        } else if error.kind() == ErrorKind::PermissionDenied {
            Self::WithoutPermission
        } else {
            Self::Failed(error)
        }
    }
}

pub fn read_page(page: &Path) -> Result<Vec<u8>, UnreadFile> {
    let page = read_up_to_the_limit(open(page)?)?;
    if starts_as_a_har(&page) {
        return Err(UnreadFile::IsAHar);
    }
    if page.len() > LARGEST_PAGE {
        return Err(UnreadFile::TooLarge);
    }
    Ok(page)
}

pub fn open(file: &Path) -> Result<Box<dyn Read>, UnreadFile> {
    if file.as_os_str() == STANDARD_INPUT {
        return Ok(Box::new(io::stdin().lock()));
    }
    match fs::metadata(file) {
        Ok(found) if found.is_dir() => Err(UnreadFile::Folder),
        Ok(_) => Ok(Box::new(File::open(file)?)),
        Err(error)
            if error.kind() != ErrorKind::PermissionDenied
                && file.to_string_lossy().contains('*') =>
        {
            Err(UnreadFile::PatternNotExpanded)
        }
        Err(error) => Err(error.into()),
    }
}

fn read_up_to_the_limit(source: impl Read) -> io::Result<Vec<u8>> {
    let mut page = Vec::new();
    source
        .take(LARGEST_PAGE as u64 + 1)
        .read_to_end(&mut page)?;
    Ok(page)
}
