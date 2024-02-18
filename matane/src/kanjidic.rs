use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct File {
    header: Header,
    characters: Vec<Character>
}

#[derive(Serialize, Deserialize)]
struct Header {
    file_version: u32,
    database_version: String,
    date_of_creation: String
}

#[derive(Serialize, Deserialize)]
struct Character {
    id: u32,
    literal: String,
    codepoint: Vec<CodePoint>,
    radical: Vec<Radical>,
    misc: Misc,
    dic_number: Option<Vec<DictionaryReference>>,
    query_code: Option<Vec<QueryCode>>,
    reading_meaning: Option<ReadingMeaning>
}

#[derive(Serialize, Deserialize)]
struct CodePoint {
    cp_type: String,
    cp_value: String
}

#[derive(Serialize, Deserialize)]
struct Radical {
    rad_type: String,
    rad_value: String
}

#[derive(Serialize, Deserialize)]
struct Misc {
    grade: Option<u8>,
    stroke_count: Vec<u8>,
    variant: Option<Vec<Variant>>,
    freq: Option<u8>,
    rad_name: Option<Vec<String>>,
    jlpt: Option<u8>
}

#[derive(Serialize, Deserialize)]
struct Variant {
    var_type: String,
    variant: String
}

#[derive(Serialize, Deserialize)]
struct DictionaryReference {
    dic_ref: String,
    dr_type: String,
    m_vol: Option<u8>,
    m_page: Option<u8>
}

#[derive(Serialize, Deserialize)]
struct QueryCode {
    qc_type: String,
    q_code: String,
    skip_misclass: Option<String>
}

#[derive(Serialize, Deserialize)]
struct ReadingMeaning {
    rmgroup: Option<Vec<ReadingMeaningGroup>>,
    nanori: Option<Vec<String>>
}

#[derive(Serialize, Deserialize)]
struct ReadingMeaningGroup {
    reading: Option<Vec<Reading>>,
    meaning: Option<Vec<Meaning>>
}

#[derive(Serialize, Deserialize)]
struct Reading {
    r_type: String,
    reading: String
}

#[derive(Serialize, Deserialize)]
struct Meaning {
    meaning: String,
    m_lang: Option<String>
}
