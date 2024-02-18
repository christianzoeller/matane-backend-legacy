use matane::hiragana;

fn main() {
    let test = "こんにちは田中さん";
    for c in test.chars() {
        if hiragana::is_hiragana(c) {
            println!("{c} is a Hiragana character")
        } else {
            println!("{c} is not a Hiragana character")
        }
    }
}
