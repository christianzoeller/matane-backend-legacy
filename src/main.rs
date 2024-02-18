use std::{fs, io};
use std::process::{Command, Output};
use matane::{hiragana, kanjidic};

fn main() {
    let test = "こんにちは田中さん";
    for c in test.chars() {
        if hiragana::is_hiragana(c) {
            println!("{c} is a Hiragana character")
        } else {
            println!("{c} is not a Hiragana character")
        }
    }

    dotenvy::dotenv().expect("Failed to read environment variables.");
    let json_path = dotenvy::var("KANJIDIC_JSON_PATH").unwrap();

    let mut kanjidic = parse_kanjidic_json(&json_path);
    if kanjidic.is_none() {
        println!("Converting KANJIDIC from XML to JSON...");

        let xml_path = dotenvy::var("KANJIDIC_XML_PATH").unwrap();

        match create_kanjidic_json(&xml_path, &json_path) {
            Ok(output) => print!("{:?}", output.stdout),
            Err(_) => panic!()
        }

        kanjidic = parse_kanjidic_json(&json_path);
        if kanjidic.is_none() {
            panic!();
        }
    }

    let kanji = &kanjidic.unwrap().kanji;
    println!("Number of kanji in kanji dictionary: {:?}", kanji.len());

    for i in 0..=10 {
        let k = kanji.get(i).unwrap();
        let index = i + 1;
        println!("Literal of kanji {index}: {:?}", k.literal);
    }
}

fn create_kanjidic_json(xml_path: &str, json_path: &str) -> io::Result<Output> {
    return Command::new("./tools/dictionary-importer/bin/dictionary-importer")
        .arg(xml_path)
        .arg(json_path)
        .output();
}

fn parse_kanjidic_json(path: &str) -> Option<kanjidic::File> {
    let contents = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to read {path}: {e}");
            return None;
        }
    };

    let file: kanjidic::File = match serde_json::from_str(&contents) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Failed to parse JSON: {e}");
            return None;
        }
    };

    return Some(file);
}