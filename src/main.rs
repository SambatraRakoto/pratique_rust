struct Categorie{
    nom: String,
    code: String,
    seuil_alerte: u32
}

struct Produit{
    nom: String,
    code: String,
    prix_unitaire: u32,
    quantite: u32,
    disponible: bool
}
impl Categorie{
    fn new(nom: &str, code: &str, seuil_alerte: u32)-> Self{
        Self {
            nom: String::from(nom),
            code: String::from(code),
            seuil_alerte
        }
    }
    fn afficher(&self){
        println!("Nom: {}", self.nom);
        println!("Code: {}", self.code);
        println!("Seuil d'alerte: {}", self.seuil_alerte);
    }
}

impl Produit{
    fn new(nom: &str, code: &str, prix_unitaire: u32, quantite: u32)-> Self{
        Self {
            nom: String::from(nom),
            code: String::from(code),
            prix_unitaire,
            quantite,
            disponible: true
        }
    }
    fn valeur_stock(&self)-> u32{
        self.prix_unitaire * self.quantite
    }
    fn verifier_seuil(&self, categorie: &Categorie)-> bool{
        if self.quantite <= categorie.seuil_alerte{
            println!("Alerte: Le produit {} est en dessous du seuil d'alerte!", self.nom);
            false
        } else {
            true
        }
    }
    fn ajouter(&mut self, qte: u32){
        self.quantite += qte;
        println!("{} unités ajoutées au produit {}. Nouvelle quantité: {}", qte, self.nom, self.quantite);
    }
    fn retirer(&mut self, qte: u32){
        if qte > self.quantite{
            println!("Erreur: Quantité à retirer supérieure à la quantité disponible pour le produit {}.", self.nom);
        } else if self.quantite == 0 {
            self.disponible = false;
            println!("Erreur: Le produit {} est en rupture de stock.", self.nom);
        }
        else {
            self.quantite -= qte;
            println!("{} unités retirées du produit {}. Nouvelle quantité: {}", qte, self.nom, self.quantite);
        }
        // Afficher le stock restant
        println!("Stock restant pour le produit {}: {}", self.nom, self.quantite);
    }
    fn afficher(&self){
        println!("Nom: {}", self.nom);
        println!("Code: {}", self.code);
        println!("Prix unitaire: {}", self.prix_unitaire);
        println!("Quantité: {}", self.quantite);
        println!("Disponible: {}", self.disponible);
    }
}

fn main(){
    let categorie = Categorie::new("Catégorie 1", "CAT1", 10);
    let mut produit = Produit::new("Produit 1", "CODE1", 15, 100);
    produit.afficher();
    categorie.afficher();

    produit.verifier_seuil(&categorie);
    produit.ajouter(20);
    produit.retirer(50);
    produit.afficher();
    
}