use std::collections::HashMap;

fn main() {
    let abe = String::from("Four score and seven years ago...");
    let result = first_word(&abe);
    let word_count: u32 = count_words(&abe);
    println!("The first word is: {result}, and \n there are {word_count} words in this text.");
    //Hashmap practice
    //Using "get" returns an Option<T> enum. This option enum has two branches, Some(<T>, and None)
    let mut new_dict = HashMap::new();
    new_dict.insert(String::from("Blue"), 1);
    new_dict.insert(String::from("Yellow"), 3);
    let yellow_score = match new_dict.get("Yellow") {
        Some(result) => result,
        None => panic!("Oh dear, it seems we cannot find what you're looking for"),
    };
    println!("The score for the yellow team is: {yellow_score}");
    let n = NewsArticle::new(
        String::from("Merry Christmas"),
        String::from("North Pole"),
        String::from("S. Clause"),
        String::from("Insert content here"),
    );
    let summary = n.summarize();
    println!("{summary}");
    let x: SomeOtherPieceOfMedia = SomeOtherPieceOfMedia {
        var1: String::from("6"),
        var2: String::from("7"),
    };
    let result: String = aggregate_media(x);
    println!("{result}"); // expect this to be "Hello World from the Summary Trait"

    let z: String = x.var1; //expected to break. Attempt to access something after a move.
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

fn count_words(s: &String) -> u32 {
    let bytes = s.as_bytes();

    let mut count: u32 = 0;

    for (_i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            count = count + 1
        }
    }
    count + 1
}

pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl NewsArticle {
    fn new(headline: String, location: String, author: String, content: String) -> NewsArticle {
        let x = NewsArticle {
            headline,
            location,
            author,
            content,
        };
        return x;
    }
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

struct SomeOtherPieceOfMedia {
    var1: String,
    var2: String,
}

impl Summary for SomeOtherPieceOfMedia {
    fn summarize(&self) -> String {
        String::from("hello world from the Summary Trait!")
    }
}

fn aggregate_media(x: impl Summary) -> String {
    // This function is capable of taking in any item that is capable of implementing the Summary trait! This is how we build functions
    // that can accept many different types.

    x.summarize()
}
