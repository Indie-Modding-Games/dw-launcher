use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub fn report(root: &Path, name: &str, files: &[(&str, &str)]) {
    for (file, text) in files {
        let path = root.join(name).join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

pub fn share_file(cache: &Path, name: &str, age: Duration) -> PathBuf {
    let path = cache.join("reports").join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = File::create(&path).unwrap();
    file.set_modified(SystemTime::now() - age).unwrap();
    path
}

pub fn entries(zip: &Path) -> Vec<String> {
    let archive = zip::ZipArchive::new(File::open(zip).unwrap()).unwrap();
    let mut names: Vec<String> = archive.file_names().map(str::to_string).collect();
    names.sort();
    names
}

pub fn entry_text(zip: &Path, name: &str) -> String {
    use std::io::Read;
    let mut archive = zip::ZipArchive::new(File::open(zip).unwrap()).unwrap();
    let mut text = String::new();
    archive.by_name(name).unwrap().read_to_string(&mut text).unwrap();
    text
}
