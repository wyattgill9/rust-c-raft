use c_ffi::KVStore;

mod raft;
// use raft::RaftNode;

fn main() {
    let kv_store: KVStore = KVStore::new(256).unwrap(); 

    kv_store.insert("hello", "world");
    
    println!("{}", kv_store.get("hello").unwrap());
}
