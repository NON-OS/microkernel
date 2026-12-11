/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One case: a Lua state of its own, set up as the stand-alone interpreter
 * sets its state up (lua.c: the standard libraries opened with the
 * collector stopped, then the collector in generational mode), in which
 * driver.lua runs the file as all.lua runs it for user tests. An error
 * leaves its first line in `why` and its traceback on the standard error.
 * Included by runner.c.
 */
#define DRIVER_FILE "driver.lua"

static int with_traceback(lua_State *L)
{
	const char *m = lua_tostring(L, 1);
	luaL_traceback(L, L, m ? m : "(an error that is not a string)", 1);
	return 1;
}

static void first_line(char *why, size_t n, const char *message)
{
	size_t len = strcspn(message, "\n");
	if (len >= n) len = n - 1;
	memcpy(why, message, len);
	why[len] = 0;
}

/* The body of a case, called as lua.c calls its own (pmain): a protected C
 * function with the two arguments lua.c gives it, so the file starts at the
 * stack depth it has under the stand-alone interpreter. gc.lua measures
 * memory to the kilobyte and the Lua stack is part of it. */
static int case_body(lua_State *L)
{
	const struct lua_case *c = lua_touserdata(L, 2);
	luaL_checkversion(L);
	luaL_openlibs(L);
	lua_gc(L, LUA_GCRESTART);
	lua_gc(L, LUA_GCGEN);
	lua_pushcfunction(L, with_traceback);
	if (luaL_loadfile(L, DRIVER_FILE) != LUA_OK) return lua_error(L);
	lua_pushstring(L, c->name);
	lua_pushstring(L, c->how);
	lua_pushstring(L, c->want);
	if (lua_pcall(L, 3, 0, 3) != LUA_OK) return lua_error(L);
	return 0;
}

/* 0 for a pass; 1 with `why` filled for a failure. */
static int run_case(const struct lua_case *c, char *why, size_t n)
{
	lua_State *L = luaL_newstate();
	if (!L) {
		first_line(why, n, "no memory for a Lua state");
		return 1;
	}
	lua_gc(L, LUA_GCSTOP);
	lua_pushcfunction(L, case_body);
	lua_pushinteger(L, 1);
	lua_pushlightuserdata(L, (void *)c);
	int r = lua_pcall(L, 2, 0, 0);
	if (r != LUA_OK) {
		const char *m = lua_tostring(L, -1);
		if (!m) m = "(an error that is not a string)";
		fprintf(stderr, "%s\n", m);
		first_line(why, n, m);
	}
	lua_close(L);
	return r != LUA_OK;
}
