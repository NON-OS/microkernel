/*
 * The rule at the end of a zone (src/nonos/tzif_sound.c), which getname,
 * getoff and getrule of musl read up to the newline that ends it but for
 * the steps they take without looking: each rule is judged at the end of
 * a zone in a heap buffer of exactly its size, so a walk past the newline
 * is an AddressSanitizer error, and a rule musl would read past is refused.
 */
#define _GNU_SOURCE
#include <stdio.h>
#include <string.h>
#include "map_util.h"

size_t tzif_make(unsigned char *out, const char *abbr);
int tzif_sound_at(const unsigned char *zone, size_t len);

static const struct { const char *rule; int sound; } rules[] = {
	{ "PST8", 1 }, { "PST8PDT", 1 }, { "PST8PDT,M3.2.0,M11.1.0", 1 }, { "PST8PDT7,M3.2.0/2,M11.1.0/-1:30:5", 1 },
	{ "<+05>-5", 1 }, { "<-03>3<-02>,M3.5.0/-2,M10.5.0/-1", 1 }, { "PST8PDT,J60,300", 1 }, { "PST8PDT,M3.2.0/", 1 },
	{ "PST8PDT,M", 0 }, { "PST8PDT,M3", 0 }, { "PST8PDT,M3.2", 0 }, { "PST8PDT,M3.2.0,M", 0 },
	{ "PST8PDT7,M", 0 }, { "PST8PDT,M3.2.0/2,M", 0 }, { "PST8PDT,J60,M", 0 },
	{ "<ST0", 0 }, { "PST8<PDT", 0 }, { "PST8PDT,M3.2.0,M11.1.0,M", 1 },
};

/* A zone named PST whose rule is `rule`. */
static size_t with_rule(unsigned char *zone, const char *rule)
{
	size_t at = tzif_make(zone, "PST") - strlen("PST0\n");
	return at + (size_t)sprintf((char *)zone + at, "%s\n", rule);
}

int tzif_rules(void)
{
	static unsigned char zone[256];
	for (size_t i = 0; i < sizeof rules / sizeof rules[0]; i++) {
		size_t n = with_rule(zone, rules[i].rule);
		CHECK(tzif_sound_at(zone, n) == rules[i].sound, "the rule %s was %s", rules[i].rule,
		      rules[i].sound ? "refused" : "taken");
	}
	size_t n = with_rule(zone, "PST8");
	zone[n - 6] = ' ';
	CHECK(!tzif_sound_at(zone, n), "a rule with no newline before it");
	n = with_rule(zone, "<P>8");
	zone[n - 4] = 0;
	CHECK(!tzif_sound_at(zone, n), "a NUL in the rule");
	return 0;
}
