#ifndef LIB_H
#define LIB_H

#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    char* key;
    char* value;
    bool  in_use;
} kv_entry_t;

typedef struct {
    kv_entry_t *entries;
    size_t     capacity;
    size_t     size;
} kv_store_t;


kv_store_t* kv_init(size_t capacity);
void        kv_free(kv_store_t* store);
void        kv_put_t(kv_store_t* store, char* _key, char* _value);
char*       kv_get_t(kv_store_t* store, char* _key);

#endif
