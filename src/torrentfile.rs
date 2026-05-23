use crate::bencode::{self, Element};
use crate::utils::next_chuck;
use std::fs;
use std::io::{BufReader, Read};

#[derive(Debug)]
pub struct Metainfo {
    pub announce: String,
    pub info: Info,
    pub info_hash: String,
}

#[derive(Debug)]
pub struct Info {
    pub name: String,      // Sugested filename / or directory in the case of multi file
    pub piece_length: u64, // Size of the pieces during the transfer
    pub pieces: Vec<[u8; 20]>, // List of hash (len 20) corresponding to the hash of each pieces
    pub file: KeyFile,
    pub length: u64,
}

impl Info {
    pub fn new(dict: &Element) -> Info {
        let Element::Dict(_) = dict else {
            panic!("Trying to build an Info object without a dictionnary")
        };
        // UTF-8 Encoded string
        let Element::String(name) = dict.get_element("name").expect("Should have a name key")
        else {
            panic!("Key name should be a string Element")
        };
        let name = String::from_utf8(name.clone()).unwrap();

        // Number of bytes each piece is split into
        let Element::Int(piece_length) = dict
            .get_element("piece length")
            .expect("should have a piece length key")
        else {
            panic!("Wrong value type for piece length in info dict");
        };

        // String, length multiple of 20, to be subdivided into strings of length 20
        // Each of those is the sha1 of the piece at a corresponding index
        let Element::String(pieces) = dict
            .get_element("pieces")
            .expect("should have a piece length key")
        else {
            panic!("Wrong value type for pieces in info dict");
        };
        if (pieces.len() % 20) != 0 {
            panic!("Pieces hash length is not a multiple of 20");
        }
        let mut iter = pieces.iter();
        let mut pieces_vec = vec![];
        while let Ok(sub) = next_chuck(&mut iter, 20) {
            let arr: [u8; 20] = sub.copied().collect::<Vec<u8>>().try_into().unwrap();
            pieces_vec.push(arr);
        }

        let Ok((file, length)) = KeyFile::new(dict) else {
            panic!("Issue parsing the KeyFile Key");
        };

        Info {
            name,
            piece_length: *piece_length as u64,
            pieces: pieces_vec,
            file,
            length,
        }
    }
}

#[derive(Debug)]
pub enum KeyFile {
    Length(u64),      // Single file case
    Files(Vec<File>), // Multifile case
}

impl KeyFile {
    pub fn new(dict: &Element) -> Result<(KeyFile, u64), ParsingError> {
        let Element::Dict(_) = dict else {
            panic!("Trying to build a Keyfile object without a dictionnary")
        };

        let result = dict.try_get("files");
        if result.is_none() {
            let Element::Int(length) = dict
                .try_get("length")
                .expect("The info dict should have one of the folowing keys : files || length ")
            else {
                panic!("Wrong value type for length in info dict");
            };
            return Ok((KeyFile::Length(*length as u64), *length as u64));
        }

        // Files value is a list of dictionnaries with following keys:
        //  - length
        //  - path : lists of utf-8 encoded strings corresponding to subdirectory names
        let Element::List(files) = result.unwrap() else {
            panic!("Wrong value type for files in info dict");
        };
        let mut files_vec = vec![];
        let mut total_length = 0;

        while let Some(f) = files.iter().next() {
            let Element::Dict(_) = f else {
                eprint!("File should be a Dict Bencoded");
                continue;
            };
            let Element::Int(length) = f.get_element("length").expect("should have a length key")
            else {
                return Err(ParsingError::UnexpectedValueType);
            };
            let Element::List(path) = f.get_element("path").expect("should have a path key") else {
                return Err(ParsingError::UnexpectedValueType);
            };
            // TODO : Maybe be nice to build the path there, or let the caller build it depending on use case?
            let path = path
                .iter()
                .map(|el| {
                    if let Element::String(el) = el {
                        el
                    } else {
                        panic!()
                    }
                })
                .map(|s| String::from_utf8(s.clone()).unwrap())
                .collect();
            files_vec.push(File {
                length: *length as u32,
                path,
            });
            total_length += *length as u64;
        }
        return Ok((KeyFile::Files(files_vec), total_length));
    }
}

#[derive(Debug)]
pub struct File {
    length: u32,       // Length of the file
    path: Vec<String>, // Subdirectory names, the last is the file name, 0 Length list is and error case
}

#[derive(Debug)]
pub enum ParsingError {
    NotADict,
    NotAString,
    UnexpectedValueType,
    MissingKey,
}

impl Metainfo {
    pub fn parse_torrent_file(file: &fs::File) -> Result<Metainfo, ParsingError> {
        let mut reader = BufReader::new(file);
        let mut buffer = vec![];
        reader.read_to_end(&mut buffer).unwrap();
        let mut iter = buffer.iter().copied();
        let Some(parsed) = bencode::decode(&mut iter) else {
            return Err(ParsingError::NotADict);
        };

        let Element::Dict(_) = parsed else {
            return Err(ParsingError::NotADict);
        };

        let announce = parsed
            .get_element("announce")
            .expect("Should have an announce key");
        let Element::String(announce) = announce else {
            return Err(ParsingError::NotAString);
        };

        let info = parsed.get_element("info").expect("Should have an info key");

        let info_hash = bencode::hash(info)
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        let info = Info::new(info);

        Ok(Metainfo {
            announce: String::from_utf8(announce.to_vec()).unwrap(),
            info,
            info_hash,
        })
    }
}
