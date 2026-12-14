fn main() {
    let age: i32 = 8;

    //sans match
    if age < 13{
        println!("Enfant");
    } else if age >= 13 && age < 18 {
        println!("Adolescent");
    } else if age >= 18 {
        println!("Adulte");
    }   

    // avec match
    match age {
        0..=12 => println!("Enfant"),
        13..=17 => println!("Adolescent"),
        _ => println!("Adulte"),
    }
/*-------------------------------------------*/
    // let text:&str = if age >= 18 {
    //     "Adulte" // *
    // } else {
    //     "Enfant"// *
    // };
    // // *: ces 2 éléments doivent être du même type.
    // println!("Vous êtes {text}");

    // let text:&str = match age {
    //     0..=12 => "Enfant",
    //     13..=17 => "Adolescent",
    //     _ => "Adulte",
    // };
    // println!("Vous êtes {text}");
}
