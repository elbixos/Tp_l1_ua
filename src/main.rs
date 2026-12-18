use std::io;
//use std::cmp::Ordering; // finalement inutile



fn tp1_exo1(){
    //let imc:f64
    //let mut masse:f64
    


    // On lit la taille comme une chaine
    println!("Entrez votre taille en mètres");
    let mut taille:String = String::new() ;
    io::stdin()
            .read_line(&mut taille) 
            .expect("Failed to read line");

    // on la parse comme un float (et on shadow l'ancienne variable)
    let taille:f64 = taille.trim().parse().expect("ERREUR, Entrez un nombre");

    // On lit la masse comme une chaine
    println!("Entrez votre poids en kg");
    let mut masse:String = String::new() ;
    io::stdin()
            .read_line(&mut masse) 
            .expect("Failed to read line");

    // on la parse comme un float (et on shadow l'ancienne variable)
    let masse:f64 = masse.trim().parse().expect("ERREUR, Entrez un nombre");
    
    println!("Votre taille : {taille}m, votre masse : {masse}kg");

    // on calcule l'imc.
    let imc:f64 = masse / (taille*taille); // l'annotation :f64 est facultative, Rust le déduirait du calcul
    println!("Votre imc : {imc}");


}

fn tp1_exo2(){
    let mut c:String = String::new();


    println!("Entrez une température en °C");
    io::stdin().read_line(&mut c).expect("Erreur lecture ligne température en °C");
    let c:f64 = c.trim().parse().expect("Erreur : ce n'est pas un nombre");

    let f:f64 = (c*9.0/5.0) +32.0;
    let k:f64 = c +273.15;


    println! ("{c}°C correspond à {f}°Fahrenheit" );
    println! ("{c}°C correspond à {k}°Kelvin" );

}

fn tp1_exo3(){
    println!("Entrez un pH");

    let mut ph :String= String::new();
    io::stdin().read_line(&mut ph).expect("lecture ph impossible");

    let ph:f64 = ph.trim().parse().expect("Ce n'est pas un nombre");

    println!("PH : {ph}");

    if ph < 7.0 {
        println!("acide");
    }
    else {
        if ph == 7.0 {println!("neutre")}
        else {println!("basique")}
    }

}

fn tp1_exo4(){
    let mut somme_nega:f64 = 0.0;
    let mut nb_nega:i64 = 0;
    let n :i64 = 3;

    for number in 1..=n {

        println!("Entrez la température {number}");
        let mut temp :String = String::new(); // obligé de recreer la variable a chaque tour. sinon, il fallait 2 variables (une String, une f64)
        io::stdin().read_line(&mut temp).expect("pb lecture moyenne");
        let temp: f64 = temp.trim().parse().expect("pas un nombre"); // on shadow la String

        if temp < 0.0 {
            somme_nega += temp;
            nb_nega +=1;
        }
    }

    if nb_nega  <= 0 {println!("pas de temp négative")}
    else {
        println!("Moyenne {}",somme_nega/(nb_nega as f64));
    }


}

fn tp1_exo5(){
    println!("exo 5");
    let n:i32 = 4;
    let mut somme : f64 = 0.0;

    for i in 1..=n {
        println!("Entrez la note {i}");

        let mut note_string :String = String::new();
        io::stdin().read_line(&mut note_string).expect("lecture note impossible") ;
        let mut note :f64 = note_string.trim().parse().expect("ce n'est pas un nombre");

        while note < 0.0 {
            println!("La note est négative. resaisissez la note {i}");
            
            note_string = String::new();
            io::stdin().read_line(&mut note_string).expect("lecture note impossible") ;
            note = note_string.trim().parse().expect("ce n'est pas un nombre");
        }

        somme += note;
    }
    let moyenne :f64 = somme/(n as f64);
    println!("moyenne :{}",moyenne);

}

fn tp3_exo1(){
    // lecture secret
    println!("Joueur 1 : entrez votre nombre secret");
    let mut secret:String = String::new();
    io::stdin().read_line( &mut secret).expect("Lecture impossible");

    let secret:u32 = secret.trim().parse().expect("entrez un chiffre");

    println!("secret : {secret}");

    let mut trouve : bool = false;
    let mut tour : u32 = 0;

    while !trouve && tour < 5 {

        // lecture proposition joueur 2
        println!("tour {}, Joueur 2, entrez votre proposition",tour+1);
        let mut propal:String = String::new();
        io::stdin().read_line( &mut propal).expect("Lecture impossible");

        let propal:u32 = propal.trim().parse().expect("entrez un chiffre");

        tour += 1;

        // calcul de l'ecart entre secret et propal
        let ecart = i32::abs((propal as i32) - (secret as i32) ); // obligé de recaster car la dif de u32 est un u32

        // comparaison (version if else)
        if ecart == 0 {
            trouve = true
        }
        else if ecart <= 5 {println!("tu brules");}
        else if ecart <= 10 {println!("tu chauffes");}
        else {println!("Tu es froid")}

    }

    if trouve {println!("Joueur 2 a gagné en {tour} coups");}
    else {println!("Joueur 1 a gagné");}

}

// annnees bissextiles
fn tp3_exo2() {


    let mois:i32 = loop {
        println!("Entrez un mois");

        let mut saisie :String = String::new();
        io::stdin().read_line(&mut saisie).expect("pb lecture mois");
        
        match saisie.trim().parse::<i32>() {
            Ok(n) if (1..=12).contains(&n) => break n,
            Ok(_) => println!("le mois doit être entre 1 et 12"),
            Err(_) => println!("Saisie invalide. Veuillez entrer un nombre valide."),
        }
    };

    println!("Entrez une annee");
    let mut annee :String = String::new();
    io::stdin().read_line(&mut annee).expect("pb lecture annee");
    let annee :u32 =  annee.trim().parse().expect("pas un nombre");

    let mois31 = [1,3,5,7,8,10,12];

    let mut is_mois_31 = false;
    for num in mois31 {
        if mois == num {is_mois_31 = true;}
    }

    if mois == 2{
        if annee.is_multiple_of(400) || ( annee.is_multiple_of(4) && !annee.is_multiple_of(100) ){ println!("29 jours");}
        else {println!("28 jours")        } 

    }
    else if is_mois_31 {println!("31 jours")}
    else {println!("30 jours");}


}

// conversion heures minutes secondes
fn tp3_exo3(){

    println!("Entrez un nombre de secondes");
    let mut sec:String = String::new();
    io::stdin().read_line(&mut sec).expect("pb lecture nombre de secondes");

    let sec:u32 = sec.trim().parse().expect("ceci n'est pas un entier positif");

    let s = sec; // copie pour garder le nombre de secondes initial.

    let heures:u32 = s/3600;
    let s = s %3600;
    let minutes :u32 = s /60;
    let s = s%60;

    println!("{sec} secondes corresponds à {heures}h:{minutes}min:{s}s");

}

// mini jeu
fn tp3_exo4(){
    let mut pos:u32 = 4;
    let mut croutch = false;
    let mut proj:u32 = 0;
    let mut dead:bool = false;
    let mut score = 0;
    let mut tour = 0;

    loop {
        tour +=1;
        // on enregistre l'etat accroupi précédent
        let was_croutch = croutch;
        croutch = false; 

        // gestion collision
        if pos == proj {
            if !was_croutch {dead=true;}
            else {score += 5-pos;}
        }

        // affichage plateau 
        print!("[");
        for i in 0..5 {
            
            // position du joueur
            if i == pos{
                if dead {print!(" 0 ");}
                else if pos == proj { 
                    if was_croutch { // Si accroupi, tout va bien
                        print!("_-_");
                    }
                    else {print!("FFF");} // ne devrait pas arriver. 
                }
                else { // joueur seul dans sa case
                    if was_croutch {print!("___");}
                    else {print!(" X ");}
                }
            }
            else if i==proj {print!(" - ");}
            else {print!("   ");}
            
            if i!=4 {print!(".");}
        }
        println!("] ... score : {score} ...");

        // on sort du jeu en cas de décès
        if dead {break;}

        //affichage menu
        println!("Menu>> 4:Gauche, 6:Droite, 2:Se baisser, 0:quitter");

        // saisie choix
        let mut saisie :String = String::new();
        io::stdin().read_line(&mut saisie).expect("pb lecture choix");

        match saisie.trim().parse::<u32>(){
            Ok(0) => {break; },
            Ok(4) => {pos = pos.saturating_sub(1);},
            Ok(6) => {if pos <4 {pos +=1;}},
            Ok(2) => {
                if !was_croutch {croutch = true;}
                else{ println!("pas possible de s'accroupir 2 fois");}
            },
            Ok(choix) => println!("Choix {choix} invalide"),
            Err(_) => println!("Entrez un nombre positif"),
        }

        proj = (proj+1)%5;

    }

    println!("Au revoir. score final : {score}, nb tours : {tour}");

}

fn main() {
    let mut exo:bool;

    // TP1 
    
    
    exo = false;
    if exo {tp1_exo1();}

    exo = false;
    if exo {tp1_exo2();}

    exo = false;
    if exo {tp1_exo3();}

    exo = false;
    if exo {tp1_exo4();}

    exo = false;
    if exo {tp1_exo5();}

    // TP2 est le TP1 en python...

    // TP3 .....

    exo = false;
    if exo {tp3_exo1();}

    exo = false;
    if exo {tp3_exo2();}

    exo = false;
    if exo {tp3_exo3();}

    exo = true;
    if exo {tp3_exo4();}

}
