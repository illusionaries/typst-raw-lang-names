use std::collections::HashMap;

fn main() {
    let ss = two_face::syntax::extra_no_newlines();
    let mut hm: HashMap<String, String> = HashMap::new();
    ss.syntaxes().iter().for_each(|sr| {
        hm.insert(sr.name.to_lowercase(), sr.name.clone());
    });
    ss.syntaxes().iter().for_each(|sr| {
        sr.file_extensions.iter().for_each(|ext| {
            hm.insert(ext.clone(), sr.name.clone());
        });
    });
    hm.insert("typ".to_owned(), "Typst Markup".to_owned());
    hm.insert("typst".to_owned(), "Typst Markup".to_owned());
    hm.insert("typc".to_owned(), "Typst Code".to_owned());
    hm.insert("typm".to_owned(), "Typst Math".to_owned());

    // just make it look prettier
    let mut sorted_pairs = hm.iter().collect::<Vec<_>>();
    sorted_pairs.sort();
    println!("#let raw-lang-names = (");
    for (k, v) in sorted_pairs {
        println!("  \"{}\": \"{}\",", k, v);
    }
    println!(")")
}
