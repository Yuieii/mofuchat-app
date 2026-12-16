use std::{env, path::Path};

use chrono::{Datelike, FixedOffset, Utc};

#[allow(unused)]
fn update_build_time() {
    let out_dir = env::var_os("CARGO_MANIFEST_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("src").join("build_time.rs");

    let time = Utc::now().with_timezone(&FixedOffset::east_opt(8 * 3600).unwrap());
    let major = time.year() - 2000;

    let mut date = format!("{}", time.day());
    if date.len() < 2 {
        date.insert(0, '0');
    }

    let minor = format!("{}{}", time.month(), date);

    let mut patch = 0;
    if let Ok(prev) = std::fs::read_to_string(&dest_path) {
        if let Some((_, prev_ver_split)) = prev.trim().split_once('\"') {
            if let Some((prev_ver, _)) = prev_ver_split.trim().split_once('\"') {
                let prefix = format!("{}.{}.", major, minor);
                if prev_ver.starts_with(&prefix) {
                    patch = prev_ver[prefix.len()..].parse::<u32>().unwrap_or(0);
                }
            }
        }
    }

    let ver = format!("{}.{}.{}", major, minor, patch);

    std::fs::write(
        &dest_path,
        format!(
            "// Auto-generated. Do not modify.
// This file should be included into version control.

/// The build version of this app, using CalVer.
pub(crate) const fn mofu_build_ver() -> &'static str {{
    \"{}\"
}}",
            ver
        ),
    )
    .unwrap();
}

fn main() {
    dotenv_build::output(dotenv_build::Config::default()).unwrap();
    // update_build_time();
    tauri_build::build();

    println!("cargo::rerun-if-changed=build.rs");
}
