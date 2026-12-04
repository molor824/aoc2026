#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdbool.h>

int main() {
    FILE *input = fopen("input", "r");

    static char buffer[0x1000];
    size_t full_cap = 0;
    char *full = NULL;
    size_t full_len = 0;
    size_t read;

    while ((read = fread(buffer, 1, sizeof(buffer), input))) {
        if (full_len + read > full_cap) {
            full_cap *= 2;
            if (full_cap < sizeof(buffer)) full_cap = sizeof(buffer);
            full = realloc(full, full_cap);
        }

        for (size_t i = 0; i < read; i++) {
            if (buffer[i] == '\n' || buffer[i] == '\r')
                continue;
            full[full_len] = buffer[i];
            full_len++;
        }
    }

    char *pattern = malloc(full_len);
    size_t ilen = 1;
    for (; ilen < full_len; ilen++) {
        memset(pattern, '?', ilen);
        for (size_t i = 0; i < full_len; i++) {
            size_t pattern_i = i % ilen;
            if (pattern[pattern_i] == '?') pattern[pattern_i] = full[i];
            else if (full[i] != '?' && pattern[pattern_i] != full[i]) goto outer_continue;
        }
        // pattern was resolved with ilen
        break;
        outer_continue:;
    }

    printf("%lu\n", ilen);

    free(pattern);
    fclose(input);
}
