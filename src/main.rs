use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Paragraph {
    name: String
}

#[derive(Serialize, Deserialize)]
struct Article {
    article: String,
    author: String,
    paragraph: Vec<Paragraph>
}

fn main() {
    let article: Article = Article{
        article: String::from("how to work with jsonin Rust"),
        author: String::from("Alisha"),
        paragraph: vec!{
            Paragraph {
                name: String::from("Introduction")
            },
            Paragraph {
                name: String::from("Body")
            },
            Paragraph {
                name: String::from("Conslusion")
            }
        }
    };

    let json = serde_json::to_string(&article).unwrap();
    println!("the json is: {}", json)
}
