#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdbool.h>

int main() {
    FILE *input = fopen("input", "rb");

    fseek(input, 0, SEEK_END);
    size_t full_len = ftell(input);
    fseek(input, 0, SEEK_SET);
    char *full = malloc(full_len);
    fread(full, 1, full_len, input);

    size_t skip = 0;
    for (size_t i = 0; i < full_len; i++) {
        if (full[i] == '\n' || full[i] == '\r') {
            skip++;
            continue;
        }
        full[i - skip] = full[i];
    }
    full_len -= skip;

    char *pattern = malloc(full_len);
    size_t ilen = 1;
    for (; ilen < full_len; ilen++) {
        memcpy(pattern, full, ilen);
        for (size_t i = ilen; i < full_len; i++) {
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
    free(full);
    fclose(input);
}
