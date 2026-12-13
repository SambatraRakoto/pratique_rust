fn main() {
    let mut nom1: String = String::from("Sambatra");

    nom1 = String::from("Sambatra");

    let nom3: &mut String = &mut nom1;
    nom3.push_str(" Rakoto");

    println!("Salut {nom3}!");
    println!("Salut {nom1}!");
}
