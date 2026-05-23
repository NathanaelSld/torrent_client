use std::{env::args, fs};

use crate::{bencode::encode, torrent_client::Peer};
use reqwest::Url;
use reqwest::blocking::Client;
use urlencoding;

pub mod bencode;
pub mod torrent_client;
pub mod torrentfile;
pub mod utils;

fn main() {
    let args: Vec<String> = args().collect();
    if args.len() != 2 {
        eprintln!("Wrong number of arguments");
        return;
    }
    let path = &args[1];

    let (file, _tmp_dir) = if utils::is_url(path) {
        let (tmp_dir, file) =
            utils::download_file(path).expect("Should have downloaded the file and returned it");
        (file, Some(tmp_dir))
    } else {
        let file = fs::File::open(path).expect("Should have opened the file");
        (file, None)
    };

    let meta = torrentfile::Metainfo::parse_torrent_file(&file).unwrap();
    println!("{:?}", meta.info_hash);

    // build the request

    let client_port = "6881";
    let peer_id = generate_peer_id();
    let url = Url::parse_with_params(
        &meta.announce,
        &[
            (
                "info_hash",
                urlencoding::encode(&meta.info_hash).into_owned(),
            ),
            ("peer_id", peer_id),
            ("port", client_port.into()),
            ("uploaded", "0".into()),
            ("downloaded", "0".into()),
            ("left", meta.info.length.to_string()),
            ("compact", "1".into()),
        ],
    )
    .unwrap();

    println!("{}", url.as_str());
    let response = match Client::new().get(url).send() {
        Ok(res) => res,
        Err(e) => {
            eprintln!("Failed to send request: {}", e);
            return;
        }
    };
    println!("{:?}", response.text());
}

use rand::{Rng, RngExt};

fn generate_peer_id() -> String {
    let client_id = "CSS92"; // Example: "ES" for your client
    let version = "69"; // Example version
    let random_bytes: String = (0..11)
        .map(|_| rand::rng().random_range(b'0'..=b'9') as char)
        .collect();
    format!("-{}{}-{}", client_id, version, random_bytes)
}
