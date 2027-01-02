#include "kit.h"
#include <stdlib.h>
#include <string.h>
struct exports_demo_kit_counters_counter_t {
  int32_t n;
};
static int num(char *out, int32_t n) {
  char t[12];
  int k = 0, i = 0;
  if (n < 0) {
    out[i++] = '-';
    n = -n;
  }
  do
    t[k++] = '0' + n % 10;
  while (n /= 10);
  while (k)
    out[i++] = t[--k];
  return i;
}
void exports_demo_kit_words_shout(kit_string_t *text, kit_string_t *ret) {
  ret->len = text->len + 1;
  ret->ptr = malloc(ret->len);
  for (size_t i = 0; i < text->len; i++) {
    uint8_t c = text->ptr[i];
    ret->ptr[i] = c >= 'a' && c <= 'z' ? c - 32 : c;
  }
  ret->ptr[text->len] = '!';
  kit_string_free(text);
}
void exports_demo_kit_words_measure(kit_string_t *text,
                                    exports_demo_kit_words_stat_t *ret) {
  ret->letters = 0;
  ret->words = 0;
  int in = 0;
  for (size_t i = 0; i < text->len; i++) {
    uint8_t c = text->ptr[i];
    if ((c & 0xc0) != 0x80)
      ret->letters++;
    if (c == ' ')
      in = 0;
    else if (!in) {
      in = 1;
      ret->words++;
    }
  }
}
void exports_demo_kit_words_find(kit_string_t *text, kit_string_t *part,
                                 exports_demo_kit_words_spot_t *ret) {
  ret->tag = 0;
  for (size_t i = 0; i + part->len <= text->len; i++)
    if (!memcmp(text->ptr + i, part->ptr, part->len)) {
      ret->tag = 1;
      ret->val.at = i;
      return;
    }
}
void exports_demo_kit_words_join(kit_list_string_t *parts, kit_string_t *between,
                                 kit_string_t *ret) {
  size_t n = 0;
  for (size_t i = 0; i < parts->len; i++)
    n += parts->ptr[i].len + between->len;
  ret->ptr = malloc(n);
  size_t k = 0;
  for (size_t i = 0; i < parts->len; i++) {
    if (i) {
      memcpy(ret->ptr + k, between->ptr, between->len);
      k += between->len;
    }
    memcpy(ret->ptr + k, parts->ptr[i].ptr, parts->ptr[i].len);
    k += parts->ptr[i].len;
  }
  ret->len = k;
}
exports_demo_kit_counters_own_counter_t
exports_demo_kit_counters_constructor_counter(int32_t start) {
  exports_demo_kit_counters_counter_t *c = malloc(4);
  c->n = start;
  return exports_demo_kit_counters_counter_new(c);
}
int32_t exports_demo_kit_counters_method_counter_add(
    exports_demo_kit_counters_borrow_counter_t self, int32_t n) {
  return self->n += n;
}
bool exports_demo_kit_counters_method_counter_label(
    exports_demo_kit_counters_borrow_counter_t self, kit_string_t *before,
    kit_string_t *ret, kit_string_t *err) {
  if (!before->len) {
    kit_string_dup(err, "no label");
    return false;
  }
  ret->ptr = malloc(before->len + 12);
  memcpy(ret->ptr, before->ptr, before->len);
  ret->len = before->len + num((char *)ret->ptr + before->len, self->n);
  return true;
}
void exports_demo_kit_counters_static_counter_stats(
    exports_demo_kit_counters_list_borrow_counter_t *all,
    exports_demo_kit_counters_stat_t *ret) {
  ret->letters = 0;
  for (size_t i = 0; i < all->len; i++)
    ret->letters += all->ptr[i]->n;
  ret->words = all->len;
}
void exports_demo_kit_counters_counter_destructor(
    exports_demo_kit_counters_counter_t *rep) {
  free(rep);
}
