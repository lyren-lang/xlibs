// What the two guests in C need of a C library. Nothing is ever freed.
#include <stdlib.h>
#include <string.h>
extern unsigned char __heap_base;
static size_t top;
void *malloc(size_t n) {
  if (!top)
    top = (size_t)&__heap_base;
  size_t *p = (size_t *)((top + 15) & ~(size_t)15);
  top = (size_t)p + 16 + n;
  while (top > __builtin_wasm_memory_size(0) * 65536)
    if (__builtin_wasm_memory_grow(0, 1) == (size_t)-1)
      abort();
  p[0] = n;
  return p + 4;
}
void free(void *p) {}
void *realloc(void *p, size_t n) {
  void *q = malloc(n);
  if (p) {
    size_t m = ((size_t *)p)[-4];
    memcpy(q, p, m < n ? m : n);
  }
  return q;
}
void abort(void) { __builtin_trap(); }
void *memcpy(void *a, const void *b, size_t n) {
  __builtin_memcpy(a, b, n);
  return a;
}
void *memset(void *a, int c, size_t n) {
  __builtin_memset(a, c, n);
  return a;
}
size_t strlen(const char *s) {
  size_t n = 0;
  while (s[n])
    n++;
  return n;
}
int memcmp(const void *a, const void *b, size_t n) {
  const unsigned char *x = a, *y = b;
  for (size_t i = 0; i < n; i++)
    if (x[i] != y[i])
      return x[i] - y[i];
  return 0;
}
