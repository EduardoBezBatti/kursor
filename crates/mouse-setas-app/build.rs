fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=../../assets/kursor.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/kursor.ico");
        res.set("ProductName", "Kursor");
        res.set("FileDescription", "Kursor — Controle o mouse pelo teclado");
        res.set("OriginalFilename", "Kursor.exe");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Não foi possível embutir o ícone .ico: {e}");
        }
    }
}
