#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdbool.h>

int main() {
    FILE *input = fopen("input", "r");

    char *line = NULL;
    size_t cap = 0;
    ssize_t read;
    size_t instructions = 0;

    while ((read = getline(&line, &cap, input)) != EOF) {
        size_t len = strlen(line);
        // safety for windows CRLF bullshit, and apple shits CR only newlines
        while (line[len - 1] == '\n' || line[len - 1] == '\r') len--;

        char *pattern = malloc(len);
        size_t ilen = 1;
        for (; ilen < len; ilen++) {
            memcpy(pattern, line, ilen);
            for (size_t i = ilen; i < len; i++) {
                size_t pattern_i = i % ilen;
                if (pattern[pattern_i] == '?') pattern[pattern_i] = line[i];
                else if (line[i] != '?' && pattern[pattern_i] != line[i]) goto outer_continue;
            }
            // pattern was resolved with ilen
            break;
            outer_continue:;
        }
        free(pattern);

        instructions += ilen;
    }

    printf("%lu\n", instructions);

    free(line);
    fclose(input);
}
