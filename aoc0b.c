#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

int main() {
    uint64_t a;
    int result;
    uint64_t *count = NULL;
    uint64_t len = 0;

    while ((result = scanf("%lu", &a)) != EOF) {
        if (len <= a) {
            uint64_t old_len = len;
            len = a + 1;
            if (old_len * old_len > len) len = old_len * old_len;
            count = realloc(count, len * sizeof(uint64_t));
            memset(count + old_len, 0, (len - old_len) * sizeof(uint64_t));
        }
        count[a]++;
    }

    uint64_t prod = 1;
    for (size_t i = 0; i < 3; i++) {
        size_t smallest = 0;
        for (size_t j = 0; j < len; j++) {
            if (count[j] == 0) continue;
            if (count[smallest] == 0 || count[smallest] > count[j])
                smallest = j;
        }
        count[smallest] = 0;
        prod *= smallest;
    }
    printf("%lu\n", prod);
}
