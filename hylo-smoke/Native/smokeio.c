#include <inttypes.h>
#include <stdio.h>

static const char greeting[] = "Hello, Hylo!";
static const char sample[] = "caf\xc3\xa9";

// Hylo's indirect C ABI passes Int arguments and results by address.
void smoke_text(const intptr_t *use_sample, intptr_t *address, intptr_t *length) {
    *address = (intptr_t)(*use_sample ? sample : greeting);
    *length = *use_sample ? sizeof(sample) - 1 : sizeof(greeting) - 1;
}

void smoke_write_line(const intptr_t *address, const intptr_t *length, intptr_t *failed) {
    size_t size = (size_t)*length;
    *failed = fwrite((const void *)*address, 1, size, stdout) != size ||
              fputc('\n', stdout) == EOF || fflush(stdout) == EOF;
}

void smoke_write_number(const intptr_t *value, intptr_t *failed) {
    *failed = printf("%" PRIdPTR "\n", *value) < 0 || fflush(stdout) == EOF;
}
