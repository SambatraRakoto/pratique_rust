use std::io;

fn main() {
// loop
    loop{
        println!("Entre ton mot de passe:");
    let mut saisie: String = String::new();
    io::stdin().read_line(&mut saisie).expect("Erreur de lecture");

    //Verification du mot de passe
    if saisie.trim() == "1234"{
        println!("Mot de passe correct !");
        break;
    }else{
        println!("Mot de passe incorrect !");
    }
    }
    
    // Affichage de la table de multiplication
// println!("Entrer la table de multiplication que tu souhaites afficher :");
// let mut input: String = String::new();
// io::stdin().read_line(&mut input).expect("Erreur lors de la lecture de l'entrée");
// let table: i32 = input.trim().parse().expect("Veuillez entrer un nombre valide");
// println!("Table de multiplication de {} :", table);

// For
// for i in 0..=10{
//     let result = table * i;
//     println!("{} x {} = {}", table, i, result);
// }

// boucle while
// let mut i: i32 = 0;
// while i <= 10 {
//     println!("{}", i);
//     i += 1;
// }
}
