use crate::torrentfile::Metainfo;
use reqwest::Url;
use sha1::{Digest, Sha1};
use std::net;

pub struct TorrentClient {}

impl Default for TorrentClient {
    fn default() -> Self {
        TorrentClient::new()
    }
}

impl TorrentClient {
    pub fn new() -> Self {
        TorrentClient {}
    }

    pub fn fetch_peers(metaInfo: &Metainfo) -> Vec<Peer> {
        //let params = [];

        //        let url = Url::parse_with_params(metaInfo.announce.as_str(), &params);

        let peers: Vec<Peer> = vec![];
        peers
    }

    pub fn compute_digest(data: String) -> [u8; 20] {
        let mut hasher = Sha1::new();
        hasher.update(data.as_bytes());
        let hash = hasher.finalize();
        hash.into()
    }
}

pub struct Peer {
    ip: net::Ipv4Addr,
    port: u16,
}
