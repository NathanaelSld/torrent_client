use sha1::{Digest, Sha1};
use std::{collections::HashMap, f64::consts::E, vec};
#[derive(Debug, PartialEq)]
pub enum Element {
    String(Vec<u8>),
    Int(i64),
    List(Vec<Element>),
    Dict(Vec<(Element, Element)>),
}

pub fn decode(bytes: &mut impl Iterator<Item = u8>) -> Option<Element> {
    let mut current = None;
    if let Some(c) = bytes.next() {
        match c {
            b'0'..=b'9' => current = decode_string(bytes, c),
            b'i' => current = decode_int(bytes),
            b'l' => current = decode_list(bytes),
            b'd' => current = decode_dict(bytes),
            _ => current = None,
        }
    }
    current
}

fn decode_string(bytes: &mut impl Iterator<Item = u8>, first: u8) -> Option<Element> {
    let mut size = vec![];
    size.push(first);

    for b in bytes.by_ref() {
        match b {
            b'0'..=b'9' => size.push(b),
            b':' => {
                break;
            }
            _ => panic!("String length not well formed"),
        }
    }
    let size: usize = String::from_utf8(size).unwrap().parse().unwrap();
    let mut string = vec![];
    for _ in 0..size {
        string.push(bytes.next().expect("String should be of right len"));
    }

    Some(Element::String(string))
}

fn decode_int(bytes: &mut impl Iterator<Item = u8>) -> Option<Element> {
    let mut size = vec![];
    for c in bytes {
        match c {
            b'e' => {
                break;
            }

            b'0'..=b'9' | b'-' => size.push(c),
            _ => panic!("Integer not well formed"),
        }
    }
    Some(Element::Int(
        String::from_utf8(size).unwrap().parse().unwrap(),
    ))
}

fn decode_list(chars: &mut impl Iterator<Item = u8>) -> Option<Element> {
    let mut list: Vec<Element> = vec![];
    while let Some(element) = decode(chars) {
        list.push(element);
    }

    Some(Element::List(list))
}

fn decode_dict(chars: &mut impl Iterator<Item = u8>) -> Option<Element> {
    let mut dict = vec![];

    while let Some(Element::String(key)) = decode(chars) {
        if let Some(value) = decode(chars) {
            let key = Element::String(key);
            dict.push((key, value));
        } else {
            panic!("Dict malformed");
        }
    }

    Some(Element::Dict(dict))
}

#[cfg(test)]
mod tests_decode {
    use super::*;

    #[test]
    fn test_decode_string() {
        let mut chars = b"4:spam".into_iter().copied();
        let first = chars.next().unwrap();
        let result = decode_string(&mut chars, first);
        let expect: Vec<_> = b"spam".into_iter().copied().collect();
        assert_eq!(result.unwrap(), Element::String(expect));
        assert!(chars.next().is_none());
    }

    #[test]
    fn test_decode_int() {
        let mut chars = b"i42e".into_iter().copied();
        chars.next();
        let result = decode_int(&mut chars);
        assert_eq!(result.unwrap(), Element::Int(42));
    }

    #[test]
    fn test_decode_list() {
        let mut chars = b"l4:spami42ee".into_iter().copied();
        chars.next();
        let result = decode_list(&mut chars);
        let expected_string: Vec<_> = b"spam".iter().into_iter().copied().collect();
        assert_eq!(
            result.unwrap(),
            Element::List(vec![Element::String(expected_string), Element::Int(42)])
        );
    }

    #[test]
    fn test_decode_dict() {
        let mut chars = b"d4:spami42ee".into_iter().copied();
        chars.next();
        let result = decode_dict(&mut chars);
        let mut expect = vec![];
        expect.push((Element::String("spam".bytes().collect()), Element::Int(42)));
        assert_eq!(result.unwrap(), Element::Dict(expect));
    }

    #[test]
    fn test_decode() {
        let mut chars = b"".into_iter().copied();
        let result = decode(&mut chars);
        assert!(result.is_none());
    }
}

pub fn encode(element: &Element) -> Vec<u8> {
    match element {
        Element::String(_) => encode_string(element),
        Element::List(_) => encode_list(element),
        Element::Int(_) => encode_int(element),
        Element::Dict(_) => encode_dict(element),
    }
}

fn encode_string(element: &Element) -> Vec<u8> {
    let Element::String(string) = element else {
        panic!("Expected a string, got {:?}", element);
    };
    let mut output_vec: Vec<u8> = vec![];
    output_vec.extend(string_from_num(i128::try_from(string.len()).unwrap())); // Ugly
    output_vec.push(b':');
    output_vec.extend(string);
    output_vec
}

// TODO : refactor
fn string_from_num(len: i128) -> Vec<u8> {
    let mut new_len = len.abs();
    let mut output: Vec<u8> = vec![];

    if len == 0 {
        return vec![b'0'];
    }

    while new_len != 0 {
        let digit = (new_len % 10) as u8;
        output.push(digit + b'0');
        new_len /= 10;
    }
    if len < 0 {
        output.push(b'-');
    }
    output.reverse();
    output
}

#[cfg(test)]
mod test_string_from_usize {
    use super::string_from_num;

    #[test]
    fn test_string_from_usize() {
        let result = string_from_num(12345);
        assert_eq!(result, vec![b'1', b'2', b'3', b'4', b'5']);
    }

    #[test]
    fn test_string_from_usize_negative() {
        let result = string_from_num(-12345);
        assert_eq!(result, vec![b'-', b'1', b'2', b'3', b'4', b'5']);
    }
}

fn encode_list(element: &Element) -> Vec<u8> {
    let Element::List(list) = element else {
        panic!("Expected a list, got {:?}", element);
    };
    let mut result = vec![b'l'];
    for e in list.iter() {
        result.extend(encode(e));
    }
    result.push(b'e');
    result
}

fn encode_int(element: &Element) -> Vec<u8> {
    let Element::Int(int) = element else {
        panic!("Expected an int, got {:?}", element);
    };
    let mut output_vec = vec![];
    output_vec.push(b'i');
    output_vec.extend(string_from_num(i128::try_from(*int).unwrap()));
    output_vec.push(b'e');
    output_vec
}

fn encode_dict(element: &Element) -> Vec<u8> {
    let Element::Dict(dict) = element else {
        panic!("Expected a dict, got {:?}", element);
    };
    let mut result = vec![];
    result.push(b'd');
    for (k, v) in dict.iter() {
        result.extend(encode(k));
        result.extend(encode(v));
    }
    result.push(b'e');
    result
}

#[cfg(test)]
mod tests_encode {
    use super::*;

    #[test]
    fn test_encode_string() {
        let string = Element::String(vec![b't', b'o', b't', b'o']);
        assert_eq!(
            encode_string(&string),
            vec![b'4', b':', b't', b'o', b't', b'o']
        );
    }

    #[test]
    fn test_encode_int() {
        let int = Element::Int(42);
        assert_eq!(encode_int(&int), vec![b'i', b'4', b'2', b'e']);
    }

    #[test]
    fn test_encode_list() {
        let list = Element::List(vec![
            Element::String(vec![b't', b'o', b't', b'o']),
            Element::Int(42),
        ]);
        assert_eq!(
            encode_list(&list),
            vec![
                b'l', b'4', b':', b't', b'o', b't', b'o', b'i', b'4', b'2', b'e', b'e'
            ]
        );
    }

    #[test]
    fn test_encode_dict() {
        let dict = Element::Dict(vec![(
            Element::String(vec![b's', b'p', b'a', b'm']),
            Element::Int(42),
        )]);
        assert_eq!(
            encode_dict(&dict),
            vec![
                b'd', b'4', b':', b's', b'p', b'a', b'm', b'i', b'4', b'2', b'e', b'e'
            ]
        );
    }

    #[test]
    fn test_encode_() {
        let element = Element::Dict(vec![
            (
                Element::String(vec![b's', b'p', b'a', b'm']),
                Element::Int(42),
            ),
            (
                Element::String(vec![b't', b'o', b't', b'o']),
                Element::List(vec![
                    Element::String(vec![b'a']),
                    Element::String(vec![b'b', b'c']),
                ]),
            ),
        ]);
        assert_eq!(
            encode(&element),
            vec![
                b'd', b'4', b':', b's', b'p', b'a', b'm', b'i', b'4', b'2', b'e', b'4', b':', b't',
                b'o', b't', b'o', b'l', b'1', b':', b'a', b'2', b':', b'b', b'c', b'e', b'e'
            ]
        );
    }
}

impl Element {
    pub fn get_element<'a>(&'a self, key: &str) -> Option<&'a Element> {
        let Element::Dict(dict) = self else {
            panic!("Trying to do a lookup on a non dict element")
        };
        let lookup = Element::String(key.bytes().collect());
        for (k, v) in dict {
            if &lookup == k {
                return Some(v);
            }
        }
        None
    }

    pub fn contains_key(&self, key: &str) -> bool {
        let Element::Dict(dict) = self else {
            panic!("Trying to do find a key on a non dict element")
        };
        let lookup = Element::String(key.bytes().collect());
        for (k, v) in dict {
            if &lookup == k {
                return true;
            }
        }
        false
    }

    pub fn try_get(&self, key: &str) -> Option<&Element> {
        let Element::Dict(dict) = self else {
            panic!("Trying to do find a key on a non dict element")
        };
        let lookup = Element::String(key.bytes().collect());
        for (k, v) in dict {
            if &lookup == k {
                return Some(v);
            }
        }
        None
    }
}

#[cfg(test)]
mod test_utils {
    use super::*;

    #[test]
    fn test_get_element_from_dict_exists() {
        let dict = Element::Dict(vec![
            (Element::String("spam".bytes().collect()), Element::Int(42)),
            (
                Element::String("toto".bytes().collect()),
                Element::List(vec![
                    Element::String("a".bytes().collect()),
                    Element::String("bc".bytes().collect()),
                ]),
            ),
        ]);
        assert_eq!(dict.get_element("spam"), Some(&Element::Int(42)));
    }

    #[test]
    fn test_get_element_from_dict_not_exists() {
        let dict = Element::Dict(vec![
            (Element::String("spam".bytes().collect()), Element::Int(42)),
            (
                Element::String("toto".bytes().collect()),
                Element::List(vec![
                    Element::String("a".bytes().collect()),
                    Element::String("bc".bytes().collect()),
                ]),
            ),
        ]);
        assert_eq!(dict.get_element("titi"), None);
    }
}

pub fn hash(element: &Element) -> [u8; 20] {
    let encoded = encode(element);
    let result = Sha1::digest(&encoded);
    result.into()
}
