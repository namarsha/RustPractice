use std::{collections::HashMap, hash::Hash};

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

    // LET'S PLAY WITH ITERATORS!!!

    let x: Vec<i32> = vec![1, 2, 3, 4];

    let mut iter_x = x.iter();

    assert!(true);

    let some_val = iter_x.next();

    let some_unoptioned_value = some_val.unwrap();

    let some_deref_unoptioned_value = *some_unoptioned_value;

    assert_eq!(some_deref_unoptioned_value, 1);

    // So how does a filter work?

    // let n_iter_x = x.iter();

    // let even_only = |&x| x % 2 == 0;

    // let filter_iter_x = n_iter_x.filter(even_only);

    // let even_numbers = filter_iter_x.count(); 
    // hmm.... Implementing a closure with a named variable interferes with the ability to use count.

    let n_iter_x = x.iter();


    let filter_iter_x = n_iter_x.filter(|&x| x % 2 ==0);

    let even_numbers = filter_iter_x.count(); 

    println!("in this vector: {:?}, there are {} even numbers", x, even_numbers);


    // Okay, let's make a vector of tuples and filter on the second element of each item.

    let tuple_v = vec![(1, 2), (2, 3), (3, 4)];

    let tuples_with_second_even_element: Vec<&(i32, i32)> = tuple_v.iter().filter(|&x| x.1 % 2 ==0).collect();

    println!("Here are some tuples with the second element being even: {:?}", tuples_with_second_even_element);

    // Vector of hashmaps

    let mut h: HashMap<String, String> = HashMap::new();

    h.insert("Ned".to_string(), "Plumber".to_string());
    h.insert("Greg".to_string(), "Teacher".to_string());

    print!("{:?}\n\n\n", h);

    let mut i: HashMap<String, String> = HashMap::new();

    i.insert("Ian".to_string(), "Plumber".to_string());
    i.insert("Frank".to_string(), "Teacher".to_string());

    let mut j: HashMap<String, String> = HashMap::new();

    j.insert("John".to_string(), "Plumber".to_string());
    j.insert("Dave".to_string(), "Teacher".to_string());

    // build vector of hashmaps

    let vec_h:Vec<HashMap<String, String>> = vec![h, i, j];

    println!("{:?}", vec_h);

    // Get a list of only the professions, convert to a string and print 1 on each line.

    let result: Vec<&HashMap<String, String>> = vec_h.iter().collect(); // So, when vec is sent to iterator, it creates borrowed versions of the Hashmaps.

    //let result: Vec<HashMap<String, String>> = vec_h.into_iter().collect();


    for each in result{
        
        let derefd = each;

        let values = derefd.values();

        print!("\n\nValues of each are {:?}\n\n\n", values)

    }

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
