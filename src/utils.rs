use std::{
    fs,
    io::{Seek, Write},
};
use tempfile::TempDir;

pub fn is_url(path: &str) -> bool {
    let string = path.to_lowercase();
    let string = string.trim();
    string.starts_with("http://") || string.starts_with("https://")
}

pub fn download_file(url: &str) -> Option<(TempDir, fs::File)> {
    let tmp_dir = tempfile::Builder::new()
        .tempdir()
        .expect("Should have created a tmp dir");
    let response = reqwest::blocking::get(url).expect("Should return a proper response");
    let fname = response
        .url()
        .path_segments()
        .and_then(|mut segments| segments.next_back())
        .and_then(|name| if name.is_empty() { None } else { Some(name) })
        .unwrap_or("tmp.bin");
    let fpath = tmp_dir.path().join(fname);
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(fpath)
        .unwrap();

    let content = response.bytes().expect("Should have downloaded the file");
    file.write_all(&content)
        .expect("Should have written content to the file");
    println!("{tmp_dir:?}");
    file.rewind().expect("Should have rewinded stream");
    Some((tmp_dir, file))
}

#[derive(Debug)]
pub enum IteratorError {
    OutOfBounds,
}

/// Returns the next `n` items from the iterator as a `Vec`.
///
/// # Errors
///
/// Returns [`IteratorError::OutOfBounds`] if the iterator does not have `n` items remaining.
pub fn next_chuck<T>(
    iter: &mut impl Iterator<Item = T>,
    n: usize,
) -> Result<impl Iterator<Item = T>, IteratorError> {
    let mut output = vec![];
    for _ in 0..n {
        let Some(item) = iter.next() else {
            return Err(IteratorError::OutOfBounds);
        };
        output.push(item);
    }

    Ok(output.into_iter())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next_chunk() {
        let mut iter = "hello world".chars().into_iter();
        let result = next_chuck(&mut iter, 5);
        assert!(result.is_ok());
        let mut iter = result.unwrap();
        assert_eq!(iter.next(), Some('h'));
        assert_eq!(iter.next(), Some('e'));
        assert_eq!(iter.next(), Some('l'));
        assert_eq!(iter.next(), Some('l'));
        assert_eq!(iter.next(), Some('o'));
        assert!(iter.next().is_none());
    }
}
