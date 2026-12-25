fn main() {
 
    let abe = String::from("Four score and seven years ago...");

    let result = first_word(&abe);

    let word_count:u32 = count_words((&abe));

    println!("The first word is: {result}, and \n there are {word_count} words in this text.");


}

fn first_word(s: &String) -> &str {

    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i]
        }
    }
    &s[..]  
}


fn count_words(s: &String) -> u32 {

    let bytes = s.as_bytes();

    let mut count:u32 = 0;

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            count = count + 1
        }
    }
    count + 1
}