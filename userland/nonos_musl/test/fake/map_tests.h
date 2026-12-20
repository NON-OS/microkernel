/* mmap with MAP_FIXED over a live mapping, for the table of sys_tests.c
 * (by route_tests.h):
 * what map.c serves (map_fixed_tests.c), what it refuses
 * (map_refused_tests.c), ranges unmapped without munmap
 * (map_stale_tests.c) or changed in part by mprotect, mprotect over MkMprotect
 * (map_protect_tests.c), a second thread mapping while a range is
 * replaced or reprotected (map_race_tests.c), and the map lock once musl stops locking
 * (map_exit_tests.c); a file mapped as a copy (map_file_tests.c). */
#ifndef MAP_TESTS_H
#define MAP_TESTS_H

int map_fixed_new_prot(void), map_fixed_same_prot_zeroes(void), map_fixed_none_stays(void);
int map_fixed_mprotect(void), map_fixed_remap_fails(void), map_fixed_pieces(void);
int map_fixed_noreplace(void), map_fixed_part_free(void), map_fixed_two_maps(void);
int map_fixed_unrecorded(void), map_fixed_wx_kept(void), map_fixed_file(void);
int map_fixed_forgotten(void), map_fixed_stale_dropped(void), map_fixed_hole_held(void);
int map_lock_last_thread(void), map_forget_while_mapping(void);
int map_protect_same(void), map_protect_keeps(void), map_protect_split(void), map_protect_errors(void);
int map_protect_bounds(void), map_protect_image(void), map_protect_none(void), map_protect_while_mapping(void);
int map_protect_part(void);
int map_file_reads(void), map_file_offset(void), map_file_private(void), map_file_refused(void);
int map_file_zero(void);

#define MAP_TESTS \
	{ "map_fixed_new_prot", map_fixed_new_prot }, \
	{ "map_fixed_same_prot_zeroes", map_fixed_same_prot_zeroes }, \
	{ "map_fixed_none_stays", map_fixed_none_stays }, \
	{ "map_fixed_mprotect", map_fixed_mprotect }, \
	{ "map_fixed_remap_fails", map_fixed_remap_fails }, \
	{ "map_fixed_pieces", map_fixed_pieces }, \
	{ "map_fixed_noreplace", map_fixed_noreplace }, \
	{ "map_fixed_part_free", map_fixed_part_free }, \
	{ "map_fixed_two_maps", map_fixed_two_maps }, \
	{ "map_fixed_unrecorded", map_fixed_unrecorded }, \
	{ "map_fixed_wx_kept", map_fixed_wx_kept }, \
	{ "map_fixed_file", map_fixed_file }, \
	{ "map_fixed_forgotten", map_fixed_forgotten }, \
	{ "map_fixed_stale_dropped", map_fixed_stale_dropped }, \
	{ "map_fixed_hole_held", map_fixed_hole_held }, \
	{ "map_lock_last_thread", map_lock_last_thread }, \
	{ "map_forget_while_mapping", map_forget_while_mapping }, \
	{ "map_protect_same", map_protect_same }, \
	{ "map_protect_keeps", map_protect_keeps }, \
	{ "map_protect_split", map_protect_split }, \
	{ "map_protect_errors", map_protect_errors }, \
	{ "map_protect_part", map_protect_part }, \
	{ "map_protect_bounds", map_protect_bounds }, \
	{ "map_protect_image", map_protect_image }, \
	{ "map_protect_none", map_protect_none }, \
	{ "map_protect_while_mapping", map_protect_while_mapping }, \
	{ "map_file_reads", map_file_reads }, \
	{ "map_file_offset", map_file_offset }, \
	{ "map_file_private", map_file_private }, \
	{ "map_file_refused", map_file_refused }, \
	{ "map_file_zero", map_file_zero },

#endif
