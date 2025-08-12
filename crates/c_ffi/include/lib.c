#include "lib.h"

unsigned long hash_djb2(const char *str) {
    unsigned long h = 5381;
    int c;
    while ((c = *str++)) // iterate through char* (string)
        h = ((h << 5) + h) + c;
    return h;
}

kv_store_t* kv_init(size_t capacity) {
    kv_store_t* store = malloc(sizeof(kv_store_t));

    if (!store) return NULL;
    
    store->entries = calloc(capacity, sizeof(kv_entry_t));

    if (!store->entries) {
        free(store);
        return NULL;
    }
    
    store->capacity = capacity;
    store->size = 0;

    return store;
}

void kv_free(kv_store_t* store) {
    if (!store) return;
    
    for (size_t i = 0; i < store->capacity; i++) {
        if (store->entries[i].in_use) {
            free(store->entries[i].key);
            free(store->entries[i].value);
        }
    }
    
    free(store->entries);
    free(store);
}

// Linear Probing    
void kv_put_t(kv_store_t* store, char* key, char* value) {
    if (!store || !key || !value) return;
    
    kv_entry_t entry = {
        .key    = strdup(key),
        .value  = strdup(value),
        .in_use = true,
    };

    unsigned long index = hash_djb2(key) % store->capacity;
    
    while (store->entries[index].in_use) {
        if (strcmp(store->entries[index].key, key) == 0) {
            free(store->entries[index].value);
            store->entries[index].value = strdup(value);
            return;
        }

        index = (index + 1) % store->capacity;
    }

    store->entries[index] = entry; 
    store->size++;
}

// Linear Probing
char* kv_get_t(kv_store_t* store, char* key) {
    if (!store || !key) return NULL;
    
    unsigned long index = hash_djb2(key) % store->capacity;

    while (store->entries[index].in_use) {
        if (strcmp(store->entries[index].key, key) == 0) {
            return store->entries[index].value;
        }
        index = (index + 1) % store->capacity;
    }
    
    return NULL;
}
