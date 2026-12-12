# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The functions of ct, ct_event and test_server that erlang-test gives its
cases (userland/nonos_erlang/suite/ct.erl, ct_event.erl and
test_server.erl, which test_given.py holds to this list). A case that calls any other function
of those modules is left out (select.py)."""

SHIMS = ("ct", "ct_event", "test_server")

GIVEN = frozenset((
    "ct:comment/1", "ct:fail/1", "ct:fail/2", "ct:get_timetrap_info/0", "ct:log/1", "ct:log/2",
    "ct:log/3", "ct:pal/1", "ct:pal/2", "ct:pal/3", "ct:print/1", "ct:print/2", "ct:sleep/1",
    "ct:timetrap/1", "ct_event:notify/1",
    "test_server:comment/1", "test_server:do_times/2", "test_server:do_times/4",
    "test_server:is_asan/0", "test_server:is_cover/0", "test_server:is_debug/0",
    "test_server:is_valgrind/0", "test_server:lookup_config/2", "test_server:m_out_of_n/3",
    "test_server:messages_get/0", "test_server:minutes/1", "test_server:seconds/1",
    "test_server:sleep/1", "test_server:temp_name/1", "test_server:timecall/3",
    "test_server:timetrap/1", "test_server:timetrap_cancel/0", "test_server:timetrap_cancel/1",
    "test_server:timetrap_scale_factor/0",
))
