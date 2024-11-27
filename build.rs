extern crate cbindgen;

use std::env;
use std::path::PathBuf;


fn target_dir() -> PathBuf {
    if let Ok(target) = env::var("CARGO_TARGET_DIR") {
        PathBuf::from(target)
    } else {
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("target")
    }
}

fn c_libhdr() {
  let crate_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR env var is not defined"));

  let outfile = target_dir()
	.join("wc-api.h")
	.display()
	.to_string();

  let config = cbindgen::Config::from_file("cbindgen.toml")
        .expect("Unable to find cbindgen.toml configuration file");

      cbindgen::generate_with_config(&crate_dir, config.clone())
        .expect("Unable to generate bindings")
        .write_to_file(crate_dir.join("wc-api.h"));   

  cbindgen::generate_with_config(&crate_dir, config)
        .expect("Unable to generate bindings")
        .write_to_file(&outfile);    
}

fn cpp_libhdr() {
  let crate_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR env var is not defined"));

  let config = cbindgen::Config::from_file("cbindgen_cpp.toml")
        .expect("Unable to find cbindgen.toml configuration file");

  let outfile = target_dir()
	.join("wc-api-cpp.h")
	.display()
	.to_string();

  cbindgen::generate_with_config(&crate_dir, config.clone())
        .expect("Unable to generate bindings")
        .write_to_file(crate_dir.join("wc-api-cpp.h"));    

  cbindgen::generate_with_config(&crate_dir, config)
        .expect("Unable to generate bindings")
        .write_to_file(&outfile);    
}

fn main(){
    c_libhdr();
    cpp_libhdr();

}
