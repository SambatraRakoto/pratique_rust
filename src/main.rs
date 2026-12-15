// Calculateur de commande
fn main() {
    let produit = "Produit A";
    let prix_unitaire = 10.0;
    let quantite = 5;
    let remise = 0.1;
    let tva = 0.2;

    let total_commande = calcul_total_commande(prix_unitaire, quantite, remise, tva);
    let brut = calcul_total_brut(prix_unitaire, quantite);
    let remise_total = calcul_total_remise(brut, remise);
    let tva_total = calcul_total_tva(remise_total, tva);
    println!("Le total de la commande {} est: {}", produit, total_commande);
    println!("Total brut: {}", brut);
    println!("Total remise: {}", remise_total);
    println!("Total TVA: {}", tva_total);
}

fn calcul_total_brut(prix_unitaire: f64, quantite: u32) -> f64 {
    prix_unitaire * quantite as f64
}

fn calcul_total_remise(total_brut: f64, remise: f64) -> f64 {
    total_brut - (total_brut * remise / 100.0)
}

fn calcul_total_tva(total_remise: f64, tva: f64) -> f64 {
    total_remise + (total_remise * tva / 100.0)
}

fn calcul_total_commande(prix_unitaire: f64, quantite: u32, remise: f64, tva: f64) -> f64 {
    let total_brut = calcul_total_brut(prix_unitaire, quantite);
    let total_remise = calcul_total_remise(total_brut, remise);
    let total_tva = calcul_total_tva(total_remise, tva);
    total_tva
}