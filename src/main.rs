use std::collections::HashMap;


fn main() {
 
    let abe = String::from("Four score and seven years ago...");

    let result = first_word(&abe);

    let word_count:u32 = count_words(&abe);

    println!("The first word is: {result}, and \n there are {word_count} words in this text.");


    //Hashmap practice

    let mut new_dict = HashMap::new();

    new_dict.insert(String::from("Blue"), 1);
    new_dict.insert(String::from("Yellow"), 3);

    let yellow_score = match new_dict.get("Yellow") {
        Some(result) => result,
        None => panic!("Oh dear, it seems we cannot find what you're looking for")
    };

    println!("The score for the yellow team is: {yellow_score}");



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

    for (_i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            count = count + 1
        }
    }
    count + 1
}