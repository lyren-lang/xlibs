#include "app.h"
#include <stdlib.h>
#include <string.h>
static int num(char *out, uint32_t n) {
  char t[12];
  int k = 0, i = 0;
  do
    t[k++] = '0' + n % 10;
  while (n /= 10);
  while (k)
    out[i++] = t[--k];
  return i;
}
static app_string_t lit(const char *s) {
  app_string_t r;
  app_string_dup(&r, s);
  return r;
}
static app_string_t two(uint32_t a, char c, uint32_t b) {
  app_string_t r;
  r.ptr = malloc(24);
  int k = num((char *)r.ptr, a);
  r.ptr[k++] = c;
  k += num((char *)r.ptr + k, b);
  r.len = k;
  return r;
}
void exports_app_run(app_string_t *name, app_string_t *ret) {
  app_string_t loud, label, bad, other, mark = lit("!"), before = lit("counter "),
                                        empty = {0, 0}, comma = lit(", ");
  demo_kit_words_stat_t stat, s;
  demo_kit_words_spot_t spot;
  demo_kit_words_shout(name, &loud);
  demo_kit_words_measure(&loud, &stat);
  demo_kit_words_find(&loud, &mark, &spot);
  demo_kit_counters_own_counter_t c = demo_kit_counters_constructor_counter(40),
                                  d = demo_kit_counters_constructor_counter(8);
  demo_kit_counters_method_counter_add(demo_kit_counters_borrow_counter(c), 2);
  demo_kit_counters_method_counter_label(demo_kit_counters_borrow_counter(c), &before,
                                         &label, &other);
  demo_kit_counters_method_counter_label(demo_kit_counters_borrow_counter(c), &empty,
                                         &other, &bad);
  demo_kit_counters_borrow_counter_t both[2] = {demo_kit_counters_borrow_counter(c),
                                                demo_kit_counters_borrow_counter(d)};
  demo_kit_counters_list_borrow_counter_t all = {both, 2};
  demo_kit_counters_static_counter_stats(&all, &s);
  app_string_t at = lit("at 00");
  at.len = 3 + num((char *)at.ptr + 3, spot.val.at);
  app_string_t parts[6] = {loud, two(stat.letters, '/', stat.words), at, label,
                           bad,  two(s.letters, ':', s.words)};
  app_list_string_t list = {parts, 6};
  demo_kit_words_join(&list, &comma, ret);
  demo_kit_counters_counter_drop_own(c);
  demo_kit_counters_counter_drop_own(d);
}
