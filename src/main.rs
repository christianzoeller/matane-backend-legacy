use matane_core::is_hiragana;

fn main() {
    let test = "こんにちは田中さん";
    for c in test.chars() {
        if is_hiragana(c) {
            println!("{c} is a Hiragana character")
        } else {
            println!("{c} is not a Hiragana charater")
        }
    }
}
