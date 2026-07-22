//! Script de build : embarque l'icone de l'application dans l'executable Windows
//! (visible sur le raccourci, dans l'Explorateur et la barre des taches).

fn main() {
    // Sans cette ligne, cargo ne reconstruit pas quand VITRAL_MPV_SHA256 change
    // (option_env! est evalue a la compilation et cargo ne surveille pas les
    // variables d'environnement par defaut) : l'empreinte compilee dans le
    // binaire deviendrait obsolete sans qu'aucune erreur ne le signale.
    println!("cargo:rerun-if-env-changed=VITRAL_MPV_SHA256");

    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        if let Err(e) = res.compile() {
            // Ne pas casser le build si le compilateur de ressources est absent ;
            // l'app fonctionne, seule l'icone de l'exe manquera.
            println!("cargo:warning=embed icone exe ignore: {e}");
        }
    }
}
