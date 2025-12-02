use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let mut dest_path = Path::new(&out_dir).to_path_buf();

    for _ in 0..4 {
        dest_path.pop();
    }

    let source_dir = "assets";
    let target_dir = dest_path.join("assets");

    if let Err(e) = copy_dir_all(source_dir, &target_dir) {
        println!("cargo:warning=Failed to copy assets: {}", e);
    } else {
        println!("cargo:warning=Assets copied successfully to: {:?}", target_dir);
    }
}

fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}
