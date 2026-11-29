use std::collections::HashMap;
#[derive(Debug)]
enum Json {
    Null,
    Boolean(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(Box<HashMap<String, Json>>),
}

fn main() {
    let json_value = Json::Object(Box::new(HashMap::from([
        ("name".to_string(), Json::String("John".to_string())),
        ("age".to_string(), Json::Number(30.0)),
        ("is_student".to_string(), Json::Boolean(false)),
        ("courses".to_string(), Json::Array(vec![
            Json::String("Math".to_string()),
            Json::String("Science".to_string()),
        ])),
    ])));

    println!("JSON Value: {:?}", json_value);

    match json_value {
        Json::Object(obj) => {
            for (key, value) in obj.iter() {
                println!("Key: {}, Value: {:?}", key, value);
            }
        },
        _ => println!("Not an object"),
    }
}