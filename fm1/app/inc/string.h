/* SPDX-License-Identifier: LicenseRef-FlahMusic */
#ifndef SL_STRING_H
#define SL_STRING_H
#include <stddef.h>
void *memcpy(void *, const void *, unsigned);
void *memset(void *, int, unsigned);
void *memmove(void *, const void *, unsigned);
int memcmp(const void *, const void *, unsigned);
static inline int strcmp(const char *a, const char *b) { while (*a && *a == *b) a++, b++; return (int)(unsigned char)*a - (int)(unsigned char)*b; }
static inline size_t strlen(const char *s) { size_t n = 0; while (s[n]) n++; return n; }
#endif
