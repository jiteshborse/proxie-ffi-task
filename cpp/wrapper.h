#pragma once
#include <cstddef>

#ifdef __cplusplus
extern "C" {
#endif

char* string_reverse(const char* input);
char* string_to_uppercase(const char* input);
size_t string_length(const char* input);
size_t string_count_vowels(const char* input);
void string_free(char* ptr);

#ifdef __cplusplus
}
#endif