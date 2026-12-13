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
"""The refusals of the modules of nonos_dotnet, each with the test that
holds it: test_reverts.py undoes the code of each (one change at a time),
and that test must then fail."""

PINS, HELD = "nonos_dotnet.test_pins.Form.", "nonos_dotnet.test_held.Held."
AGREE, STORE = "nonos_dotnet.test_agree.Problems.", "nonos_dotnet.test_store.Store."
KEPT = "nonos_dotnet.test_kept.Kept."
# (module, old text, new text, the test that must then fail)
REVERTS = (
    ("nonos_dotnet.pins", 'if pin.get("url") != url(name, version):', "if False:",
     PINS + "test_a_package_of_another_version_is_refused"),
    ("nonos_dotnet.pins", "if tuple(sorted(packages)) != PACKAGES:", "if False:",
     PINS + "test_a_package_left_out_is_refused"),
    ("nonos_dotnet.pins", 'if not SHA512.match(str(pin.get("sha512"))):', "if False:",
     PINS + "test_a_package_without_its_hashes_is_refused"),
    ("nonos_dotnet.pins", 'if not re.fullmatch(r"[0-9a-f]{40}", release.get("commit", "")):', "if False:",
     PINS + "test_a_release_without_its_commit_is_refused"),
    ("nonos_dotnet.pins", 'if not re.fullmatch(r"\\d+\\.\\d+\\.\\d+", version):', "if False:",
     PINS + "test_a_release_of_another_version_form_is_refused"),
    ("nonos_dotnet.pins", 'if not re.fullmatch(r"\\d{4}-\\d{2}-\\d{2}", release.get("date", "")):', "if False:",
     PINS + "test_a_release_without_its_date_is_refused"),
    ("nonos_dotnet.pins", 'if not re.fullmatch(r"[A-Za-z0-9_.-]+", str(pin.get("attr"))):', "if False:",
     PINS + "test_an_attribute_that_is_not_a_name_is_refused"),
    ("nonos_dotnet.pins", 'if not STORE_PATH.match(str(pin.get("path"))):', "if False:",
     PINS + "test_a_store_path_outside_the_store_is_refused"),
    ("nonos_dotnet.pins", 'if not SRI.match(str(pin.get("nar_hash"))):', "if False:",
     PINS + "test_a_store_path_without_its_nar_hash_is_refused"),
    ("nonos_dotnet.held", 'if s256 != pin["sha256"]:', "if False:", HELD + "test_a_package_of_another_sha256_is_refused"),
    ("nonos_dotnet.held", 'if s512 != pin["sha512"]:', "if False:", HELD + "test_a_package_of_another_sha512_is_refused"),
    ("nonos_dotnet.held", 'if size != pin["size"]:', "if False:", HELD + "test_a_package_of_another_size_is_refused"),
    ("nonos_dotnet.tree", "if stat.S_ISLNK(info.external_attr >> 16):", "if False:", HELD + "test_a_link_is_refused"),
    ("nonos_dotnet.tree", "if not dest.startswith(root + os.sep):", "if False:",
     HELD + "test_a_name_outside_the_package_is_refused"),
    ("nonos_dotnet.held", "if os.path.lexists(out):", "if False:",
     HELD + "test_a_directory_not_unpacked_from_the_pin_is_refused"),
    ("nonos_dotnet.held", "        shutil.rmtree(os.path.dirname(path))\n    raise", "        pass\n    raise",
     HELD + "test_a_fetched_package_of_other_bytes_is_deleted"),
    ("nonos_dotnet.held", "        shutil.rmtree(where)\n        raise", "        raise",
     KEPT + "test_a_fetch_that_fails_leaves_no_directory"),
    ("nonos_dotnet.held", 'if f.read() == pin["sha256"] + "\\n" + tree.digest(out):', "if True:",
     KEPT + "test_a_kept_tree_of_another_pin_is_refused"),
    ("nonos_dotnet.held", 'if f.read() == pin["sha256"] + "\\n" + tree.digest(out):',
     'if f.read().startswith(pin["sha256"]):', KEPT + "test_a_kept_tree_with_a_changed_file_is_refused"),
    ("nonos_dotnet.tree", "if not stat.S_ISREG(st.st_mode):", "if False:",
     KEPT + "test_a_link_is_named_by_its_kind"),
    ("nonos_dotnet.held", "        os.chmod(os.path.join(out, name), 0o755)", "        pass",
     KEPT + "test_a_name_made_executable_is_kept"),
    ("nonos_dotnet.__main__", "executable = (agree.ILC,) if name == agree.ILC_PACKAGE else ()", "executable = ()",
     KEPT + "test_fetch_makes_ilc_of_the_ilc_package_alone_executable"),
    ("nonos_dotnet.__main__", "executable = (agree.ILC,) if name == agree.ILC_PACKAGE else ()",
     "executable = (agree.ILC,)", KEPT + "test_fetch_makes_ilc_of_the_ilc_package_alone_executable"),
    ("nonos_dotnet.__main__", ", subprocess.CalledProcessError)", ")",
     KEPT + "test_a_store_command_that_fails_is_refused"),
    ("nonos_dotnet.agree", "if pid.lower() != name:", "if False:", AGREE + "test_a_nuspec_of_another_package_is_refused"),
    ("nonos_dotnet.agree", 'if version != release["version"]:', "if False:",
     AGREE + "test_a_nuspec_of_another_version_is_refused"),
    ("nonos_dotnet.agree", 'if commit != release["commit"]:', "if False:",
     AGREE + "test_a_nuspec_of_another_commit_is_refused"),
    ("nonos_dotnet.agree", "except ET.ParseError as e:", "except KeyError as e:",
     AGREE + "test_a_nuspec_that_is_not_xml_is_refused"),
    ("nonos_dotnet.agree", "if not re.search(rb\"(?<![0-9.])\" + want, data):", "if False:",
     AGREE + "test_an_ilc_of_another_commit_is_refused"),
    ("nonos_dotnet.agree", 'rb"(?<![0-9.])" + want', "want", AGREE + "test_an_ilc_of_a_longer_version_is_refused"),
    ("nonos_dotnet.agree", 'if versions.split() != [release["commit"], release["version"]]:', "if False:",
     AGREE + "test_a_pack_of_another_commit_is_refused"),
    ("nonos_dotnet.agree", "if not os.path.isfile(os.path.join(root, RID, \"native\", f)):", "if False:",
     AGREE + "test_a_pack_without_an_archive_the_link_reads_is_refused"),
    ("nonos_dotnet.store", 'if got != pin["nar_hash"]:', "if False:", STORE + "test_a_path_of_another_nar_hash_is_refused"),
    ("nonos_dotnet.store", 'if not os.path.isdir(pin["path"]):', "if False:",
     STORE + "test_a_path_not_in_the_store_is_refused"),
    ("nonos_dotnet.store", "        if not found:\n", "        if True:\n", STORE + "test_held_names_no_path_it_refuses"),
    ("nonos_dotnet.store", 'if got != pin["path"]:', "if False:",
     STORE + "test_verify_needs_the_store_path_of_each_attribute"),
)
