
// src/crypt_wrapper.c
#define _GNU_SOURCE // Required for some environments
#include <crypt.h>
#include <stdlib.h> // For malloc/free if needed

// Wrapper function for crypt()
char *rust_crypt(const char *key, const char *salt)
{
    return crypt(key, salt);
}