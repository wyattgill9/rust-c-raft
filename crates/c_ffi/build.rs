fn main() {
    cc::Build::new()
        .include("include")
        .file("include/lib.c") 
        .compile("c_ffi"); 
}
