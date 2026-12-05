// Build script to embed Windows version resource
#[cfg(windows)]
fn main() {
    winres::WindowsResource::new()
        .set_version_info(winres::VersionInfo::FILEVERSION, 0x00010000_00000000)
        .set_version_info(winres::VersionInfo::PRODUCTVERSION, 0x00010000_00000000)
        .set("CompanyName", "JR Mouse Project")
        .set("FileDescription", "JR Mouse - Configuration utility for JR CTMGJR-017 RGB gaming mouse")
        .set("OriginalFilename", "jrmouse.exe")
        .set("InternalName", "JR Mouse")
        .set("LegalCopyright", "Copyright (c) 2026 JR Mouse contributors")
        .compile()
        .expect("Failed to embed Windows resource");
}