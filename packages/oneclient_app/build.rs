fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons/icon.ico");

        let version = env!("CARGO_PKG_VERSION");
        res.set("CompanyName", "SUPRA Client Contributors");
        res.set("ProductName", "SUPRA Client");
        res.set("FileDescription", "SUPRA Client");
        res.set("LegalCopyright", "© 2026 SUPRA Client contributors");
        res.set("OriginalFilename", "supra_client.exe");
        res.set("InternalName", "supra_client");
        res.set("FileVersion", version);
        res.set("ProductVersion", version);

        res.compile()
            .expect("failed to embed Windows icon resource");
    }
}
