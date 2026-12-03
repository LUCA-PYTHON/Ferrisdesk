fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Ferrisdesk");
        res.set("FileDescription", "Ferrisdesk");
        res.compile().expect("Windows-Icon could not get embeded");
    }
}
