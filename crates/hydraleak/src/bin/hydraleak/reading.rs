use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::Path;

const LARGEST_PAGE_IN_MEBIBYTES: u64 = 50;
const LARGEST_PAGE: u64 = LARGEST_PAGE_IN_MEBIBYTES * 1024 * 1024;
pub const STANDARD_INPUT: &str = "-";

pub fn read_page(page: &Path) -> Result<Vec<u8>, String> {
    if page.as_os_str() == STANDARD_INPUT {
        return read_up_to_the_limit(io::stdin().lock());
    }
    match fs::metadata(page) {
        Ok(found) if found.is_dir() => Err("é uma pasta; passe os arquivos dela".to_owned()),
        Ok(_) => File::open(page)
            .map_err(|error| describe(&error))
            .and_then(read_up_to_the_limit),
        Err(error)
            if error.kind() != ErrorKind::PermissionDenied
                && page.to_string_lossy().contains('*') =>
        {
            Err(
                "o arquivo não existe; o terminal não trocou o * pelos nomes dos arquivos"
                    .to_owned(),
            )
        }
        Err(error) => Err(describe(&error)),
    }
}

fn read_up_to_the_limit(source: impl Read) -> Result<Vec<u8>, String> {
    let mut page = Vec::new();
    source
        .take(LARGEST_PAGE + 1)
        .read_to_end(&mut page)
        .map_err(|error| describe(&error))?;
    if page.len() as u64 > LARGEST_PAGE {
        return Err(format!(
            "o arquivo passa de {LARGEST_PAGE_IN_MEBIBYTES} MiB"
        ));
    }
    Ok(page)
}

fn describe(error: &io::Error) -> String {
    if error.kind() == ErrorKind::NotFound {
        "o arquivo não existe".to_owned()
    } else if error.kind() == ErrorKind::PermissionDenied {
        "falta permissão para ler o arquivo".to_owned()
    } else {
        format!("o arquivo não pôde ser lido: {error}")
    }
}
