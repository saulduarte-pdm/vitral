//! Script de build : embarque l'icone de l'application dans l'executable Windows
//! (visible sur le raccourci, dans l'Explorateur et la barre des taches).

fn main() {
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
