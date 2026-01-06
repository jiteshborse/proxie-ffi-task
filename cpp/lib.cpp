#include "wrapper.h"
#include <cstring>
#include <cstdlib>
#include <cctype>

static bool is_vowel(char c)
{
    c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
    return c == 'a' || c == 'e' || c == 'i' || c == 'o' || c == 'u';
}

extern "C"
{
    char *string_reverse(const char *input)
    {
        if (!input)
            return nullptr;
        size_t len = strlen(input);
        char *out = (char *)malloc(len + 1);
        if (!out)
            return nullptr;
        for (size_t i = 0; i < len; ++i)
            out[i] = input[len - 1 - i];
        out[len] = '\0';
        return out;
    }

    char *string_to_uppercase(const char *input)
    {
        if (!input)
            return nullptr;
        size_t len = strlen(input);
        char *out = (char *)malloc(len + 1);
        if (!out)
            return nullptr;
        for (size_t i = 0; i < len; ++i)
            out[i] = static_cast<char>(std::toupper(static_cast<unsigned char>(input[i])));
        out[len] = '\0';
        return out;
    }

    size_t string_length(const char *input) { return input ? strlen(input) : 0; }
    size_t string_count_vowels(const char *input)
    {
        if (!input)
            return 0;
        size_t n = 0;
        for (size_t i = 0; input[i]; ++i)
            if (is_vowel(input[i]))
                ++n;
        return n;
    }
    void string_free(char *p) { free(p); }
}